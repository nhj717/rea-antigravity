//! Centralized configuration constants, UI metrics, palettes, presets,
//! and static reference tables for `hwpx-app` (`yachae-hangul`).

use hwpx_core::ShapeKind;

/// Top-level window geometry and application titles.
pub mod window {
    pub const APP_ID: &str = "야채한글";
    pub const INITIAL_TITLE: &str = "야채한글 2018 — KS X 6101 한글 문서 편집기";
    pub const DEFAULT_SIZE: [f32; 2] = [1400.0, 890.0];
    pub const MIN_SIZE: [f32; 2] = [920.0, 600.0];
}

/// Shared UI control metrics.
pub mod metrics {
    pub const TAB_BTN_HEIGHT: f32 = 24.0;
    pub const MENU_ROW_DROPDOWN_PAD_X: f32 = 10.0;
    pub const MENU_ROW_BACKSTAGE_PAD_X: f32 = 8.0;
    pub const PX_PER_MM: f32 = 3.55;
    pub const PX_PER_PT: f32 = PX_PER_MM * (25.4 / 72.0);
}

/// Fonts, swatches, paper presets, character maps, equations, Hanja dictionary, and snippets.
pub mod presets {
    use super::ShapeKind;

    /// Primary selectable font families in toolbars and dialogs.
    pub const FONT_FAMILIES: &[&str] = &[
        "함초롬바탕",
        "함초롬돋움",
        "맑은 고딕",
        "바탕",
        "굴림",
        "Calibri",
        "Arial",
    ];

    /// Standard Korean font choices shown in general settings.
    pub const DEFAULT_FONT_CHOICES: &[&str] = &[
        "함초롬바탕",
        "함초롬돋움",
        "맑은 고딕",
        "바탕",
        "굴림",
    ];

    /// Line-spacing percentage presets shown on the Format ribbon tab.
    pub const LINE_SPACING_PRESETS_PCT: &[u16] = &[120, 130, 150, 160, 180, 200, 240];

    /// Quick-bar text color palette `(hex, rgb, tooltip)`.
    pub const QUICK_TEXT_COLORS: &[(&str, [u8; 3], &str)] = &[
        ("#000000", [0, 0, 0], "검정"),
        ("#1B4F72", [27, 79, 114], "남색"),
        ("#1B82D2", [27, 130, 210], "한컴 블루"),
        ("#15803D", [21, 128, 61], "초록"),
        ("#B91C1C", [185, 28, 28], "빨강"),
    ];

    /// Char-shape dialog extended RGB swatches `(hex, rgb)`.
    pub const DIALOG_TEXT_COLORS: &[(&str, [u8; 3])] = &[
        ("#000000", [0, 0, 0]),
        ("#1B4F72", [27, 79, 114]),
        ("#2B7CD3", [27, 130, 210]),
        ("#15803D", [21, 128, 61]),
        ("#B91C1C", [185, 28, 28]),
        ("#6D28D9", [109, 40, 217]),
    ];

    /// Table cell background color swatches `(label, hex)`.
    pub const TABLE_CELL_BG_SWATCHES: &[(&str, &str)] = &[
        ("흰색", "#FFFFFF"),
        ("연파랑", "#DCEBFF"),
        ("연초록", "#DCF5E4"),
        ("노랑", "#FFF6CC"),
        ("분홍", "#FDE2E4"),
        ("회색", "#E2E8F0"),
    ];

    /// Table cell border color swatches `(label, hex)`.
    pub const TABLE_CELL_BORDER_SWATCHES: &[(&str, &str)] = &[
        ("흰색", "#FFFFFF"),
        ("연파랑", "#7DA7D9"),
        ("연초록", "#6EB28A"),
        ("노랑", "#D69E2E"),
        ("분홍", "#E07A86"),
        ("회색", "#64748B"),
    ];

    /// Shape dialog theme presets `(label, fill_hex, stroke_hex)`.
    pub const SHAPE_COLOR_THEMES: &[(&str, &str, &str)] = &[
        ("한컴 블루", "#E8F1FC", "#2B7CD3"),
        ("야채 그린", "#E6F4EA", "#15803D"),
        ("노랑 강조", "#FEF9C3", "#CA8A04"),
        ("슬레이트", "#F1F5F9", "#475569"),
    ];

    /// Available shape kinds in the shape insertion dialog.
    pub const SHAPE_KINDS: &[ShapeKind] = &[
        ShapeKind::Rectangle,
        ShapeKind::RoundedRect,
        ShapeKind::Ellipse,
        ShapeKind::ArrowRight,
        ShapeKind::Callout,
    ];

    /// Paper tint swatches in the Page Setup dialog.
    pub const PAPER_TINT_SWATCHES: &[(&str, &str)] = &[
        ("#FFFFFF", "흰색"),
        ("#FFFDF5", "미색"),
        ("#F4FBF6", "연녹"),
    ];

    /// Character map symbol categories.
    pub const CHAR_MAP_CATEGORIES: &[(&str, &[&str])] = &[
        (
            "기호/문장부호",
            &[
                "※", "★", "☆", "○", "●", "◎", "◇", "◆", "□", "■", "△", "▲", "▽", "▼",
                "♠", "♣", "♥", "♦", "♪", "♬", "☎", "☏", "㈜", "㉿", "·", "…", "―", "「", "」",
                "『", "』",
            ],
        ),
        (
            "화살표",
            &[
                "→", "←", "↑", "↓", "↔", "↕", "↗", "↘", "↙", "↖", "⇒", "⇐", "⇔", "▶", "◀",
                "▷", "◁",
            ],
        ),
        (
            "단위/수학",
            &[
                "℃", "℉", "㎡", "㎥", "㎞", "㎝", "㎜", "㎏", "￦", "￥", "€", "£", "±", "×",
                "÷", "≠", "≤", "≥", "≈", "∞", "√", "∑", "π", "°", "‰",
            ],
        ),
        (
            "원문자/괄호",
            &[
                "①", "②", "③", "④", "⑤", "⑥", "⑦", "⑧", "⑨", "⑩", "⑪", "⑫", "⑬", "⑭",
                "⑮", "㉠", "㉡", "㉢", "㉣", "㉤", "ⓐ", "ⓑ", "ⓒ", "【", "】", "〔", "〕",
                "〈", "〉", "《", "》",
            ],
        ),
    ];

    /// Quick equation editor symbols.
    pub const EQUATION_SYMBOLS: &[&str] = &[
        "∑", "∫", "√", "π", "∞", "±", "×", "÷", "≠", "≤", "≥", "≈", "α", "β", "Δ", "²", "³",
    ];

    /// Common Korean Hanja conversion dictionary `(hangul, hanja)`.
    pub const HANJA_DICTIONARY: &[(&str, &str)] = &[
        ("대한민국", "大韓民國"), ("한국", "韓國"), ("문서", "文書"), ("보고서", "報告書"), ("회의록", "會議錄"),
        ("공문서", "公文書"), ("기안", "起案"), ("결재", "決裁"), ("협조", "協助"), ("검토", "檢討"),
        ("승인", "承認"), ("확인", "確認"), ("점검", "點檢"), ("계획", "計劃"), ("추진", "推進"),
        ("현황", "現況"), ("배경", "背景"), ("목적", "目的"), ("근거", "根據"), ("기준", "基準"),
        ("절차", "節次"), ("방안", "方案"), ("대책", "對策"), ("전략", "戰略"), ("목표", "目標"),
        ("성과", "成果"), ("결과", "結果"), ("결론", "結論"), ("내용", "內容"), ("항목", "項目"),
        ("사항", "事項"), ("비고", "備考"), ("참고", "參考"), ("첨부", "添附"), ("기타", "其他"),
        ("담당자", "擔當者"), ("책임자", "責任者"), ("작성자", "作成者"), ("대표자", "代表者"), ("기관", "機關"),
        ("부서", "部署"), ("위원회", "委員會"), ("본부", "本部"), ("회사", "會社"), ("기업", "企業"),
        ("산업", "産業"), ("경제", "經濟"), ("사회", "社會"), ("문화", "文化"), ("교육", "敎育"),
        ("기술", "技術"), ("정보", "情報"), ("보안", "保安"), ("개인정보", "個人情報"), ("표준", "標準"),
        ("품질", "品質"), ("생산", "生産"), ("관리", "管理"), ("운영", "運營"), ("개발", "開發"),
        ("연구", "硏究"), ("분석", "分析"), ("평가", "評價"), ("개선", "改善"), ("감사", "監査"),
        ("예산", "豫算"), ("결산", "決算"), ("계약", "契約"), ("규정", "規定"), ("지침", "指針"),
        ("법률", "法律"), ("제도", "制度"), ("정책", "政策"), ("행정", "行政"), ("요청", "要請"),
        ("안내", "案內"), ("공지", "公知"), ("발표", "發表"), ("납품", "納品"), ("완료", "完了"),
        ("진행", "進行"), ("예정", "豫定"), ("기간", "期間"), ("일자", "日字"), ("특수", "特殊"),
    ];

    /// Built-in snippet presets for `상용구 (Ctrl+F3)`.
    pub const SNIPPET_PRESETS: &[(&str, &str)] = &[
        ("공문 인사말", "1. 귀 기관의 무궁한 발전을 기원합니다."),
        ("협조 요청", "2. 아래와 같이 협조를 요청하오니 검토 후 회신하여 주시기 바랍니다."),
        ("첨부 안내", "붙임  관련 자료 1부.  끝."),
        ("기밀 표시", "※ 본 문서는 대외비이므로 무단 복제 및 배포를 금합니다."),
        ("결재란 문구", "담당:          팀장:          부서장:          대표이사:"),
    ];
}
