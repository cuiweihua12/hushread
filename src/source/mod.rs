pub mod txt;

use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Chapter {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct Book {
    pub title: String,
    /// 源文件路径，留给后续「书签 / 最近书目」用
    #[allow(dead_code)]
    pub path: PathBuf,
    pub encoding: String,
    pub chapters: Vec<Chapter>,
}

/// 用内置默认规则开书
pub fn load_book(path: &Path) -> anyhow::Result<Book> {
    load_book_with(path, None)
}

/// 统一入口，`chapter_regex` 是用户自定义的章节匹配规则（None 用内置默认）。
/// 当前只实现了 txt，epub 分支预留在这里。
pub fn load_book_with(path: &Path, chapter_regex: Option<&str>) -> anyhow::Result<Book> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "epub" => Err(anyhow::anyhow!(
            "EPUB 支持在下一阶段接入，当前版本请使用 TXT"
        )),
        _ => txt::load(path, chapter_regex),
    }
}
