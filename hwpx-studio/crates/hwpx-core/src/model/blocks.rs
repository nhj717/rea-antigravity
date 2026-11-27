use serde::{Deserialize, Serialize};

use crate::config::palette::{HANCOM_BLUE_ACCENT, HANCOM_BLUE_TINT, TEXTBOX_DEFAULT_FILL};

use super::block_enums::{Alignment, BlockAlign, HeadingLevel, ShapeKind};
use super::page_enums::ObjectWrap;
use super::paragraph::Paragraph;
use super::styles::{CharStyle, ParaShape};
use super::table::Table;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomStyleDef {
    pub name: String,
    pub heading: HeadingLevel,
    pub char_style: CharStyle,
    pub para_shape: ParaShape,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Block {
    Paragraph(Paragraph),
    Table(Table),
    Image(ImageBlock),
    TextBox(TextBoxBlock),
    Shape(ShapeBlock),
    HorizontalRule,
    PageBreak,
    ColumnBreak,
}

pub(super) fn default_align_left() -> Alignment {
    Alignment::Left
}

fn default_align_center() -> Alignment {
    Alignment::Center
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShapeBlock {
    pub kind: ShapeKind,
    pub text: String,
    pub width_mm: f32,
    pub height_mm: f32,
    pub fill_color: String,
    pub stroke_color: String,
    #[serde(default)]
    pub alignment: BlockAlign,
    #[serde(default = "default_align_center")]
    pub text_alignment: Alignment,
    #[serde(default)]
    pub wrap_mode: ObjectWrap,
    #[serde(default)]
    pub text_style: CharStyle,
}

impl ShapeBlock {
    pub fn new(kind: ShapeKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            width_mm: 90.0,
            height_mm: 28.0,
            fill_color: HANCOM_BLUE_TINT.to_string(),
            stroke_color: HANCOM_BLUE_ACCENT.to_string(),
            alignment: BlockAlign::Center,
            text_alignment: Alignment::Center,
            wrap_mode: ObjectWrap::TopAndBottom,
            text_style: CharStyle {
                font_size_pt: 11.0,
                ..CharStyle::default()
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageBlock {
    pub id: String,
    pub filename: String,
    pub mime_type: String,
    pub width_mm: f32,
    pub caption: String,
    pub bytes: Vec<u8>,
    #[serde(default)]
    pub alignment: BlockAlign,
    #[serde(default)]
    pub wrap_mode: ObjectWrap,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextBoxBlock {
    pub title: String,
    pub text: String,
    pub border_color: String,
    pub fill_color: String,
    #[serde(default = "default_align_left")]
    pub alignment: Alignment,
    #[serde(default)]
    pub wrap_mode: ObjectWrap,
    #[serde(default)]
    pub text_style: CharStyle,
}

impl Default for TextBoxBlock {
    fn default() -> Self {
        Self {
            title: "글상자".to_string(),
            text: String::new(),
            border_color: HANCOM_BLUE_ACCENT.to_string(),
            fill_color: TEXTBOX_DEFAULT_FILL.to_string(),
            alignment: Alignment::Left,
            wrap_mode: ObjectWrap::TopAndBottom,
            text_style: CharStyle::default(),
        }
    }
}
