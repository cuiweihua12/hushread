use anyhow::{anyhow, Context, Result};
use encoding_rs::{Encoding, GB18030};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

use super::{Book, Chapter};

/// 章节标题识别：第X章 / Chapter N / 【标题】
static CHAPTER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^[\s\u{3000}]*(?:(?:第[0-9零一二三四五六七八九十百千万]{1,20}[章回节卷篇集][^\n]{0,40})|(?:[Cc][Hh][Aa][Pp][Tt][Ee][Rr][ \t]*[0-9]{1,6}[^\n]{0,40})|(?:[【〖\[][^\n]{1,35}[】〗\]]))",
    )
    .expect("章节正则编译失败")
});

pub fn load(path: &Path) -> Result<Book> {
    let raw = std::fs::read(path)
        .with_context(|| format!("读取文件失败: {}", path.display()))?;

    let (text, encoding) = decode(&raw);
    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "未命名".to_string());

    let chapters = split_chapters(&text);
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

fn split_chapters(text: &str) -> Vec<Chapter> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");

    let mut heads: Vec<(usize, usize, String)> = Vec::new();
    for m in CHAPTER_RE.find_iter(&normalized) {
        let title = m.as_str().trim().to_string();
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
