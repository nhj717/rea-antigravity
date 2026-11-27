use eframe::egui;

use crate::fonts::SkinPalette;
use crate::ui_helpers::button_fill_color;

use super::{paint_icon, IconKind};

const RIBBON_ACTIVE_BG: (egui::Color32, egui::Color32) = (
    egui::Color32::from_rgb(212, 231, 252),
    egui::Color32::from_rgb(44, 72, 112),
);
const RIBBON_HOVER_BG: (egui::Color32, egui::Color32) = (
    egui::Color32::from_rgb(227, 238, 251),
    egui::Color32::from_rgb(55, 62, 74),
);

fn ribbon_button_bg(active: bool, hovered: bool, enabled: bool, dark: bool) -> egui::Color32 {
    if !enabled {
        egui::Color32::TRANSPARENT
    } else {
        button_fill_color(active, hovered, dark, RIBBON_ACTIVE_BG, RIBBON_HOVER_BG)
    }
}

/// Authentic Hangul 2018 Large Stacked Ribbon Button (24px vector icon on top + crisp label below).
/// Exact 54px height matches two stacked 25px small buttons + 4px gap.
pub fn ribbon_large_button(
    ui: &mut egui::Ui,
    icon: IconKind,
    label: &str,
    active: bool,
    enabled: bool,
    pal: &SkinPalette,
) -> egui::Response {
    let width = (label.chars().count() as f32 * 9.5 + 14.0).clamp(42.0, 82.0);
    let desired = egui::vec2(width, 54.0);
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let bg = ribbon_button_bg(active, resp.hovered(), enabled, pal.is_dark);
    let stroke = if active || (resp.hovered() && enabled) {
        egui::Stroke::new(1.0_f32, pal.accent)
    } else {
        egui::Stroke::NONE
    };

    let painter = ui.painter();
    painter.rect(rect, 3.0, bg, stroke, egui::StrokeKind::Middle);

    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.center().x, rect.min.y + 18.0),
        egui::vec2(22.0, 22.0),
    );
    paint_icon(painter, icon_rect, icon, pal.is_dark);

    let text_col = if enabled { pal.text_primary } else { pal.text_muted };
    painter.text(
        egui::pos2(rect.center().x, rect.max.y - 11.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(11.0),
        text_col,
    );

    resp
}

/// Compact Hangul 2018 Ribbon Button (14px vector icon + label on one line, 25px tall so 2 rows = 54px).
pub fn ribbon_small_button(
    ui: &mut egui::Ui,
    icon: IconKind,
    label: &str,
    active: bool,
    enabled: bool,
    pal: &SkinPalette,
) -> egui::Response {
    let width = (label.chars().count() as f32 * 10.5 + 28.0).clamp(62.0, 148.0);
    let desired = egui::vec2(width, 25.0);
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let bg = ribbon_button_bg(active, resp.hovered(), enabled, pal.is_dark);
    let stroke = if active {
        egui::Stroke::new(1.0_f32, pal.accent)
    } else {
        egui::Stroke::NONE
    };

    let painter = ui.painter();
    painter.rect(rect, 3.0, bg, stroke, egui::StrokeKind::Middle);

    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.min.x + 12.0, rect.center().y),
        egui::vec2(14.0, 14.0),
    );
    paint_icon(painter, icon_rect, icon, pal.is_dark);

    let text_col = if enabled { pal.text_primary } else { pal.text_muted };
    painter.text(
        egui::pos2(rect.min.x + 23.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(11.5),
        text_col,
    );

    resp
}

/// Wraps a Hangul 2018 flat ribbon cluster with uniform top alignment (54px strip)
/// and a consistent full-height right vertical hairline divider.
pub fn ribbon_group(
    ui: &mut egui::Ui,
    _caption: &str,
    pal: &SkinPalette,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    const RIBBON_ITEM_H: f32 = 54.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
        ui.set_min_height(RIBBON_ITEM_H);
        add_contents(ui);
    });
    let (sep_rect, _) = ui.allocate_exact_size(egui::vec2(10.0, RIBBON_ITEM_H), egui::Sense::hover());
    ui.painter().line_segment(
        [
            egui::pos2(sep_rect.center().x, sep_rect.min.y + 4.0),
            egui::pos2(sep_rect.center().x, sep_rect.max.y - 4.0),
        ],
        egui::Stroke::new(1.0_f32, pal.hairline),
    );
}
