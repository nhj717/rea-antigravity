use serde::{Deserialize, Serialize};

use crate::config::{fonts, palette, paper::{self, PaperPreset}};

use super::document::now_iso;
use super::page_enums::{ColumnKind, GutterSide, PageNumberFormat, PageNumberPos};
use super::units::{default_col_gap_mm, default_one_u16, default_true, mm_to_hwpunit};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Metadata {
    pub title: String,
    pub creator: String,
    pub subject: String,
    pub keywords: String,
    pub language: String,
    pub created_date: String,
    pub modified_date: String,
    pub read_only: bool,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub password_hash: Option<String>,
}

impl Default for Metadata {
    fn default() -> Self {
        let now = now_iso();
        Self {
            title: "빈 문서".to_string(),
            creator: "야채한글".to_string(),
            subject: String::new(),
            keywords: String::new(),
            language: "ko".to_string(),
            created_date: now.clone(),
            modified_date: now,
            read_only: false,
            description: String::new(),
            password_hash: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageSettings {
    pub width_mm: f32,
    pub height_mm: f32,
    pub margin_left_mm: f32,
    pub margin_right_mm: f32,
    pub margin_top_mm: f32,
    pub margin_bottom_mm: f32,
    pub header_mm: f32,
    pub footer_mm: f32,
    #[serde(default)]
    pub gutter_mm: f32,
    #[serde(default)]
    pub gutter_side: GutterSide,
    pub landscape: bool,
    pub columns: u8,
    #[serde(default = "default_col_gap_mm")]
    pub col_gap_mm: f32,
    #[serde(default)]
    pub col_divider_line: bool,
    #[serde(default)]
    pub col_kind: ColumnKind,
    #[serde(default)]
    pub line_grid: u16,
    #[serde(default)]
    pub char_grid: u16,
    pub page_border: bool,
    pub paper_tint: String,
    pub header_text: String,
    pub footer_text: String,
    pub page_number_pos: PageNumberPos,
    #[serde(default)]
    pub page_num_format: PageNumberFormat,
    #[serde(default = "default_one_u16")]
    pub page_num_start: u16,
    #[serde(default = "default_true")]
    pub page_num_dash: bool,
}

impl Default for PageSettings {
    fn default() -> Self {
        Self::a4()
    }
}

impl PageSettings {
    /// Builds `PageSettings` from a reusable paper preset definition.
    pub fn from_preset(preset: PaperPreset) -> Self {
        Self {
            width_mm: preset.width_mm,
            height_mm: preset.height_mm,
            margin_left_mm: preset.margin_lr_mm,
            margin_right_mm: preset.margin_lr_mm,
            margin_top_mm: preset.margin_tb_mm,
            margin_bottom_mm: if preset.id == "Letter" || preset.id == "Legal" {
                preset.margin_tb_mm
            } else {
                15.0
            },
            header_mm: preset.header_footer_mm,
            footer_mm: preset.header_footer_mm,
            gutter_mm: 0.0,
            gutter_side: GutterSide::Left,
            landscape: false,
            columns: 1,
            col_gap_mm: default_col_gap_mm(),
            col_divider_line: false,
            col_kind: ColumnKind::Newspaper,
            line_grid: 0,
            char_grid: 0,
            page_border: false,
            paper_tint: palette::WHITE.to_string(),
            header_text: String::new(),
            footer_text: String::new(),
            page_number_pos: PageNumberPos::None,
            page_num_format: PageNumberFormat::Digit,
            page_num_start: 1,
            page_num_dash: true,
        }
    }

    pub fn a4() -> Self {
        Self::from_preset(paper::A4)
    }

    pub fn a3() -> Self {
        Self::from_preset(paper::A3)
    }

    pub fn b4() -> Self {
        Self::from_preset(paper::B4)
    }

    pub fn b5() -> Self {
        Self::from_preset(paper::B5)
    }

    pub fn a5() -> Self {
        Self::from_preset(paper::A5)
    }

    pub fn letter() -> Self {
        Self::from_preset(paper::LETTER)
    }

    pub fn legal() -> Self {
        Self::from_preset(paper::LEGAL)
    }

    pub fn content_width_hwpunit(&self) -> u32 {
        let _ = fonts::DEFAULT_FONT;
        let w = if self.landscape {
            self.height_mm
        } else {
            self.width_mm
        };
        let g = if self.gutter_side == GutterSide::Top {
            0.0
        } else {
            self.gutter_mm
        };
        mm_to_hwpunit((w - self.margin_left_mm - self.margin_right_mm - g).max(40.0))
    }
}

#[derive(Debug, Clone)]
pub struct ArchiveEntryInfo {
    pub name: String,
    pub compression: String,
    pub compressed_size: u64,
    pub uncompressed_size: u64,
}

#[derive(Debug, Clone)]
pub struct PackageSummary {
    pub mimetype: Option<String>,
    pub mimetype_first_and_stored: bool,
    pub entries: Vec<ArchiveEntryInfo>,
}
