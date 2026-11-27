//! Centralized configuration constants, domain presets, typography defaults,
//! and linguistic rule tables for `hwpx-core`.

/// Conversion constants between OWPML HWPUNIT, points, and millimeters.
pub mod units {
    /// 1 pt = 100 HWPUNIT.
    pub const HWPUNIT_PER_PT: f32 = 100.0;
    /// 1 inch = 7200 HWPUNIT; 1 mm = 7200 / 25.4 HWPUNIT.
    pub const HWPUNIT_PER_MM: f32 = 7200.0 / 25.4;
    /// Default multi-column gap in millimeters.
    pub const DEFAULT_COL_GAP_MM: f32 = 8.0;
}

/// Default typography and built-in style font configuration.
pub mod fonts {
    pub const DEFAULT_FONT: &str = "함초롬바탕";
    pub const HEADING_FONT: &str = "함초롬돋움";
    pub const DEFAULT_SIZE_PT: f32 = 10.5;
    pub const H1_SIZE_PT: f32 = 20.0;
    pub const H2_SIZE_PT: f32 = 15.0;
    pub const H3_SIZE_PT: f32 = 12.5;
    pub const QUOTE_SIZE_PT: f32 = 10.5;

    /// Ordered font table seeded into every generated HWPX `header.xml`.
    pub const STYLE_REGISTRY_SEED_FONTS: &[&str] = &[
        "함초롬바탕",
        "함초롬돋움",
        "맑은 고딕",
        "바탕",
        "굴림",
    ];
}

/// Shared hex color constants across document defaults and OWPML serialization.
pub mod palette {
    pub const BLACK: &str = "#000000";
    pub const WHITE: &str = "#FFFFFF";
    pub const HANCOM_BLUE_ACCENT: &str = "#2B7CD3";
    pub const HANCOM_BLUE_TINT: &str = "#E8F1FC";
    pub const YACHAE_GREEN_TINT: &str = "#E6F4EA";
    pub const CLASSIC_HEADER_TINT: &str = "#EDF2F7";
    pub const TEXTBOX_DEFAULT_FILL: &str = "#F0F7FF";
    pub const DEFAULT_BORDER_GRAY: &str = "#718096";
    pub const HR_STROKE_GRAY: &str = "#968071";
}

/// Ordered list marker tables and Roman numeral lookup tables.
pub mod markers {
    pub const KOREAN_GANADA: &[&str] = &[
        "가", "나", "다", "라", "마", "바", "사", "아", "자", "차", "카", "타", "파", "하",
    ];
    pub const CIRCLED_NUMBERS: &[&str] = &[
        "①", "②", "③", "④", "⑤", "⑥", "⑦", "⑧", "⑨", "⑩", "⑪", "⑫", "⑬", "⑭", "⑮",
    ];
    pub const ROMAN_UPPER: &[(usize, &str)] = &[
        (1000, "M"), (900, "CM"), (500, "D"), (400, "CD"),
        (100, "C"),  (90, "XC"),  (50, "L"),  (40, "XL"),
        (10, "X"),   (9, "IX"),   (5, "V"),   (4, "IV"),
        (1, "I"),
    ];
    pub const ROMAN_LOWER: &[(usize, &str)] = &[
        (1000, "m"), (900, "cm"), (500, "d"), (400, "cd"),
        (100, "c"),  (90, "xc"),  (50, "l"),  (40, "xl"),
        (10, "x"),   (9, "ix"),   (5, "v"),   (4, "iv"),
        (1, "i"),
    ];
}

/// Standard paper size presets (dimensions and default margins in mm).
pub mod paper {
    #[derive(Debug, Clone, Copy)]
    pub struct PaperPreset {
        pub id: &'static str,
        pub label: &'static str,
        pub width_mm: f32,
        pub height_mm: f32,
        pub margin_lr_mm: f32,
        pub margin_tb_mm: f32,
        pub header_footer_mm: f32,
    }

    pub const A4: PaperPreset = PaperPreset {
        id: "A4",
        label: "A4 (210 × 297 mm)",
        width_mm: 210.0,
        height_mm: 297.0,
        margin_lr_mm: 30.0,
        margin_tb_mm: 20.0,
        header_footer_mm: 15.0,
    };
    pub const A3: PaperPreset = PaperPreset {
        id: "A3",
        label: "A3 (297 × 420 mm)",
        width_mm: 297.0,
        height_mm: 420.0,
        ..A4
    };
    pub const B4: PaperPreset = PaperPreset {
        id: "B4",
        label: "B4 (257 × 364 mm)",
        width_mm: 257.0,
        height_mm: 364.0,
        ..A4
    };
    pub const B5: PaperPreset = PaperPreset {
        id: "B5",
        label: "B5 (182 × 257 mm)",
        width_mm: 182.0,
        height_mm: 257.0,
        ..A4
    };
    pub const A5: PaperPreset = PaperPreset {
        id: "A5",
        label: "A5 (148 × 210 mm)",
        width_mm: 148.0,
        height_mm: 210.0,
        margin_lr_mm: 20.0,
        ..A4
    };
    pub const LETTER: PaperPreset = PaperPreset {
        id: "Letter",
        label: "Letter (215.9 × 279.4 mm)",
        width_mm: 215.9,
        height_mm: 279.4,
        margin_lr_mm: 25.4,
        margin_tb_mm: 25.4,
        header_footer_mm: 12.7,
    };
    pub const LEGAL: PaperPreset = PaperPreset {
        id: "Legal",
        label: "Legal (215.9 × 355.6 mm)",
        height_mm: 355.6,
        ..LETTER
    };

    pub const PRESETS: &[PaperPreset] = &[A4, A3, B4, B5, A5, LETTER, LEGAL];
}

/// Shared autocorrect, Korean proofreading, PII, and document password settings.
pub mod rules {
    /// Quick autocorrect substitutions shared by `hwpx-core` and live editor typing.
    pub const AUTOCORRECT_RULES: &[(&str, &str)] = &[
        ("(c)", "©"),
        ("(C)", "©"),
        ("(r)", "®"),
        ("(tm)", "™"),
        ("->", "→"),
        ("<-", "←"),
        ("...", "…"),
        ("--", "—"),
        ("  ", " "),
    ];

    /// Korean spacing / style proofreading checks: `(pattern, replacement, message)`.
    pub const PROOF_SPACING_RULES: &[(&str, &str, &str)] = &[
        ("할수있", "할 수 있", "의존 명사 '수' 띄어쓰기"),
        ("할수없", "할 수 없", "의존 명사 '수' 띄어쓰기"),
        ("될수있", "될 수 있", "의존 명사 '수' 띄어쓰기"),
        ("것이다", "것이다", ""),
        ("할것입니다", "할 것입니다", "의존 명사 '것' 띄어쓰기"),
        ("할수 ", "할 수 ", "의존 명사 '수' 띄어쓰기"),
        ("해야한다", "해야 한다", "보조 용언 '한다' 띄어쓰기"),
        ("안된다", "안 된다", "부정 부사 '안' 띄어쓰기"),
        ("되어진다", "된다", "이중 피동('되어지다') 교정"),
        ("틀림없다", "틀림없다", ""),
    ];

    /// Paired brackets and quotation marks checked for balance.
    pub const PROOF_PAIRED_PUNCT: &[(char, char, &str)] = &[
        ('(', ')', "소괄호 ()"),
        ('[', ']', "대괄호 []"),
        ('「', '」', "겹낫표 「」"),
        ('“', '”', "큰따옴표 “”"),
    ];

    /// Recognized Korean mobile and regional area code prefixes for PII detection.
    pub const KOREAN_PHONE_PREFIXES: &[&str] = &[
        "010", "011", "016", "017", "018", "019",
        "02", "031", "032", "033",
        "041", "042", "043",
        "051", "052", "053", "054", "055",
        "061", "062", "063", "064",
        "070",
    ];

    pub const PASSWORD_SALT_PREFIX: &str = "YachaeHangul-HWPX-2026:";
}
