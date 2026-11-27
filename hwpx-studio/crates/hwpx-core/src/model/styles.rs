use serde::{Deserialize, Serialize};

use crate::config::{fonts, palette};

use super::block_enums::{Alignment, ListKind};
use super::page_enums::{LineSpacingKind, RevisionKind, ScriptScope, TabAlign, TabLeader};
use super::units::{default_rel_sz, default_true, pt_to_hwpunit};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TabStop {
    pub pos_pt: f32,
    pub align: TabAlign,
    #[serde(default)]
    pub leader: TabLeader,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParaShape {
    pub alignment: Alignment,
    pub line_spacing_pct: u16,
    #[serde(default)]
    pub line_spacing_kind: LineSpacingKind,
    pub indent_level: u8,
    #[serde(default)]
    pub left_indent_pt: f32,
    pub first_line_indent_pt: f32,
    pub right_indent_pt: f32,
    pub space_before_pt: f32,
    pub space_after_pt: f32,
    pub list_kind: ListKind,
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
}

impl Default for ParaShape {
    fn default() -> Self {
        Self {
            alignment: Alignment::Justify,
            line_spacing_pct: 160,
            line_spacing_kind: LineSpacingKind::Percent,
            indent_level: 0,
            left_indent_pt: 0.0,
            first_line_indent_pt: 0.0,
            right_indent_pt: 0.0,
            space_before_pt: 0.0,
            space_after_pt: 0.0,
            list_kind: ListKind::None,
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
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub text: String,
    pub style: CharStyle,
}

impl Run {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: CharStyle::default(),
        }
    }

    pub fn styled(text: impl Into<String>, style: CharStyle) -> Self {
        Self {
            text: text.into(),
            style,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharStyle {
    pub font_name: String,
    #[serde(default)]
    pub latin_font_name: Option<String>,
    pub font_size_pt: f32,
    #[serde(default = "default_rel_sz")]
    pub rel_size_pct: u16,
    #[serde(default)]
    pub offset_pct: i16,
    pub char_ratio: u16,
    pub char_spacing: i16,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    #[serde(default)]
    pub outline: bool,
    #[serde(default)]
    pub shadow: bool,
    #[serde(default)]
    pub emboss: bool,
    #[serde(default)]
    pub engrave: bool,
    #[serde(default)]
    pub superscript: bool,
    #[serde(default)]
    pub subscript: bool,
    pub text_color: String,
    pub highlight_color: Option<String>,
    #[serde(default)]
    pub border_color: Option<String>,
}

impl Default for CharStyle {
    fn default() -> Self {
        Self {
            font_name: fonts::DEFAULT_FONT.to_string(),
            latin_font_name: None,
            font_size_pt: fonts::DEFAULT_SIZE_PT,
            rel_size_pct: 100,
            offset_pct: 0,
            char_ratio: 100,
            char_spacing: 0,
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            outline: false,
            shadow: false,
            emboss: false,
            engrave: false,
            superscript: false,
            subscript: false,
            text_color: palette::BLACK.to_string(),
            highlight_color: None,
            border_color: None,
        }
    }
}

impl CharStyle {
    pub fn font_for_script(&self, scope: ScriptScope) -> &str {
        match scope {
            ScriptScope::Latin => self.latin_font_name.as_deref().unwrap_or(&self.font_name),
            _ => &self.font_name,
        }
    }

    pub fn set_font_for_script(&mut self, scope: ScriptScope, font: &str) {
        match scope {
            ScriptScope::Latin => self.latin_font_name = Some(font.to_string()),
            ScriptScope::All => {
                self.font_name = font.to_string();
                self.latin_font_name = Some(font.to_string());
            }
            _ => self.font_name = font.to_string(),
        }
    }

    pub fn effective_font_size_pt(&self) -> f32 {
        let base = self.font_size_pt * (self.rel_size_pct.clamp(10, 250) as f32 / 100.0);
        if self.superscript || self.subscript {
            base * 0.68
        } else {
            base
        }
    }

    pub fn key(&self) -> CharStyleKey {
        CharStyleKey {
            font_name: self.font_name.clone(),
            latin_font_name: self.latin_font_name.clone(),
            height_hwpunit: pt_to_hwpunit(self.font_size_pt).max(100),
            rel_size_pct: self.rel_size_pct,
            offset_pct: self.offset_pct,
            char_ratio: self.char_ratio,
            char_spacing: self.char_spacing,
            bold: self.bold,
            italic: self.italic,
            underline: self.underline,
            strikethrough: self.strikethrough,
            outline: self.outline,
            shadow: self.shadow,
            emboss: self.emboss,
            engrave: self.engrave,
            superscript: self.superscript,
            subscript: self.subscript,
            text_color: self.text_color.to_ascii_uppercase(),
            highlight_color: self.highlight_color.as_ref().map(|c| c.to_ascii_uppercase()),
            border_color: self.border_color.as_ref().map(|c| c.to_ascii_uppercase()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CharStyleKey {
    pub font_name: String,
    pub latin_font_name: Option<String>,
    pub height_hwpunit: u32,
    pub rel_size_pct: u16,
    pub offset_pct: i16,
    pub char_ratio: u16,
    pub char_spacing: i16,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub outline: bool,
    pub shadow: bool,
    pub emboss: bool,
    pub engrave: bool,
    pub superscript: bool,
    pub subscript: bool,
    pub text_color: String,
    pub highlight_color: Option<String>,
    pub border_color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevisionEntry {
    pub id: u64,
    pub kind: RevisionKind,
    pub block_idx: usize,
    pub before: String,
    pub after: String,
    pub author: String,
    pub timestamp: String,
    pub accepted: Option<bool>,
}
