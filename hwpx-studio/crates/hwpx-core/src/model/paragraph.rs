use serde::{Deserialize, Serialize};

use super::block_enums::{Alignment, HeadingLevel, ListKind};
use super::page_enums::LineSpacingKind;
use super::styles::{CharStyle, ParaShape, Run, TabStop};
use super::units::default_true;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paragraph {
    pub heading: HeadingLevel,
    pub alignment: Alignment,
    pub list_kind: ListKind,
    pub line_spacing_pct: u16,
    #[serde(default)]
    pub line_spacing_kind: LineSpacingKind,
    pub indent_level: u8,
    #[serde(default)]
    pub left_indent_pt: f32,
    pub first_line_indent_pt: f32,
    #[serde(default)]
    pub right_indent_pt: f32,
    pub space_before_pt: f32,
    pub space_after_pt: f32,
    #[serde(default = "default_true")]
    pub use_line_grid: bool,
    #[serde(default)]
    pub break_hangul_word: bool,
    #[serde(default = "default_true")]
    pub break_latin_word: bool,
    #[serde(default)]
    pub widow_orphan: bool,
    #[serde(default)]
    pub keep_with_next: bool,
    #[serde(default)]
    pub keep_lines: bool,
    #[serde(default)]
    pub page_break_before: bool,
    #[serde(default)]
    pub tab_stops: Vec<TabStop>,
    #[serde(default)]
    pub border_color: Option<String>,
    #[serde(default)]
    pub bg_color: Option<String>,
    pub runs: Vec<Run>,
    pub memo: Option<String>,
    pub footnote: Option<String>,
    pub hyperlink: Option<String>,
    #[serde(default)]
    pub hyperlink_label: Option<String>,
}

impl Default for Paragraph {
    fn default() -> Self {
        Self::new_text("")
    }
}

impl Paragraph {
    pub fn new_text(text: impl Into<String>) -> Self {
        Self {
            heading: HeadingLevel::Body,
            alignment: Alignment::Justify,
            list_kind: ListKind::None,
            line_spacing_pct: 160,
            line_spacing_kind: LineSpacingKind::Percent,
            indent_level: 0,
            left_indent_pt: 0.0,
            first_line_indent_pt: 0.0,
            right_indent_pt: 0.0,
            space_before_pt: 0.0,
            space_after_pt: 4.0,
            use_line_grid: true,
            break_hangul_word: false,
            break_latin_word: true,
            widow_orphan: false,
            keep_with_next: false,
            keep_lines: false,
            page_break_before: false,
            tab_stops: Vec::new(),
            border_color: None,
            bg_color: None,
            runs: vec![Run::new(text)],
            memo: None,
            footnote: None,
            hyperlink: None,
            hyperlink_label: None,
        }
    }

    pub fn effective_left_indent_pt(&self) -> f32 {
        if self.left_indent_pt > 0.0 {
            self.left_indent_pt
        } else {
            self.indent_level as f32 * 20.0
        }
    }

    pub fn new_heading(level: HeadingLevel, text: impl Into<String>) -> Self {
        Self {
            heading: level,
            alignment: Alignment::Left,
            list_kind: ListKind::None,
            line_spacing_pct: 160,
            line_spacing_kind: LineSpacingKind::Percent,
            indent_level: 0,
            left_indent_pt: 0.0,
            first_line_indent_pt: 0.0,
            right_indent_pt: 0.0,
            space_before_pt: if level == HeadingLevel::Body { 0.0 } else { 8.0 },
            space_after_pt: 4.0,
            use_line_grid: true,
            break_hangul_word: false,
            break_latin_word: true,
            widow_orphan: false,
            keep_with_next: false,
            keep_lines: false,
            page_break_before: false,
            tab_stops: Vec::new(),
            border_color: None,
            bg_color: None,
            runs: vec![Run::styled(
                text,
                CharStyle {
                    font_size_pt: level.default_size_pt(),
                    bold: matches!(level, HeadingLevel::H1 | HeadingLevel::H2 | HeadingLevel::H3),
                    italic: level == HeadingLevel::Quote,
                    ..CharStyle::default()
                },
            )],
            memo: None,
            footnote: None,
            hyperlink: None,
            hyperlink_label: None,
        }
    }

    pub fn plain_text(&self) -> String {
        let mut s = String::new();
        for run in &self.runs {
            s.push_str(&run.text);
        }
        s
    }

    pub fn primary_style(&self) -> CharStyle {
        self.runs
            .first()
            .map(|r| r.style.clone())
            .unwrap_or_default()
    }

    pub fn set_single_text(&mut self, text: String) {
        self.update_text_preserving_runs(&text);
    }

    pub fn set_style_all(&mut self, style: CharStyle) {
        if self.runs.is_empty() {
            self.runs.push(Run {
                text: String::new(),
                style,
            });
        } else {
            for r in &mut self.runs {
                r.style = style.clone();
            }
        }
        self.coalesce_runs();
    }

    /// Coalesces adjacent runs with identical styles and ensures at least one run exists.
    pub fn coalesce_runs(&mut self) {
        let fallback_style = self
            .runs
            .first()
            .map(|r| r.style.clone())
            .unwrap_or_default();
        let mut merged: Vec<Run> = Vec::with_capacity(self.runs.len());
        for run in self.runs.drain(..) {
            if run.text.is_empty() {
                continue;
            }
            if let Some(last) = merged.last_mut() {
                if last.style == run.style {
                    last.text.push_str(&run.text);
                    continue;
                }
            }
            merged.push(run);
        }
        if merged.is_empty() {
            merged.push(Run::styled(String::new(), fallback_style));
        }
        self.runs = merged;
    }

    /// Returns the `CharStyle` active at character index `char_idx`.
    pub fn style_at_char(&self, char_idx: usize) -> CharStyle {
        let mut cursor = 0usize;
        for run in &self.runs {
            let len = run.text.chars().count();
            if char_idx < cursor + len {
                return run.style.clone();
            }
            cursor += len;
        }
        self.runs.last().map(|r| r.style.clone()).unwrap_or_default()
    }

    /// Applies `mutator` ONLY to characters in `[start_char, end_char)` while keeping surrounding runs intact.
    pub fn apply_style_to_char_range(
        &mut self,
        start_char: usize,
        end_char: usize,
        mutator: impl Fn(&mut CharStyle),
    ) {
        if start_char >= end_char {
            return;
        }
        let mut new_runs: Vec<Run> = Vec::new();
        let mut pos = 0usize;

        for run in self.runs.drain(..) {
            let chars: Vec<char> = run.text.chars().collect();
            let len = chars.len();
            let run_start = pos;
            let run_end = pos + len;
            pos = run_end;

            if run_end <= start_char || run_start >= end_char {
                new_runs.push(run);
                continue;
            }

            let local_s = start_char.saturating_sub(run_start);
            let local_e = (end_char - run_start).min(len);

            if local_s > 0 {
                let left: String = chars[..local_s].iter().collect();
                new_runs.push(Run::styled(left, run.style.clone()));
            }
            if local_e > local_s {
                let mid: String = chars[local_s..local_e].iter().collect();
                let mut st = run.style.clone();
                mutator(&mut st);
                new_runs.push(Run::styled(mid, st));
            }
            if local_e < len {
                let right: String = chars[local_e..].iter().collect();
                new_runs.push(Run::styled(right, run.style.clone()));
            }
        }

        self.runs = new_runs;
        self.coalesce_runs();
    }

    /// Diff-updates paragraph text while preserving inline per-word styles outside the edited slice!

    /// Captures a snapshot of paragraph-level layout formatting (`문단 모양`).
    pub fn para_shape(&self) -> ParaShape {
        ParaShape {
            alignment: self.alignment,
            line_spacing_pct: self.line_spacing_pct,
            line_spacing_kind: self.line_spacing_kind,
            indent_level: self.indent_level,
            left_indent_pt: self.effective_left_indent_pt(),
            first_line_indent_pt: self.first_line_indent_pt,
            right_indent_pt: self.right_indent_pt,
            space_before_pt: self.space_before_pt,
            space_after_pt: self.space_after_pt,
            list_kind: self.list_kind,
            use_line_grid: self.use_line_grid,
            break_hangul_word: self.break_hangul_word,
            break_latin_word: self.break_latin_word,
            widow_orphan: self.widow_orphan,
            keep_with_next: self.keep_with_next,
            keep_lines: self.keep_lines,
            page_break_before: self.page_break_before,
            tab_stops: self.tab_stops.clone(),
            border_color: self.border_color.clone(),
            bg_color: self.bg_color.clone(),
        }
    }

    /// Applies a `ParaShape` snapshot (`모양 복사` / format painter) onto this paragraph.
    pub fn apply_para_shape(&mut self, s: &ParaShape) {
        self.alignment = s.alignment;
        self.line_spacing_pct = s.line_spacing_pct;
        self.line_spacing_kind = s.line_spacing_kind;
        self.indent_level = s.indent_level;
        self.left_indent_pt = s.left_indent_pt;
        self.first_line_indent_pt = s.first_line_indent_pt;
        self.right_indent_pt = s.right_indent_pt;
        self.space_before_pt = s.space_before_pt;
        self.space_after_pt = s.space_after_pt;
        self.list_kind = s.list_kind;
        self.use_line_grid = s.use_line_grid;
        self.break_hangul_word = s.break_hangul_word;
        self.break_latin_word = s.break_latin_word;
        self.widow_orphan = s.widow_orphan;
        self.keep_with_next = s.keep_with_next;
        self.keep_lines = s.keep_lines;
        self.page_break_before = s.page_break_before;
        self.tab_stops = s.tab_stops.clone();
        self.border_color = s.border_color.clone();
        self.bg_color = s.bg_color.clone();
    }
}
