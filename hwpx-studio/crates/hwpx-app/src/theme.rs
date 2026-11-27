use eframe::egui;

pub const HANCOM_BLUE: egui::Color32 = egui::Color32::from_rgb(27, 130, 210);
pub const HANCOM_BLUE_DARK: egui::Color32 = egui::Color32::from_rgb(20, 100, 172);
pub const YACHAE_GREEN: egui::Color32 = egui::Color32::from_rgb(34, 139, 87);
pub const CROP_MARK_BLUE: egui::Color32 = egui::Color32::from_rgb(184, 190, 200);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinTheme {
    Default,
    Pastel,
    Dark,
}

impl SkinTheme {
    pub fn label(self) -> &'static str {
        match self {
            SkinTheme::Default => "기본 스킨 (한컴 블루)",
            SkinTheme::Pastel => "파스텔 스킨 (야채 민트)",
            SkinTheme::Dark => "어두운 스킨 (다크)",
        }
    }

    pub fn palette(self) -> SkinPalette {
        match self {
            SkinTheme::Default => SkinPalette {
                accent: HANCOM_BLUE,
                accent_dark: HANCOM_BLUE_DARK,
                tab_bar_bg: egui::Color32::from_rgb(250, 250, 250),
                ribbon_bg: egui::Color32::from_rgb(254, 254, 254),
                quick_bar_bg: egui::Color32::from_rgb(252, 252, 252),
                doc_tab_strip_bg: egui::Color32::from_rgb(220, 220, 220),
                desk_bg: egui::Color32::from_rgb(220, 220, 220),
                sidebar_bg: egui::Color32::from_rgb(248, 249, 251),
                status_bg: egui::Color32::from_rgb(250, 250, 250),
                hairline: egui::Color32::from_rgb(220, 220, 220),
                text_primary: egui::Color32::from_rgb(34, 38, 46),
                text_muted: egui::Color32::from_rgb(106, 114, 126),
                ruler_bg: egui::Color32::from_rgb(251, 251, 251),
                ruler_margin: egui::Color32::from_rgb(228, 230, 234),
                ruler_active: egui::Color32::WHITE,
                is_dark: false,
            },
            SkinTheme::Pastel => SkinPalette {
                accent: egui::Color32::from_rgb(45, 138, 122),
                accent_dark: egui::Color32::from_rgb(31, 107, 94),
                tab_bar_bg: egui::Color32::from_rgb(250, 253, 252),
                ribbon_bg: egui::Color32::from_rgb(240, 247, 245),
                quick_bar_bg: egui::Color32::from_rgb(252, 254, 253),
                doc_tab_strip_bg: egui::Color32::from_rgb(228, 240, 237),
                desk_bg: egui::Color32::from_rgb(221, 232, 231),
                sidebar_bg: egui::Color32::from_rgb(246, 251, 249),
                status_bg: egui::Color32::from_rgb(235, 244, 241),
                hairline: egui::Color32::from_rgb(198, 219, 214),
                text_primary: egui::Color32::from_rgb(31, 51, 48),
                text_muted: egui::Color32::from_rgb(90, 118, 113),
                ruler_bg: egui::Color32::from_rgb(232, 242, 239),
                ruler_margin: egui::Color32::from_rgb(198, 218, 213),
                ruler_active: egui::Color32::WHITE,
                is_dark: false,
            },
            SkinTheme::Dark => SkinPalette {
                accent: egui::Color32::from_rgb(59, 138, 224),
                accent_dark: egui::Color32::from_rgb(37, 108, 189),
                tab_bar_bg: egui::Color32::from_rgb(34, 38, 46),
                ribbon_bg: egui::Color32::from_rgb(43, 48, 58),
                quick_bar_bg: egui::Color32::from_rgb(38, 43, 52),
                doc_tab_strip_bg: egui::Color32::from_rgb(29, 33, 40),
                desk_bg: egui::Color32::from_rgb(26, 29, 36),
                sidebar_bg: egui::Color32::from_rgb(36, 40, 49),
                status_bg: egui::Color32::from_rgb(32, 36, 44),
                hairline: egui::Color32::from_rgb(62, 69, 82),
                text_primary: egui::Color32::from_rgb(226, 232, 240),
                text_muted: egui::Color32::from_rgb(148, 163, 184),
                ruler_bg: egui::Color32::from_rgb(36, 40, 49),
                ruler_margin: egui::Color32::from_rgb(56, 62, 74),
                ruler_active: egui::Color32::from_rgb(76, 84, 98),
                is_dark: true,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SkinPalette {
    pub accent: egui::Color32,
    #[allow(dead_code)]
    pub accent_dark: egui::Color32,
    pub tab_bar_bg: egui::Color32,
    pub ribbon_bg: egui::Color32,
    pub quick_bar_bg: egui::Color32,
    pub doc_tab_strip_bg: egui::Color32,
    pub desk_bg: egui::Color32,
    pub sidebar_bg: egui::Color32,
    pub status_bg: egui::Color32,
    pub hairline: egui::Color32,
    pub text_primary: egui::Color32,
    pub text_muted: egui::Color32,
    pub ruler_bg: egui::Color32,
    pub ruler_margin: egui::Color32,
    pub ruler_active: egui::Color32,
    pub is_dark: bool,
}

pub fn apply_skin_theme(ctx: &egui::Context, skin: SkinTheme) {
    let pal = skin.palette();
    let mut visuals = if pal.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = pal.ribbon_bg;
    visuals.window_fill = if pal.is_dark {
        egui::Color32::from_rgb(40, 45, 55)
    } else {
        egui::Color32::WHITE
    };
    visuals.extreme_bg_color = if pal.is_dark {
        egui::Color32::from_rgb(30, 34, 42)
    } else {
        egui::Color32::WHITE
    };
    visuals.selection.bg_fill = if pal.is_dark {
        egui::Color32::from_rgb(44, 82, 130)
    } else {
        egui::Color32::from_rgb(214, 232, 252)
    };
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, pal.accent);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(5.0, 4.0);
    style.spacing.button_padding = egui::vec2(6.0, 3.0);
    ctx.set_style(style);
}

pub fn parse_hex_color(hex: &str) -> egui::Color32 {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&trimmed[0..2], 16),
            u8::from_str_radix(&trimmed[2..4], 16),
            u8::from_str_radix(&trimmed[4..6], 16),
        ) {
            return egui::Color32::from_rgb(r, g, b);
        }
    }
    egui::Color32::BLACK
}
