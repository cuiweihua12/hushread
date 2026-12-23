use anyhow::{anyhow, Context, Result};
use encoding_rs::{Encoding, GB18030};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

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

    let (text, encoding) = decode(&raw);
    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "未命名".to_string());

    let chapters = split_chapters(&text, &re);
    if chapters.is_empty() {
        return Err(anyhow!("文件内容为空"));
    }

    Ok(Book {
        title,
        path: path.to_path_buf(),
        encoding,
        chapters,
    })
}

/// 编码识别：先看 BOM，再按严格 UTF-8 判定，最后回退 GB18030（兼容 GBK）
fn decode(raw: &[u8]) -> (String, String) {
    if let Some((enc, bom_len)) = Encoding::for_bom(raw) {
        let (cow, used, _) = enc.decode(&raw[bom_len..]);
        return (cow.into_owned(), used.name().to_string());
    }

    if let Ok(s) = std::str::from_utf8(raw) {
        return (s.to_string(), "UTF-8".to_string());
    }

    let (cow, used, _) = GB18030.decode(raw);
    (cow.into_owned(), used.name().to_string())
}

fn split_chapters(text: &str, re: &Regex) -> Vec<Chapter> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");

    let mut heads: Vec<(usize, usize, String)> = Vec::new();
    for m in re.find_iter(&normalized) {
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
        let body = normalized.trim().to_string();
        if body.is_empty() {
            return Vec::new();
        }
        return vec![Chapter {
            title: "全文".to_string(),
            body,
        }];
    }

    let mut chapters: Vec<Chapter> = Vec::new();

    let head_text = normalized[..heads[0].0].trim();
    if !head_text.is_empty() {
        chapters.push(Chapter {
            title: "序".to_string(),
            body: head_text.to_string(),
        });
    }

    for i in 0..heads.len() {
        let title = heads[i].2.clone();
        let body_start = heads[i].1;
        let body_end = if i + 1 < heads.len() {
            heads[i + 1].0
        } else {
            normalized.len()
        };
        let body = normalized[body_start..body_end].trim().to_string();
        chapters.push(Chapter { title, body });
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
        assert!(chapters[1].body.contains("他来了。"));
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
