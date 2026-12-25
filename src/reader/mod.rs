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
        if self.chapter >= book.chapters.len() {
            self.lines.clear();
            return;
        }
        // 正文直接从全书文本上切片，不再为每章各留一份副本
        self.lines = crate::ui::disguise_lines(book.body(self.chapter), disguise);
        self.built_chapter = Some(self.chapter);
        self.built_disguise = Some(disguise);
    }

    pub fn sync(&mut self, book: &Book, disguise: Disguise) {
        if self.built_chapter != Some(self.chapter) || self.built_disguise != Some(disguise) {
            self.rebuild(book, disguise);
        }
    }

    /// 跳到指定章节，返回是否真的换了章。
    pub fn goto(&mut self, book: &Book, index: usize) -> bool {
        let n = book.chapters.len();
        if n == 0 {
            return false;
        }
        let idx = index.min(n - 1);
        if idx == self.chapter {
            // 同一章再点一次：把滚动拉回顶部，等于"重读本章"
            self.scroll = 0.0;
            return true;
        }
        self.chapter = idx;
        self.scroll = 0.0;
        self.built_chapter = None;
        true
    }

    /// 相对翻章
    pub fn jump(&mut self, book: &Book, delta: isize) -> bool {
        let n = book.chapters.len();
        if n == 0 {
            return false;
        }
        let target = (self.chapter as isize + delta).clamp(0, n as isize - 1) as usize;
        self.goto(book, target)
    }

    pub fn current_title<'a>(&self, book: &'a Book) -> &'a str {
        book.chapters
            .get(self.chapter)
            .map(|c| c.title.as_str())
            .unwrap_or("(空)")
    }

    pub fn progress(&self, book: &Book) -> (usize, usize) {
        (self.chapter + 1, book.chapters.len())
    }

    /// 落盘用：章节号 + 章内位置。
    ///
    /// 位置同时写像素与百分比：百分比是按可滚动高度折算的相对量，
    /// 换字号 / 行距 / 伪装形态后落点不会漂。
    /// 内容不足一屏时百分比没有意义（max_scroll 约等于 0），写 None。
    pub fn persist(&self, s: &mut Settings, max_scroll: f32) {
        s.chapter_index = self.chapter;
        s.scroll_offset = self.scroll;
        s.scroll_frac = if max_scroll > 1.0 {
            Some((self.scroll / max_scroll).clamp(0.0, 1.0))
        } else {
            None
        };
    }
}
