pub mod txt;

use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 一章。
///
/// 正文不再每章各持一份字符串，而是在 `Book::text` 上记一段字节区间 ——
/// 整本书只留一份正文副本，几十 MB 的长篇能省下一倍以上的内存。
#[derive(Debug, Clone)]
pub struct Chapter {
    pub title: String,
    /// 在 `Book::text` 中的字节范围（两端空白已裁掉）
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone)]
pub struct Book {
    pub title: String,
    /// 源文件路径，留给后续「书签 / 最近书目」用
    #[allow(dead_code)]
    pub path: PathBuf,
    pub encoding: String,
    /// 全书正文（换行已归一化），各章以区间方式引用它。
    /// 用 `Arc<String>` 而不是 `Arc<str>`：后者从 String 转换时要重新分配并
    /// 整本复制一遍，几十 MB 的书会白白多出一个峰值。
    pub text: Arc<String>,
    pub chapters: Vec<Chapter>,
}

impl Book {
    /// 取第 index 章的正文切片；越界返回空串。
    pub fn body(&self, index: usize) -> &str {
        self.chapters
            .get(index)
            .map(|c| &self.text.as_str()[c.start..c.end])
            .unwrap_or("")
    }

    /// 取指定章节的正文切片。
    #[allow(dead_code)]
    pub fn body_of(&self, chapter: &Chapter) -> &str {
        &self.text.as_str()[chapter.start..chapter.end]
    }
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
