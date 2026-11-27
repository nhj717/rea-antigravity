use eframe::egui;

use crate::icons::{paint_icon, IconKind};
use crate::theme::HANCOM_BLUE;

/// Shared active/hover surface color resolver for ribbon, quick-bar, and toolbar buttons.
pub fn button_fill_color(
    active: bool,
    hovered: bool,
    dark: bool,
    active_rgb: (egui::Color32, egui::Color32),
    hover_rgb: (egui::Color32, egui::Color32),
) -> egui::Color32 {
    if active {
        if dark { active_rgb.1 } else { active_rgb.0 }
    } else if hovered {
        if dark { hover_rgb.1 } else { hover_rgb.0 }
    } else {
        egui::Color32::TRANSPARENT
    }
}

/// Visual geometry preset for square toolbar icon buttons across quick-bar & ribbon.
#[derive(Clone, Copy)]
pub struct QuickBtnPreset {
    pub height: f32,
    pub corner: f32,
    pub active_stroke: bool,
    pub active_rgb: (egui::Color32, egui::Color32),
    pub hover_rgb: (egui::Color32, egui::Color32),
}

pub const QUICK_BAR_BTN: QuickBtnPreset = QuickBtnPreset {
    height: 22.0,
    corner: 2.0,
    active_stroke: true,
    active_rgb: (
        egui::Color32::from_rgb(208, 229, 252),
        egui::Color32::from_rgb(45, 76, 114),
    ),
    hover_rgb: (
        egui::Color32::from_rgb(228, 238, 251),
        egui::Color32::from_rgb(56, 63, 76),
    ),
};

pub const RIBBON_COMPACT_BTN: QuickBtnPreset = QuickBtnPreset {
    height: 21.0,
    corner: 3.0,
    active_stroke: false,
    active_rgb: (
        egui::Color32::from_rgb(212, 231, 252),
        egui::Color32::from_rgb(44, 72, 112),
    ),
    hover_rgb: (
        egui::Color32::from_rgb(227, 238, 251),
        egui::Color32::from_rgb(56, 63, 76),
    ),
};

/// Draws an icon-only toolbar button with configurable height, corner radius, and hover/active tinting.
pub fn styled_icon_btn(
    ui: &mut egui::Ui,
    icon: IconKind,
    tooltip: &str,
    active: bool,
    dark: bool,
    preset: QuickBtnPreset,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, preset.height), egui::Sense::click());
    let bg = button_fill_color(
        active,
        resp.hovered(),
        dark,
        preset.active_rgb,
        preset.hover_rgb,
    );
    if preset.active_stroke {
        let stroke = if active {
            egui::Stroke::new(1.0_f32, HANCOM_BLUE)
        } else {
            egui::Stroke::NONE
        };
        ui.painter()
            .rect(rect, preset.corner, bg, stroke, egui::StrokeKind::Inside);
    } else if bg != egui::Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, preset.corner, bg);
    }
    paint_icon(ui.painter(), rect.shrink(3.0), icon, dark);
    resp.on_hover_text(tooltip)
}

/// Shared selectable menu row for ribbon tab dropdown menus and file backstage menus.
pub fn menu_row(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
    pad_x: f32,
) -> bool {
    let avail = ui.available_width();
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(avail, 23.0), sense);
    if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(rect, 2.0, egui::Color32::from_rgb(225, 238, 252));
    }
    let text_col = if enabled {
        ui.visuals().text_color()
    } else {
        egui::Color32::from_rgb(160, 168, 178)
    };
    ui.painter().text(
        egui::pos2(rect.min.x + pad_x, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        text_col,
    );
    if !shortcut.is_empty() {
        ui.painter().text(
            egui::pos2(rect.max.x - pad_x, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            shortcut,
            egui::FontId::proportional(11.0),
            egui::Color32::from_rgb(110, 120, 136),
        );
    }
    enabled && resp.clicked()
}
