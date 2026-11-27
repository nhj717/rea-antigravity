use serde::{Deserialize, Serialize};

use crate::config::{fonts, markers};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShapeKind {
    Rectangle,
    RoundedRect,
    Ellipse,
    ArrowRight,
    Callout,
}

impl ShapeKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Rectangle => "사각형",
            Self::RoundedRect => "둥근 사각형",
            Self::Ellipse => "타원",
            Self::ArrowRight => "오른쪽 화살표",
            Self::Callout => "말풍선",
        }
    }

    pub fn as_tag(self) -> &'static str {
        match self {
            Self::Rectangle => "rect",
            Self::RoundedRect => "roundrect",
            Self::Ellipse => "ellipse",
            Self::ArrowRight => "arrow",
            Self::Callout => "callout",
        }
    }

    pub fn from_tag(tag: &str) -> Self {
        match tag.to_ascii_lowercase().as_str() {
            "roundrect" => Self::RoundedRect,
            "ellipse" => Self::Ellipse,
            "arrow" | "arrow_right" => Self::ArrowRight,
            "callout" => Self::Callout,
            _ => Self::Rectangle,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ListKind {
    None,
    Bullet,
    Numbered,
    KoreanGanada,
    Circled,
}

impl ListKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "없음",
            Self::Bullet => "글머리표 (•)",
            Self::Numbered => "번호 (1. 2.)",
            Self::KoreanGanada => "가나다 (가. 나.)",
            Self::Circled => "원문자 (① ②)",
        }
    }

    pub fn marker(self, index_zero_based: usize) -> String {
        match self {
            Self::None => String::new(),
            Self::Bullet => "• ".to_string(),
            Self::Numbered => format!("{}. ", index_zero_based + 1),
            Self::KoreanGanada => {
                let letters = markers::KOREAN_GANADA;
                format!("{}. ", letters[index_zero_based % letters.len()])
            }
            Self::Circled => {
                let nums = markers::CIRCLED_NUMBERS;
                format!("{} ", nums[index_zero_based % nums.len()])
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeadingLevel {
    Body,
    H1,
    H2,
    H3,
    Quote,
}

impl HeadingLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Body => "바탕글",
            Self::H1 => "개요 1 (제목 1)",
            Self::H2 => "개요 2 (제목 2)",
            Self::H3 => "개요 3 (제목 3)",
            Self::Quote => "인용구",
        }
    }

    pub fn default_size_pt(self) -> f32 {
        match self {
            Self::Body => fonts::DEFAULT_SIZE_PT,
            Self::H1 => fonts::H1_SIZE_PT,
            Self::H2 => fonts::H2_SIZE_PT,
            Self::H3 => fonts::H3_SIZE_PT,
            Self::Quote => fonts::QUOTE_SIZE_PT,
        }
    }

    pub fn style_id(self) -> usize {
        match self {
            Self::Body => 0,
            Self::H1 => 1,
            Self::H2 => 2,
            Self::H3 => 3,
            Self::Quote => 4,
        }
    }

    pub fn from_style_id(id: usize) -> Self {
        match id {
            1 => Self::H1,
            2 => Self::H2,
            3 => Self::H3,
            4 => Self::Quote,
            _ => Self::Body,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum VertAlign {
    Top,
    #[default]
    Middle,
    Bottom,
}

impl VertAlign {
    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::Top => "TOP",
            Self::Middle => "CENTER",
            Self::Bottom => "BOTTOM",
        }
    }

    pub fn from_hwpx(val: &str) -> Self {
        match val.to_ascii_uppercase().as_str() {
            "TOP" => Self::Top,
            "BOTTOM" => Self::Bottom,
            _ => Self::Middle,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Top => "위",
            Self::Middle => "가운데",
            Self::Bottom => "아래",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum BlockAlign {
    Left,
    #[default]
    Center,
    Right,
}

impl BlockAlign {
    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::Left => "LEFT",
            Self::Center => "CENTER",
            Self::Right => "RIGHT",
        }
    }

    pub fn from_hwpx(val: &str) -> Self {
        match val.to_ascii_uppercase().as_str() {
            "LEFT" => Self::Left,
            "RIGHT" => Self::Right,
            _ => Self::Center,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "왼쪽",
            Self::Center => "가운데",
            Self::Right => "오른쪽",
        }
    }

    pub fn to_alignment(self) -> Alignment {
        match self {
            Self::Left => Alignment::Left,
            Self::Center => Alignment::Center,
            Self::Right => Alignment::Right,
        }
    }

    pub fn from_alignment(align: Alignment) -> Self {
        match align {
            Alignment::Left => Self::Left,
            Alignment::Right => Self::Right,
            _ => Self::Center,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Alignment {
    #[default]
    Justify,
    Left,
    Center,
    Right,
    Distribute,
    Divide,
}

impl Alignment {
    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::Justify => "JUSTIFY",
            Self::Left => "LEFT",
            Self::Center => "CENTER",
            Self::Right => "RIGHT",
            Self::Distribute => "DISTRIBUTE",
            Self::Divide => "DISTRIBUTE_SPACE",
        }
    }

    pub fn from_hwpx(val: &str) -> Self {
        match val.to_ascii_uppercase().as_str() {
            "LEFT" => Self::Left,
            "CENTER" => Self::Center,
            "RIGHT" => Self::Right,
            "DISTRIBUTE" => Self::Distribute,
            "DISTRIBUTE_SPACE" | "DIVIDE" => Self::Divide,
            _ => Self::Justify,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Justify => "양쪽",
            Self::Left => "왼쪽",
            Self::Center => "가운데",
            Self::Right => "오른쪽",
            Self::Distribute => "배분",
            Self::Divide => "나눔",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TableStylePreset {
    Classic,
    HancomBlue,
    YachaeGreen,
    Striped,
}

impl TableStylePreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "기본 회색",
            Self::HancomBlue => "한컴 블루",
            Self::YachaeGreen => "야채 그린",
            Self::Striped => "줄무늬",
        }
    }
}
