use serde::{Deserialize, Serialize};

use crate::config::fonts;

use super::block_enums::HeadingLevel;
use super::blocks::{Block, CustomStyleDef};
use super::page::{Metadata, PageSettings};
use super::paragraph::Paragraph;
use super::styles::{CharStyle, RevisionEntry};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub metadata: Metadata,
    pub page: PageSettings,
    pub blocks: Vec<Block>,
    #[serde(default)]
    pub revisions: Vec<RevisionEntry>,
    #[serde(default)]
    pub styles: Vec<CustomStyleDef>,
    #[serde(skip)]
    pub warnings: Vec<String>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new_sample()
    }
}

impl Document {
    pub fn empty() -> Self {
        Self {
            metadata: Metadata::default(),
            page: PageSettings::a4(),
            blocks: vec![Block::Paragraph(Paragraph::new_text(""))],
            revisions: Vec::new(),
            styles: Self::default_styles(),
            warnings: Vec::new(),
        }
    }

    pub fn default_styles() -> Vec<CustomStyleDef> {
        [
            ("바탕글", HeadingLevel::Body, false, false),
            ("제목 1", HeadingLevel::H1, true, false),
            ("제목 2", HeadingLevel::H2, true, false),
            ("제목 3", HeadingLevel::H3, true, false),
            ("인용구", HeadingLevel::Quote, false, true),
        ]
        .into_iter()
        .map(|(name, heading, bold, italic)| {
            let para_shape = if heading == HeadingLevel::Body {
                Paragraph::new_text("").para_shape()
            } else {
                Paragraph::new_heading(heading, "").para_shape()
            };
            CustomStyleDef {
                name: name.to_string(),
                heading,
                char_style: CharStyle {
                    font_size_pt: heading.default_size_pt(),
                    bold,
                    italic,
                    ..CharStyle::default()
                },
                para_shape,
            }
        })
        .collect()
    }

    pub fn touch_modified(&mut self) {
        self.metadata.modified_date = now_iso();
    }

    pub fn plain_text(&self) -> String {
        let mut out = String::new();
        for block in &self.blocks {
            match block {
                Block::Paragraph(p) => {
                    out.push_str(&p.plain_text());
                    out.push('\n');
                }
                Block::Table(t) => {
                    for row in &t.rows {
                        let line = row
                            .cells
                            .iter()
                            .map(|c| c.text.trim())
                            .collect::<Vec<_>>()
                            .join("\t");
                        out.push_str(&line);
                        out.push('\n');
                    }
                }
                Block::Image(img) => {
                    let label = if !img.caption.is_empty() {
                        &img.caption
                    } else {
                        &img.filename
                    };
                    out.push_str(&format!("[그림: {label}]\n"));
                }
                Block::TextBox(tb) => {
                    if !tb.title.is_empty() {
                        out.push_str(&format!("[{}] ", tb.title));
                    }
                    out.push_str(&tb.text);
                    out.push('\n');
                }
                Block::Shape(sh) => {
                    out.push_str(&format!("[도형({})] {}\n", sh.kind.label(), sh.text));
                }
                Block::HorizontalRule => out.push_str("---\n"),
                Block::PageBreak => out.push_str("\n=== 쪽 나누기 ===\n"),
                Block::ColumnBreak => out.push_str("\n=== 단 나누기 ===\n"),
            }
        }
        out
    }

    pub fn stats(&self) -> DocumentStats {
        let _ = fonts::DEFAULT_FONT;
        let (mut paragraphs, mut tables, mut images) = (0usize, 0usize, 0usize);
        let (mut chars_with_spaces, mut chars_no_spaces, mut words, mut lines) =
            (0usize, 0usize, 0usize, 0usize);

        let mut count_text = |t: &str| {
            chars_with_spaces += t.chars().count();
            chars_no_spaces += t.chars().filter(|c| !c.is_whitespace()).count();
            words += t.split_whitespace().count();
            lines += t.lines().count().max(1);
        };

        for block in &self.blocks {
            match block {
                Block::Paragraph(p) => {
                    paragraphs += 1;
                    count_text(&p.plain_text());
                }
                Block::Table(tbl) => {
                    tables += 1;
                    for row in &tbl.rows {
                        for cell in &row.cells {
                            count_text(&cell.text);
                        }
                    }
                }
                Block::Image(img) => {
                    images += 1;
                    if !img.caption.is_empty() {
                        count_text(&img.caption);
                    }
                }
                Block::TextBox(tb) => {
                    paragraphs += 1;
                    count_text(&tb.title);
                    count_text(&tb.text);
                }
                Block::Shape(sh) => {
                    if !sh.text.is_empty() {
                        count_text(&sh.text);
                    }
                }
                Block::HorizontalRule | Block::PageBreak | Block::ColumnBreak => {}
            }
        }

        let manuscript_pages_200 = if chars_with_spaces == 0 {
            0.0
        } else {
            chars_with_spaces as f32 / 200.0
        };

        DocumentStats {
            paragraphs,
            tables,
            images,
            chars: chars_with_spaces,
            chars_no_spaces,
            words,
            lines,
            manuscript_pages_200,
        }
    }

    /// Sorts blocks in `start..=end` in Korean lexicographical (`가나다`) order and returns the sorted block count.
    pub fn sort_blocks_range(&mut self, start: usize, end: usize, ascending: bool) -> usize {
        if self.blocks.is_empty() {
            return 0;
        }
        let (lo, hi_raw) = if start <= end { (start, end) } else { (end, start) };
        if lo >= self.blocks.len() {
            return 0;
        }
        let hi = hi_raw.min(self.blocks.len() - 1);
        if lo >= hi {
            return 0;
        }
        let slice = &mut self.blocks[lo..=hi];
        slice.sort_by(|a, b| {
            let ord = cmp_korean_text(&block_sort_text(a), &block_sort_text(b));
            if ascending { ord } else { ord.reverse() }
        });
        slice.len()
    }

    pub fn sort_blocks(&mut self, range: std::ops::RangeInclusive<usize>, ascending: bool) -> usize {
        self.sort_blocks_range(*range.start(), *range.end(), ascending)
    }
}

pub fn cmp_korean_text(a: &str, b: &str) -> std::cmp::Ordering {
    let ta = a.trim();
    let tb = b.trim();
    ta.chars()
        .map(|c| c.to_ascii_lowercase())
        .cmp(tb.chars().map(|c| c.to_ascii_lowercase()))
        .then_with(|| ta.cmp(tb))
}

fn block_sort_text(block: &Block) -> String {
    match block {
        Block::Paragraph(p) => p.plain_text(),
        Block::Table(t) => t
            .rows
            .first()
            .and_then(|r| r.cells.first())
            .map(|c| c.text.clone())
            .unwrap_or_default(),
        Block::Image(img) => {
            if img.caption.is_empty() {
                img.filename.clone()
            } else {
                img.caption.clone()
            }
        }
        Block::TextBox(tb) => {
            if tb.title.is_empty() {
                tb.text.clone()
            } else {
                format!("{} {}", tb.title, tb.text)
            }
        }
        Block::Shape(sh) => sh.text.clone(),
        Block::HorizontalRule | Block::PageBreak | Block::ColumnBreak => String::new(),
    }
}

pub(super) fn now_iso() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DocumentStats {
    pub paragraphs: usize,
    pub tables: usize,
    pub images: usize,
    pub chars: usize,
    pub chars_no_spaces: usize,
    pub words: usize,
    pub lines: usize,
    pub manuscript_pages_200: f32,
}
