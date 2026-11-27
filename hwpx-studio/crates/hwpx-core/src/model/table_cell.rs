use serde::{Deserialize, Serialize};

use crate::config::{fonts, palette};

use super::block_enums::{Alignment, VertAlign};
use super::blocks::default_align_left;
use super::styles::CharStyle;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableRow {
    pub cells: Vec<TableCell>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableCell {
    pub text: String,
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underline: bool,
    #[serde(default)]
    pub strikethrough: bool,
    #[serde(default)]
    pub font_name: Option<String>,
    #[serde(default)]
    pub font_size_pt: Option<f32>,
    #[serde(default)]
    pub text_color: Option<String>,
    #[serde(default)]
    pub highlight_color: Option<String>,
    pub is_header: bool,
    pub col_span: u32,
    pub row_span: u32,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default = "default_align_left")]
    pub alignment: Alignment,
    #[serde(default)]
    pub vert_align: VertAlign,
    #[serde(default)]
    pub bg_color: Option<String>,
    #[serde(default)]
    pub border_color: Option<String>,
}

impl Default for TableCell {
    fn default() -> Self {
        Self::text("")
    }
}

impl TableCell {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            font_name: None,
            font_size_pt: None,
            text_color: None,
            highlight_color: None,
            is_header: false,
            col_span: 1,
            row_span: 1,
            hidden: false,
            alignment: Alignment::Left,
            vert_align: VertAlign::Middle,
            bg_color: None,
            border_color: None,
        }
    }

    pub fn header(text: impl Into<String>) -> Self {
        Self {
            bold: true,
            is_header: true,
            alignment: Alignment::Center,
            ..Self::text(text)
        }
    }

    pub fn to_char_style(&self) -> CharStyle {
        CharStyle {
            font_name: self
                .font_name
                .clone()
                .unwrap_or_else(|| fonts::DEFAULT_FONT.to_string()),
            font_size_pt: self.font_size_pt.unwrap_or(fonts::DEFAULT_SIZE_PT),
            bold: self.bold || self.is_header,
            italic: self.italic,
            underline: self.underline,
            strikethrough: self.strikethrough,
            text_color: self
                .text_color
                .clone()
                .unwrap_or_else(|| palette::BLACK.to_string()),
            highlight_color: self.highlight_color.clone(),
            ..CharStyle::default()
        }
    }

    pub fn apply_char_style(&mut self, st: &CharStyle) {
        self.bold = st.bold;
        self.italic = st.italic;
        self.underline = st.underline;
        self.strikethrough = st.strikethrough;
        self.font_name = (st.font_name != fonts::DEFAULT_FONT).then(|| st.font_name.clone());
        self.font_size_pt =
            ((st.font_size_pt - fonts::DEFAULT_SIZE_PT).abs() > 0.05).then_some(st.font_size_pt);
        self.text_color =
            (!st.text_color.eq_ignore_ascii_case(palette::BLACK)).then(|| st.text_color.clone());
        self.highlight_color = st.highlight_color.clone();
    }
}
