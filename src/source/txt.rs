use anyhow::{anyhow, Context, Result};
use encoding_rs::{Encoding, GB18030};
use regex::Regex;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use super::{Book, Chapter};
use crate::config::DEFAULT_CHAPTER_REGEX;

/// 内置默认规则只编译一次
static DEFAULT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(DEFAULT_CHAPTER_REGEX).expect("内置默认章节正则必须可编译"));

/// 按用户给的正则编译章节匹配规则；传空或 None 就用内置默认规则。
/// 用户改错了正则不至于打不开书，调用方拿到 Err 后回退默认即可。
pub fn compile_pattern(pattern: Option<&str>) -> Result<Regex> {
    match pattern.map(str::trim).filter(|p| !p.is_empty()) {
        Some(p) => Regex::new(p).with_context(|| format!("章节匹配正则不合法：{p}")),
        None => Ok(DEFAULT_RE.clone()),
    }
}

pub fn load(path: &Path, pattern: Option<&str>) -> Result<Book> {
    let re = compile_pattern(pattern)?;
    let raw = std::fs::read(path).with_context(|| format!("读取文件失败: {}", path.display()))?;

    // 解码直接吃掉原始字节：UTF-8 路径下复用它的缓冲区，不再多留一份
    let (text, encoding) = decode(raw);

    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "未命名".to_string());

    let text = normalize_newlines(text);
    let chapters = split_chapters(&text, &re);
    if chapters.is_empty() {
        return Err(anyhow!("文件内容为空"));
    }

    Ok(Book {
        title,
        path: path.to_path_buf(),
        encoding,
        // 只是给整本书套一层共享包装，不复制正文
        text: Arc::new(text),
        chapters,
    })
}

/// 编码识别：先看 BOM，再按严格 UTF-8 判定，最后回退 GB18030（兼容 GBK）
fn decode(raw: Vec<u8>) -> (String, String) {
    if let Some((enc, bom_len)) = Encoding::for_bom(&raw) {
        let (cow, used, _) = enc.decode(&raw[bom_len..]);
        return (cow.into_owned(), used.name().to_string());
    }

    // 这一步用 from_utf8 直接把 Vec<u8> 的缓冲区转成 String，零拷贝
    match String::from_utf8(raw) {
        Ok(s) => (s, "UTF-8".to_string()),
        Err(err) => {
            let bytes = err.into_bytes();
            let (cow, used, _) = GB18030.decode(&bytes);
            (cow.into_owned(), used.name().to_string())
        }
    }
}

/// 换行归一化。只有真存在 `\r` 时才复制一遍，否则直接把原字符串交回去，
/// 避免为绝大多数 UTF-8 小说白做一次全文拷贝。
fn normalize_newlines(text: String) -> String {
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text
    }
}

/// 切片 `s` 在全文里的实际区间：去掉两端空白后，相对全文起点 `base` 的坐标。
fn trimmed_span(s: &str, base: usize) -> (usize, usize) {
    let lead = s.len() - s.trim_start().len();
    let tail = s.len() - s.trim_end().len();
    (base + lead, base + s.len() - tail)
}

fn split_chapters(text: &str, re: &Regex) -> Vec<Chapter> {
    let mut heads: Vec<(usize, usize, String)> = Vec::new();
    for m in re.find_iter(text) {
        // 标题只取匹配行的首行，避免多行匹配把正文一起吃进标题
        let title = m
            .as_str()
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        heads.push((m.start(), m.end(), title));
    }

    if heads.is_empty() {
        let (start, end) = trimmed_span(text, 0);
        if start >= end {
            return Vec::new();
        }
        return vec![Chapter {
            title: "全文".to_string(),
            start,
            end,
        }];
    }

    let mut chapters: Vec<Chapter> = Vec::new();

    // 第一个标题之前的内容算「序」
    let (start, end) = trimmed_span(&text[..heads[0].0], 0);
    if start < end {
        chapters.push(Chapter {
            title: "序".to_string(),
            start,
            end,
        });
    }

    for i in 0..heads.len() {
        let title = heads[i].2.clone();
        let body_start = heads[i].1;
        let body_end = if i + 1 < heads.len() {
            heads[i + 1].0
        } else {
            text.len()
        };
        let (start, end) = trimmed_span(&text[body_start..body_end], body_start);
        if start >= end {
            // 空章节也保留，保证目录序号连续
            chapters.push(Chapter { title, start, end });
            continue;
        }
        chapters.push(Chapter { title, start, end });
    }

    chapters
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 默认规则要能认出「第X章 章节名」独占一行的写法
    #[test]
    fn splits_default_style() {
        let text = "第一章 雾港的清晨\n海雾还没散。\n\n第一百六十一章 江湖轰动！阎王聚会？（二合一！）\n他来了。\n";
        let re = compile_pattern(None).unwrap();
        let chapters = split_chapters(text, &re);
        assert_eq!(chapters.len(), 2);
        assert_eq!(chapters[0].title, "第一章 雾港的清晨");
        assert_eq!(
            chapters[1].title,
            "第一百六十一章 江湖轰动！阎王聚会？（二合一！）"
        );
        assert!(text[chapters[1].start..chapters[1].end].contains("他来了。"));
    }

    /// 用户自定义规则要能生效
    #[test]
    fn splits_custom_style() {
        let text = "== 开端 ==\n一\n== 转折 ==\n二\n";
        let re = compile_pattern(Some(r"(?m)^==\s*[^=\n]{1,20}\s*==$")).unwrap();
        let chapters = split_chapters(text, &re);
        assert_eq!(chapters.len(), 2);
        assert_eq!(chapters[0].title, "== 开端 ==");
    }

    /// 非法正则要报错，而不是 panic
    #[test]
    fn rejects_bad_pattern() {
        assert!(compile_pattern(Some("(?m)^([^")).is_err());
    }

    #[test]
    fn hex_roundtrip() {
        use crate::config::{parse_hex, to_hex};
        assert_eq!(parse_hex("#1a1c22"), Some([26, 28, 34]));
        assert_eq!(parse_hex("1A1C22"), Some([26, 28, 34]));
        assert_eq!(to_hex([26, 28, 34]), "#1a1c22");
        assert_eq!(parse_hex("nope"), None);
    }
}
