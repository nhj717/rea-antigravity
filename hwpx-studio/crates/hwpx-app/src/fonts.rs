use std::path::Path;
use std::sync::Arc;

use eframe::egui;
use hwpx_core::{CharStyle, ScriptScope};

pub use crate::theme::{
    apply_skin_theme, parse_hex_color, SkinPalette, SkinTheme, CROP_MARK_BLUE, HANCOM_BLUE,
    YACHAE_GREEN,
};

static APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/yachae-hangul.png");

struct FontSpec {
    data_key: &'static str,
    family_name: &'static str,
    paths: &'static [&'static str],
    secondary_fallback: Option<&'static str>,
}

const FONT_SPECS: &[FontSpec] = &[
    FontSpec {
        data_key: "kr_hcr_batang",
        family_name: "hcr_batang",
        paths: &[r"C:\Windows\Fonts\HANBatang.TTF", r"C:\Windows\Fonts\HANBatang.ttf"],
        secondary_fallback: None,
    },
    FontSpec {
        data_key: "kr_hcr_batang_bold",
        family_name: "hcr_batang_bold",
        paths: &[r"C:\Windows\Fonts\HANBatangB.TTF", r"C:\Windows\Fonts\HANBatangB.ttf"],
        secondary_fallback: Some("kr_hcr_batang"),
    },
    FontSpec {
        data_key: "kr_hcr_dotum",
        family_name: "hcr_dotum",
        paths: &[r"C:\Windows\Fonts\HANDotum.TTF", r"C:\Windows\Fonts\HANDotum.ttf"],
        secondary_fallback: None,
    },
    FontSpec {
        data_key: "kr_hcr_dotum_bold",
        family_name: "hcr_dotum_bold",
        paths: &[r"C:\Windows\Fonts\HANDotumB.TTF", r"C:\Windows\Fonts\HANDotumB.ttf"],
        secondary_fallback: Some("kr_hcr_dotum"),
    },
    FontSpec {
        data_key: "kr_gothic",
        family_name: "gothic",
        paths: &[
            r"C:\Windows\Fonts\malgun.ttf",
            r"C:\Windows\Fonts\NanumGothic.ttf",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
        ],
        secondary_fallback: None,
    },
    FontSpec {
        data_key: "kr_gothic_bold",
        family_name: "gothic_bold",
        paths: &[
            r"C:\Windows\Fonts\malgunbd.ttf",
            r"C:\Windows\Fonts\NanumGothicBold.ttf",
            "/Library/Fonts/NanumGothicBold.ttf",
            "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
            "/usr/share/fonts/truetype/nanum/NanumGothicBold.ttf",
        ],
        secondary_fallback: Some("kr_gothic"),
    },
    FontSpec {
        data_key: "kr_batang",
        family_name: "batang",
        paths: &[
            r"C:\Windows\Fonts\batang.ttc",
            r"C:\Windows\Fonts\H2MJRE.TTF",
            "/System/Library/Fonts/Supplemental/AppleMyungjo.ttf",
            "/Library/Fonts/NanumMyeongjo.ttc",
            "/usr/share/fonts/truetype/nanum/NanumMyeongjo.ttf",
        ],
        secondary_fallback: None,
    },
    FontSpec {
        data_key: "kr_gulim",
        family_name: "gulim",
        paths: &[
            r"C:\Windows\Fonts\gulim.ttc",
            "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
        ],
        secondary_fallback: None,
    },
];

#[derive(Debug, Clone, Default)]
pub struct LoadedFonts {
    pub has_hcr_batang: bool,
    pub has_hcr_batang_bold: bool,
    pub has_hcr_dotum: bool,
    pub has_hcr_dotum_bold: bool,
    pub has_gothic: bool,
    pub has_gothic_bold: bool,
    pub has_batang: bool,
    pub has_gulim: bool,
}

impl LoadedFonts {
    pub fn summary(&self) -> String {
        let mut names = Vec::new();
        if self.has_hcr_batang {
            names.push("함초롬바탕");
        } else if self.has_batang {
            names.push("바탕");
        }
        if self.has_hcr_dotum {
            names.push("함초롬돋움");
        }
        if self.has_gothic {
            names.push("맑은고딕");
        }
        if self.has_gothic_bold || self.has_hcr_batang_bold || self.has_hcr_dotum_bold {
            names.push("굵게");
        }
        if self.has_gulim {
            names.push("굴림");
        }
        if names.is_empty() {
            "기본 글꼴".to_string()
        } else {
            names.join("·")
        }
    }

    fn set_flag(&mut self, key: &str, val: bool) {
        match key {
            "kr_hcr_batang" => self.has_hcr_batang = val,
            "kr_hcr_batang_bold" => self.has_hcr_batang_bold = val,
            "kr_hcr_dotum" => self.has_hcr_dotum = val,
            "kr_hcr_dotum_bold" => self.has_hcr_dotum_bold = val,
            "kr_gothic" => self.has_gothic = val,
            "kr_gothic_bold" => self.has_gothic_bold = val,
            "kr_batang" => self.has_batang = val,
            "kr_gulim" => self.has_gulim = val,
            _ => {}
        }
    }

    fn has_flag(&self, key: &str) -> bool {
        matches!(
            (key, self.has_hcr_batang, self.has_hcr_batang_bold, self.has_hcr_dotum, self.has_hcr_dotum_bold, self.has_gothic, self.has_gothic_bold, self.has_batang, self.has_gulim),
            ("kr_hcr_batang", true, ..) | ("kr_hcr_batang_bold", _, true, ..) | ("kr_hcr_dotum", _, _, true, ..)
            | ("kr_hcr_dotum_bold", _, _, _, true, ..) | ("kr_gothic", _, _, _, _, true, ..) | ("kr_gothic_bold", _, _, _, _, _, true, ..)
            | ("kr_batang", _, _, _, _, _, _, true, ..) | ("kr_gulim", .., true)
        )
    }
}

pub fn load_window_icon() -> Option<Arc<egui::IconData>> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(Arc::new(egui::IconData { rgba: img.into_raw(), width, height }))
}

pub fn configure_korean_fonts(ctx: &egui::Context) -> LoadedFonts {
    let mut fonts = egui::FontDefinitions::default();
    let mut loaded = LoadedFonts::default();

    for spec in FONT_SPECS {
        for path in spec.paths {
            if Path::new(path).exists() {
                if let Ok(bytes) = std::fs::read(path) {
                    fonts.font_data.insert(spec.data_key.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
                    loaded.set_flag(spec.data_key, true);
                    break;
                }
            }
        }
    }

    if !loaded.has_gothic_bold {
        let mac_ttc = "/System/Library/Fonts/AppleSDGothicNeo.ttc";
        if Path::new(mac_ttc).exists() {
            if let Ok(bytes) = std::fs::read(mac_ttc) {
                let mut fd = egui::FontData::from_owned(bytes);
                fd.index = 5;
                fonts.font_data.insert("kr_gothic_bold".to_owned(), Arc::new(fd));
                loaded.has_gothic_bold = true;
            }
        }
    }

    let primary = if loaded.has_gothic {
        Some("kr_gothic")
    } else if loaded.has_batang {
        Some("kr_batang")
    } else if loaded.has_gulim {
        Some("kr_gulim")
    } else {
        None
    };

    if let Some(p) = primary {
        if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            prop.insert(0, p.to_owned());
        }
        if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            mono.push(p.to_owned());
        }
    }

    let fallback_list = |first: &str, second: Option<&str>| -> Vec<String> {
        let mut v = vec![first.to_owned()];
        if let Some(s) = second.filter(|&s| s != first) {
            v.push(s.to_owned());
        }
        if let Some(p) = primary.filter(|&p| !v.iter().any(|x| x == p)) {
            v.push(p.to_owned());
        }
        v
    };

    for spec in FONT_SPECS {
        if loaded.has_flag(spec.data_key) {
            let extra = (spec.data_key != "kr_gothic").then_some(spec.secondary_fallback).flatten();
            fonts.families.insert(egui::FontFamily::Name(spec.family_name.into()), fallback_list(spec.data_key, extra));
        }
    }

    ctx.set_fonts(fonts);
    loaded
}

pub fn font_id_for_scoped(
    style: &CharStyle,
    px: f32,
    loaded: &LoadedFonts,
    scope: ScriptScope,
) -> egui::FontId {
    let pick = |candidates: &[(bool, &str)]| -> egui::FontId {
        for &(avail, fam) in candidates {
            if avail {
                return egui::FontId::new(px, egui::FontFamily::Name(fam.into()));
            }
        }
        egui::FontId::proportional(px)
    };
    let b = style.bold;
    match style.font_for_script(scope) {
        "함초롬바탕" | "한컴바탕" | "HCR Batang" | "신명조" | "명조" | "HY신명조" | "휴먼명조"
        | "나눔명조" => pick(&[
            (b && loaded.has_hcr_batang_bold, "hcr_batang_bold"),
            (loaded.has_hcr_batang, "hcr_batang"),
            (loaded.has_batang, "batang"),
            (b && loaded.has_gothic_bold, "gothic_bold"),
        ]),
        "바탕" | "바탕체" | "Batang" | "궁서" | "궁서체" => pick(&[
            (b && loaded.has_hcr_batang_bold, "hcr_batang_bold"),
            (loaded.has_batang, "batang"),
            (loaded.has_hcr_batang, "hcr_batang"),
        ]),
        "함초롬돋움" | "한컴돋움" | "HCR Dotum" | "돋움" | "돋움체" | "Dotum" => pick(&[
            (b && loaded.has_hcr_dotum_bold, "hcr_dotum_bold"),
            (loaded.has_hcr_dotum, "hcr_dotum"),
            (b && loaded.has_gothic_bold, "gothic_bold"),
            (loaded.has_gothic, "gothic"),
        ]),
        "굴림" | "굴림체" | "Gulim" => pick(&[
            (loaded.has_gulim && !b, "gulim"),
            (b && loaded.has_hcr_dotum_bold, "hcr_dotum_bold"),
            (b && loaded.has_gothic_bold, "gothic_bold"),
            (loaded.has_gulim, "gulim"),
        ]),
        "맑은 고딕" | "Malgun Gothic" | "나눔고딕" | "Hancom Gothic" | "Calibri" | "Arial" => pick(&[
            (b && loaded.has_gothic_bold, "gothic_bold"),
            (loaded.has_gothic, "gothic"),
        ]),
        other if other.contains("바탕") || other.contains("명조") => pick(&[
            (b && loaded.has_hcr_batang_bold, "hcr_batang_bold"),
            (loaded.has_hcr_batang, "hcr_batang"),
            (loaded.has_batang, "batang"),
        ]),
        _ => pick(&[(b && loaded.has_gothic_bold, "gothic_bold")]),
    }
}

pub fn font_id_for(style: &CharStyle, px: f32, loaded: &LoadedFonts) -> egui::FontId {
    font_id_for_scoped(style, px, loaded, ScriptScope::Hangul)
}

pub fn make_text_format(
    style: &CharStyle,
    base_px: f32,
    loaded: &LoadedFonts,
    text_color: egui::Color32,
) -> egui::TextFormat {
    let scale = if style.superscript || style.subscript {
        0.68
    } else {
        (style.rel_size_pct as f32 / 100.0).clamp(0.4, 2.0)
    };
    let eff_px = (base_px * scale).clamp(6.0, 72.0);
    let color = if style.emboss || style.engrave {
        egui::Color32::from_rgb(90, 98, 112)
    } else if style.outline {
        egui::Color32::from_rgb(28, 72, 130)
    } else {
        text_color
    };
    let mut fmt = egui::TextFormat {
        font_id: font_id_for(style, eff_px, loaded),
        color,
        italics: style.italic,
        underline: if style.underline {
            egui::Stroke::new(1.1_f32, color)
        } else {
            egui::Stroke::NONE
        },
        strikethrough: if style.strikethrough {
            egui::Stroke::new(1.1_f32, color)
        } else {
            egui::Stroke::NONE
        },
        background: style
            .highlight_color
            .as_deref()
            .or(style.border_color.as_deref())
            .map(parse_hex_color)
            .unwrap_or(egui::Color32::TRANSPARENT),
        ..Default::default()
    };
    if style.superscript {
        fmt.valign = egui::Align::TOP;
    } else if style.subscript {
        fmt.valign = egui::Align::BOTTOM;
    }
    if style.char_spacing != 0 {
        fmt.extra_letter_spacing = style.char_spacing as f32 * 0.12;
    }
    if style.shadow {
        fmt.background = egui::Color32::from_rgba_unmultiplied(226, 232, 240, 90);
    }
    fmt
}
