use serde::{Deserialize, Serialize};

use crate::config::markers::{CIRCLED_NUMBERS, KOREAN_GANADA, ROMAN_UPPER};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PageNumberFormat {
    #[default]
    Digit,
    RomanUpper,
    RomanLower,
    AlphaUpper,
    AlphaLower,
    HangulGanada,
    Circled,
}

impl PageNumberFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::Digit => "1, 2, 3",
            Self::RomanUpper => "I, II, III",
            Self::RomanLower => "i, ii, iii",
            Self::AlphaUpper => "A, B, C",
            Self::AlphaLower => "a, b, c",
            Self::HangulGanada => "가, 나, 다",
            Self::Circled => "①, ②, ③",
        }
    }

    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::Digit => "DIGIT",
            Self::RomanUpper => "ROMAN_CAPITAL",
            Self::RomanLower => "ROMAN_SMALL",
            Self::AlphaUpper => "LATIN_CAPITAL",
            Self::AlphaLower => "LATIN_SMALL",
            Self::HangulGanada => "HANGUL_SYLLABLE",
            Self::Circled => "CIRCLED_DIGIT",
        }
    }

    pub fn from_hwpx(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "ROMAN_CAPITAL" => Self::RomanUpper,
            "ROMAN_SMALL" => Self::RomanLower,
            "LATIN_CAPITAL" => Self::AlphaUpper,
            "LATIN_SMALL" => Self::AlphaLower,
            "HANGUL_SYLLABLE" => Self::HangulGanada,
            "CIRCLED_DIGIT" => Self::Circled,
            _ => Self::Digit,
        }
    }

    pub fn format_num(self, n: usize, with_dash: bool) -> String {
        let base = match self {
            Self::Digit => n.to_string(),
            Self::RomanUpper => to_roman(n, true),
            Self::RomanLower => to_roman(n, false),
            Self::AlphaUpper => {
                let c = (b'A' + ((n.saturating_sub(1)) % 26) as u8) as char;
                c.to_string()
            }
            Self::AlphaLower => {
                let c = (b'a' + ((n.saturating_sub(1)) % 26) as u8) as char;
                c.to_string()
            }
            Self::HangulGanada => KOREAN_GANADA[n.saturating_sub(1) % KOREAN_GANADA.len()].to_string(),
            Self::Circled => CIRCLED_NUMBERS[n.saturating_sub(1) % CIRCLED_NUMBERS.len()].to_string(),
        };
        if with_dash {
            format!("- {base} -")
        } else {
            base
        }
    }
}

fn to_roman(mut num: usize, upper: bool) -> String {
    if num == 0 {
        return "0".to_string();
    }
    let mut s = String::new();
    for &(v, sym) in ROMAN_UPPER {
        while num >= v {
            s.push_str(sym);
            num -= v;
        }
    }
    if upper {
        s
    } else {
        s.to_ascii_lowercase()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum GutterSide {
    #[default]
    Left,
    BothSides,
    Top,
}

impl GutterSide {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "왼쪽",
            Self::BothSides => "맞쪽",
            Self::Top => "위로",
        }
    }

    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::Left => "LEFT_ONLY",
            Self::BothSides => "LEFT_RIGHT",
            Self::Top => "TOP_ONLY",
        }
    }

    pub fn from_hwpx(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "LEFT_RIGHT" => Self::BothSides,
            "TOP_ONLY" => Self::Top,
            _ => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ColumnKind {
    #[default]
    Newspaper,
    Balanced,
    Parallel,
}

impl ColumnKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Newspaper => "일반 다단",
            Self::Balanced => "배분 다단",
            Self::Parallel => "평행 다단",
        }
    }

    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::Newspaper => "NEWSPAPER",
            Self::Balanced => "BALANCED_NEWSPAPER",
            Self::Parallel => "PARALLEL",
        }
    }

    pub fn from_hwpx(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "BALANCED_NEWSPAPER" => Self::Balanced,
            "PARALLEL" => Self::Parallel,
            _ => Self::Newspaper,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PageNumberPos {
    None,
    TopLeft,
    TopCenter,
    TopRight,
    InsideTop,
    OutsideTop,
    BottomLeft,
    BottomCenter,
    BottomRight,
    InsideBottom,
    OutsideBottom,
}

impl PageNumberPos {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "없음",
            Self::TopLeft => "위쪽 왼쪽",
            Self::TopCenter => "위쪽 가운데",
            Self::TopRight => "위쪽 오른쪽",
            Self::InsideTop => "안쪽 위",
            Self::OutsideTop => "바깥쪽 위",
            Self::BottomLeft => "아래쪽 왼쪽",
            Self::BottomCenter => "아래쪽 가운데",
            Self::BottomRight => "아래쪽 오른쪽",
            Self::InsideBottom => "안쪽 아래",
            Self::OutsideBottom => "바깥쪽 아래",
        }
    }

    pub fn is_top(self) -> bool {
        matches!(
            self,
            Self::TopLeft | Self::TopCenter | Self::TopRight | Self::InsideTop | Self::OutsideTop
        )
    }

    pub fn is_bottom(self) -> bool {
        matches!(
            self,
            Self::BottomLeft
                | Self::BottomCenter
                | Self::BottomRight
                | Self::InsideBottom
                | Self::OutsideBottom
        )
    }

    pub fn resolve_side(self, page_num_1based: usize) -> Self {
        let even = page_num_1based.is_multiple_of(2);
        match self {
            Self::InsideTop => if even { Self::TopRight } else { Self::TopLeft },
            Self::OutsideTop => if even { Self::TopLeft } else { Self::TopRight },
            Self::InsideBottom => if even { Self::BottomRight } else { Self::BottomLeft },
            Self::OutsideBottom => if even { Self::BottomLeft } else { Self::BottomRight },
            other => other,
        }
    }

    pub fn as_hwpx(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::TopLeft => Some("TOP_LEFT"),
            Self::TopCenter => Some("TOP_CENTER"),
            Self::TopRight => Some("TOP_RIGHT"),
            Self::InsideTop => Some("TOP_INSIDE"),
            Self::OutsideTop => Some("TOP_OUTSIDE"),
            Self::BottomLeft => Some("BOTTOM_LEFT"),
            Self::BottomCenter => Some("BOTTOM_CENTER"),
            Self::BottomRight => Some("BOTTOM_RIGHT"),
            Self::InsideBottom => Some("BOTTOM_INSIDE"),
            Self::OutsideBottom => Some("BOTTOM_OUTSIDE"),
        }
    }

    pub fn from_hwpx(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "TOP_LEFT" => Self::TopLeft,
            "TOP_CENTER" => Self::TopCenter,
            "TOP_RIGHT" => Self::TopRight,
            "TOP_INSIDE" => Self::InsideTop,
            "TOP_OUTSIDE" => Self::OutsideTop,
            "BOTTOM_LEFT" => Self::BottomLeft,
            "BOTTOM_CENTER" => Self::BottomCenter,
            "BOTTOM_RIGHT" => Self::BottomRight,
            "BOTTOM_INSIDE" => Self::InsideBottom,
            "BOTTOM_OUTSIDE" => Self::OutsideBottom,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ObjectWrap {
    #[default]
    TopAndBottom,
    Square,
    Tight,
    BehindText,
    InFrontOfText,
}

impl ObjectWrap {
    pub fn label(self) -> &'static str {
        match self {
            Self::TopAndBottom => "자리 차지",
            Self::Square => "어울림",
            Self::Tight => "글자와 어울림(좁게)",
            Self::BehindText => "글 뒤로",
            Self::InFrontOfText => "글 앞으로",
        }
    }

    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::TopAndBottom => "TOP_AND_BOTTOM",
            Self::Square => "SQUARE",
            Self::Tight => "TIGHT",
            Self::BehindText => "BEHIND_TEXT",
            Self::InFrontOfText => "IN_FRONT_OF_TEXT",
        }
    }

    pub fn from_hwpx(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "SQUARE" => Self::Square,
            "TIGHT" => Self::Tight,
            "BEHIND_TEXT" => Self::BehindText,
            "IN_FRONT_OF_TEXT" => Self::InFrontOfText,
            _ => Self::TopAndBottom,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ScriptScope {
    #[default]
    All,
    Hangul,
    Latin,
    Hanja,
    Symbol,
}

impl ScriptScope {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "대표",
            Self::Hangul => "한글",
            Self::Latin => "영문",
            Self::Hanja => "한자",
            Self::Symbol => "기호",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum LineSpacingKind {
    #[default]
    Percent,
    FixedPt,
    AtLeastPt,
}

impl LineSpacingKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Percent => "글자에 따라",
            Self::FixedPt => "고정 값",
            Self::AtLeastPt => "여백만 지정",
        }
    }

    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::Percent => "PERCENT",
            Self::FixedPt => "FIXED",
            Self::AtLeastPt => "AT_LEAST",
        }
    }

    pub fn from_hwpx(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "FIXED" => Self::FixedPt,
            "AT_LEAST" => Self::AtLeastPt,
            _ => Self::Percent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TabAlign {
    #[default]
    Left,
    Center,
    Right,
    Decimal,
}

impl TabAlign {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "왼쪽 탭",
            Self::Center => "가운데 탭",
            Self::Right => "오른쪽 탭",
            Self::Decimal => "소수점 탭",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Left => Self::Center,
            Self::Center => Self::Right,
            Self::Right => Self::Decimal,
            Self::Decimal => Self::Left,
        }
    }

    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::Left => "LEFT",
            Self::Center => "CENTER",
            Self::Right => "RIGHT",
            Self::Decimal => "DECIMAL",
        }
    }

    pub fn from_hwpx(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "CENTER" => Self::Center,
            "RIGHT" => Self::Right,
            "DECIMAL" => Self::Decimal,
            _ => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TabLeader {
    #[default]
    None,
    Dot,
    Dash,
    Solid,
}

impl TabLeader {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "없음",
            Self::Dot => "점선 (....)",
            Self::Dash => "파선 (----)",
            Self::Solid => "실선 (____)",
        }
    }

    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Dot => "DOT",
            Self::Dash => "DASH",
            Self::Solid => "SOLID",
        }
    }

    pub fn from_hwpx(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "DOT" => Self::Dot,
            "DASH" => Self::Dash,
            "SOLID" => Self::Solid,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RevisionKind {
    #[default]
    Edit,
    Insert,
    Delete,
    Format,
}

impl RevisionKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Edit => "수정",
            Self::Insert => "삽입",
            Self::Delete => "삭제",
            Self::Format => "서식",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RevisionViewMode {
    #[default]
    AllMarkup,
    NoMarkup,
    Original,
    Final,
}

impl RevisionViewMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::AllMarkup => "모든 변경 내용 표시",
            Self::NoMarkup => "검토 표시 숨김",
            Self::Original => "원본",
            Self::Final => "최종본",
        }
    }
}
