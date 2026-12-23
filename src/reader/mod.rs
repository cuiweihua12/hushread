//! 阅读状态。只管"读到哪、显示什么"，不碰窗口和外观。

use crate::config::{Disguise, Settings};
use crate::source::Book;

#[derive(Debug, Default)]
pub struct Reader {
    /// 当前章节下标
    pub chapter: usize,
    /// 章节内的纵向滚动量（像素）
    pub scroll: f32,
    /// 当前章节伪装后的显示行，随章节 / 形态变化时重建
    pub lines: Vec<String>,
    /// 已渲染进 lines 的章节下标
    built_chapter: Option<usize>,
    /// 已渲染进 lines 的伪装形态
    built_disguise: Option<Disguise>,
}

impl Reader {
    pub fn from_settings(book: &Book, s: &Settings) -> Self {
        let mut r = Self {
            chapter: s.chapter_index.min(book.chapters.len().saturating_sub(1)),
            scroll: s.scroll_offset,
            ..Default::default()
        };
        r.rebuild(book, s.disguise);
        r
    }

    /// 章节或形态变了才重建文本，避免每帧都做字符串拼接。
    pub fn rebuild(&mut self, book: &Book, disguise: Disguise) {
        let Some(ch) = book.chapters.get(self.chapter) else {
            self.lines.clear();
            return;
        };
        self.lines = crate::ui::disguise_lines(&ch.body, disguise);
        self.built_chapter = Some(self.chapter);
        self.built_disguise = Some(disguise);
    }

    pub fn sync(&mut self, book: &Book, disguise: Disguise) {
        if self.built_chapter != Some(self.chapter) || self.built_disguise != Some(disguise) {
            self.rebuild(book, disguise);
        }
    }

    pub fn next_chapter(&mut self, book: &Book) {
        if self.chapter + 1 < book.chapters.len() {
            self.chapter += 1;
            self.scroll = 0.0;
            self.built_chapter = None; // 触发重建
        }
    }

    pub fn prev_chapter(&mut self) {
        if self.chapter > 0 {
            self.chapter -= 1;
            self.scroll = 0.0;
            self.built_chapter = None;
        }
    }

    /// 当前章节标题，供工具栏显示（伪装形态下也能一眼知道读到哪）
    pub fn current_title<'a>(&self, book: &'a Book) -> &'a str {
        book.chapters
            .get(self.chapter)
            .map(|c| c.title.as_str())
            .unwrap_or("(空)")
    }

    pub fn progress(&self, book: &Book) -> (usize, usize) {
        (self.chapter + 1, book.chapters.len())
    }

    /// 落盘用
    pub fn persist(&self, s: &mut Settings) {
        s.chapter_index = self.chapter;
        s.scroll_offset = self.scroll;
    }
}
