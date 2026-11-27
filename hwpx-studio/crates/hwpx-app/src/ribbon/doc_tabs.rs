use eframe::egui;

use crate::config::metrics::TAB_BTN_HEIGHT as TAB_BTN_H;
use crate::state::{RibbonTab, YachaeApp};

pub(super) fn draw_caret_btn(
    ui: &mut egui::Ui,
    up: bool,
    fill: egui::Color32,
    fg: egui::Color32,
    corner: egui::CornerRadius,
    tip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(13.0, TAB_BTN_H), egui::Sense::click());
    let bg = if resp.hovered() && fill == egui::Color32::TRANSPARENT {
        ui.visuals().widgets.hovered.bg_fill
    } else {
        fill
    };
    ui.painter().rect_filled(rect, corner, bg);
    let c = rect.center();
    let pts = if up {
        vec![
            egui::pos2(c.x - 3.0, c.y + 1.6),
            egui::pos2(c.x + 3.0, c.y + 1.6),
            egui::pos2(c.x, c.y - 2.0),
        ]
    } else {
        vec![
            egui::pos2(c.x - 3.0, c.y - 1.6),
            egui::pos2(c.x + 3.0, c.y - 1.6),
            egui::pos2(c.x, c.y + 2.0),
        ]
    };
    ui.painter()
        .add(egui::Shape::convex_polygon(pts, fg, egui::Stroke::NONE));
    resp.on_hover_text(tip)
}

pub(super) fn draw_ribbon_tab_btn(
    app: &mut YachaeApp,
    ui: &mut egui::Ui,
    tab: RibbonTab,
    fill: egui::Color32,
    fg: egui::Color32,
    caret_col: egui::Color32,
    dd_open: bool,
    force_strong: bool,
) {
    let tab_anchor_x = ui.cursor().min.x;
    let mut lbl = egui::RichText::new(format!(" {} ", tab.label()))
        .color(fg)
        .size(12.5);
    if force_strong {
        lbl = lbl.strong();
    }
    let main_btn = egui::Button::new(lbl)
        .min_size(egui::vec2(0.0, TAB_BTN_H))
        .fill(fill)
        .stroke(egui::Stroke::NONE)
        .corner_radius(egui::CornerRadius {
            nw: 2,
            sw: 2,
            ne: 0,
            se: 0,
        });
    let main_resp = ui.add(main_btn);
    if main_resp.clicked() {
        app.ribbon_tab = tab;
        app.ribbon_collapsed = false;
        app.show_file_backstage = false;
        app.open_tab_dropdown = None;
    }
    if main_resp.secondary_clicked() {
        app.show_file_backstage = false;
        app.open_tab_dropdown = if dd_open { None } else { Some((tab, tab_anchor_x)) };
    }

    ui.add_space(-2.0);
    let arrow_resp = draw_caret_btn(
        ui,
        false,
        fill,
        caret_col,
        egui::CornerRadius {
            nw: 0,
            sw: 0,
            ne: 2,
            se: 2,
        },
        &format!("{} 메뉴 펼치기", tab.label()),
    );
    if arrow_resp.clicked() {
        app.show_file_backstage = false;
        app.open_tab_dropdown = if dd_open { None } else { Some((tab, tab_anchor_x)) };
    }
}

/// Authentic Hangul 2018 Bottom Multi-Document Tab Strip (`sample | +`) directly above the status bar.
pub fn draw_bottom_doc_tabs(app: &mut YachaeApp, ctx: &egui::Context) {
    let pal = app.skin.palette();
    egui::TopBottomPanel::bottom("hangul_doc_tabs")
        .frame(
            egui::Frame::new()
                .fill(pal.doc_tab_strip_bg)
                .inner_margin(egui::Margin {
                    left: 8,
                    right: 8,
                    top: 0,
                    bottom: 3,
                })
                .stroke(egui::Stroke::new(1.0_f32, pal.hairline)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                // Authentic HWP 2018 left document-tab navigation glyphs (|< < > >|)
                ui.label(
                    egui::RichText::new("|<  <  >  >|")
                        .size(10.0)
                        .color(pal.text_muted),
                );
                ui.add_space(4.0);

                let mut switch_to: Option<usize> = None;
                let mut close_idx: Option<usize> = None;

                for idx in 0..app.tabs.len() {
                    let active = idx == app.active_tab;
                    let mut title = app.tabs[idx].display_name(idx);
                    if app.tabs[idx].dirty {
                        title.push_str(" *");
                    }
                    let fill = if active {
                        if pal.is_dark {
                            egui::Color32::from_rgb(52, 58, 70)
                        } else {
                            egui::Color32::WHITE
                        }
                    } else if pal.is_dark {
                        egui::Color32::from_rgb(36, 40, 48)
                    } else {
                        egui::Color32::from_rgb(222, 227, 236)
                    };
                    egui::Frame::new()
                        .fill(fill)
                        .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                        .inner_margin(egui::Margin::symmetric(10, 2))
                        .corner_radius(egui::CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: 4,
                            se: 4,
                        })
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let lbl = egui::RichText::new(title)
                                    .size(11.5)
                                    .strong()
                                    .color(if active { pal.text_primary } else { pal.text_muted });
                                if ui.add(egui::Button::new(lbl).frame(false)).clicked() {
                                    switch_to = Some(idx);
                                }
                                if ui.add(egui::Button::new("×").frame(false)).clicked() {
                                    close_idx = Some(idx);
                                }
                            });
                        });
                }

                if ui
                    .small_button(" + ")
                    .on_hover_text("새 문서 탭 (Ctrl+T)")
                    .clicked()
                {
                    let doc = app.new_default_document();
                    app.open_new_tab(doc, "새 문서 탭 열림");
                }

                if let Some(i) = switch_to {
                    app.active_tab = i;
                }
                if let Some(i) = close_idx {
                    app.close_tab(i);
                }
            });
        });
}
