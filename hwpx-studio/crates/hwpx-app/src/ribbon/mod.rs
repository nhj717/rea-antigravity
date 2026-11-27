mod doc_tabs;
mod tab_dropdown;
mod tab_dropdown_extra;
mod tabs_context;
mod tabs_format;
mod tabs_insert;
mod tabs_main;
mod tabs_page_review;
mod tabs_table_design;

use eframe::egui;
use hwpx_core::{find_in_document, Alignment, Block, TextBoxBlock};

use crate::config::metrics::TAB_BTN_HEIGHT as TAB_BTN_H;
use crate::fonts::SkinTheme;
use crate::icons::IconKind;
use crate::quick_bar::draw_quick_format_bar;
use crate::state::{RibbonTab, YachaeApp};
use crate::ui_helpers::{styled_icon_btn, RIBBON_COMPACT_BTN};

pub use doc_tabs::draw_bottom_doc_tabs;
use doc_tabs::{draw_caret_btn, draw_ribbon_tab_btn};
use tab_dropdown::draw_tab_dropdown_menu;
use tabs_context::draw_tab_table;
use tabs_format::draw_tab_format;
use tabs_insert::draw_tab_insert;
use tabs_main::{draw_tab_edit, draw_tab_tools, draw_tab_view};
use tabs_page_review::{draw_tab_page, draw_tab_review, draw_tab_security};
use tabs_table_design::{draw_tab_image, draw_tab_shape, draw_tab_table_design};

pub(super) fn compact_icon_btn(
    ui: &mut egui::Ui,
    icon: IconKind,
    tooltip: &str,
    active: bool,
    dark: bool,
) -> egui::Response {
    styled_icon_btn(ui, icon, tooltip, active, dark, RIBBON_COMPACT_BTN)
}

pub(super) fn default_textbox(
    title: &str,
    text: &str,
    border_color: &str,
    fill_color: &str,
) -> TextBoxBlock {
    TextBoxBlock {
        title: title.to_string(),
        text: text.to_string(),
        border_color: border_color.to_string(),
        fill_color: fill_color.to_string(),
        alignment: Alignment::Left,
        ..Default::default()
    }
}

pub fn draw_ribbon_and_tabs(app: &mut YachaeApp, ctx: &egui::Context) {
    let pal = app.skin.palette();
    let sel_blk = app.current().doc.blocks.get(app.current().selected_block);
    let is_table_selected = matches!(sel_blk, Some(Block::Table(_)));
    let is_shape_selected = matches!(sel_blk, Some(Block::Shape(_) | Block::TextBox(_)));
    let is_image_selected = matches!(sel_blk, Some(Block::Image(_)));

    if !is_table_selected && matches!(app.ribbon_tab, RibbonTab::TableDesign | RibbonTab::TableLayout) {
        app.ribbon_tab = RibbonTab::Edit;
    }
    if !is_shape_selected && app.ribbon_tab == RibbonTab::Shape {
        app.ribbon_tab = RibbonTab::Edit;
    }
    if !is_image_selected && app.ribbon_tab == RibbonTab::Image {
        app.ribbon_tab = RibbonTab::Edit;
    }

    // 1. Classic Hangul 2018 Top Ribbon Tab Bar (flat [파일] + 8 tabs + contextual tabs + QAT)
    egui::TopBottomPanel::top("hangul_tab_strip")
        .frame(
            egui::Frame::new()
                .fill(pal.tab_bar_bg)
                .inner_margin(egui::Margin { left: 4, right: 8, top: 3, bottom: 3 })
                .stroke(egui::Stroke::new(1.0_f32, pal.hairline)),
        )
        .show(ctx, |ui| {
            let resp = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;

                // Flat Hangul 2018 [파일] tab label (exact 24px height + subtle vertical divider)
                let file_btn = egui::Button::new(
                    egui::RichText::new("  파일  ")
                        .color(if app.show_file_backstage { egui::Color32::WHITE } else { pal.text_primary })
                        .strong()
                        .size(12.5),
                )
                .min_size(egui::vec2(0.0, TAB_BTN_H))
                .fill(if app.show_file_backstage { pal.accent } else { egui::Color32::TRANSPARENT })
                .stroke(egui::Stroke::NONE)
                .corner_radius(egui::CornerRadius::same(2));
                if ui.add(file_btn).clicked() {
                    app.show_file_backstage = !app.show_file_backstage;
                    app.open_tab_dropdown = None;
                }

                let (div_r, _) = ui.allocate_exact_size(egui::vec2(8.0, TAB_BTN_H), egui::Sense::hover());
                ui.painter().line_segment(
                    [egui::pos2(div_r.center().x, div_r.min.y + 4.0), egui::pos2(div_r.center().x, div_r.max.y - 4.0)],
                    egui::Stroke::new(1.0_f32, pal.hairline),
                );

                for tab in [
                    RibbonTab::Edit,
                    RibbonTab::View,
                    RibbonTab::Insert,
                    RibbonTab::Format,
                    RibbonTab::Page,
                    RibbonTab::Security,
                    RibbonTab::Review,
                    RibbonTab::Tools,
                ] {
                    let dd_open = matches!(app.open_tab_dropdown, Some((t, _)) if t == tab);
                    let active = (app.ribbon_tab == tab && !app.show_file_backstage) || dd_open;
                    let fill = if active { pal.accent } else { egui::Color32::TRANSPARENT };
                    let fg = if active { egui::Color32::WHITE } else { pal.text_primary };
                    let caret_col = if active {
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 235)
                    } else {
                        pal.text_muted
                    };
                    draw_ribbon_tab_btn(app, ui, tab, fill, fg, caret_col, dd_open, active);
                }

                let mut ctx_tabs: Vec<RibbonTab> = Vec::new();
                if is_table_selected {
                    ctx_tabs.push(RibbonTab::TableDesign);
                    ctx_tabs.push(RibbonTab::TableLayout);
                }
                if is_shape_selected {
                    ctx_tabs.push(RibbonTab::Shape);
                }
                if is_image_selected {
                    ctx_tabs.push(RibbonTab::Image);
                }

                let hwp_purple = egui::Color32::from_rgb(142, 81, 179);
                for ctab in ctx_tabs {
                    let dd_open = matches!(app.open_tab_dropdown, Some((t, _)) if t == ctab);
                    let active = (app.ribbon_tab == ctab && !app.show_file_backstage) || dd_open;
                    let fill = if active {
                        hwp_purple
                    } else if pal.is_dark {
                        egui::Color32::from_rgb(56, 38, 72)
                    } else {
                        egui::Color32::from_rgb(240, 232, 248)
                    };
                    let fg = if active { egui::Color32::WHITE } else { hwp_purple };
                    draw_ribbon_tab_btn(app, ui, ctab, fill, fg, fg, dd_open, true);
                }

                // Right side: HWP 2018 clean underlined "찾을 내용" + fold caret + doc-close ×
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new("×").size(13.0).color(pal.text_muted))
                                .frame(false)
                                .min_size(egui::vec2(20.0, TAB_BTN_H)),
                        )
                        .on_hover_text("현재 문서 탭 닫기 (Ctrl+F4)")
                        .clicked()
                    {
                        let idx = app.active_tab;
                        app.close_tab(idx);
                    }
                    if draw_caret_btn(
                        ui,
                        !app.ribbon_collapsed,
                        egui::Color32::TRANSPARENT,
                        pal.text_muted,
                        egui::CornerRadius::same(2),
                        "도구 상자 접기/펴기 (Ctrl+F1)",
                    )
                    .clicked()
                    {
                        app.ribbon_collapsed = !app.ribbon_collapsed;
                    }

                    let rem_for_find = ui.available_width();
                    if rem_for_find >= 96.0 {
                        let qf_w = (rem_for_find - 18.0).clamp(80.0, 170.0);
                        let qf = ui.add(
                            egui::TextEdit::singleline(&mut app.quick_find_input)
                                .frame(false)
                                .desired_width(qf_w)
                                .hint_text("찾을 내용"),
                        );
                        let r = qf.rect;
                        ui.painter().line_segment(
                            [egui::pos2(r.min.x, r.max.y), egui::pos2(r.max.x, r.max.y)],
                            egui::Stroke::new(1.0_f32, pal.hairline),
                        );
                        app.quick_find_focused = qf.has_focus();
                        if qf.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            && !app.quick_find_input.trim().is_empty()
                        {
                            app.find_query = app.quick_find_input.trim().to_string();
                            app.search_hits = find_in_document(
                                &app.current().doc,
                                &app.find_query,
                                app.find_case_sensitive,
                            );
                            app.show_find_replace = true;
                        }
                    } else {
                        app.quick_find_focused = false;
                    }

                    if app.is_read_only() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new("[보호됨]")
                                .strong()
                                .color(egui::Color32::from_rgb(200, 45, 45))
                                .size(11.5),
                        );
                    }
                });
            });

            resp.response.context_menu(|ui| {
                ui.label(egui::RichText::new("스킨 설정").strong());
                for sk in [SkinTheme::Default, SkinTheme::Pastel, SkinTheme::Dark] {
                    if ui.selectable_label(app.skin == sk, sk.label()).clicked() {
                        app.skin = sk;
                        ui.close_menu();
                    }
                }
                ui.separator();
                if ui.button("리본 접기/펴기 (Ctrl+F1)").clicked() {
                    app.ribbon_collapsed = !app.ribbon_collapsed;
                    ui.close_menu();
                }
            });
        });

    // 2. Full Hangul 2018 Flat Top-Aligned Ribbon Strip (uniform 54px vertical baseline across all tabs)
    if !app.ribbon_collapsed {
        egui::TopBottomPanel::top("hangul_ribbon_commands")
            .frame(
                egui::Frame::new()
                    .fill(pal.ribbon_bg)
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .stroke(egui::Stroke::new(1.0_f32, pal.hairline)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("ribbon_hscroll")
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                            match app.ribbon_tab {
                                RibbonTab::Edit => draw_tab_edit(app, ui),
                                RibbonTab::View => draw_tab_view(app, ui),
                                RibbonTab::Insert => draw_tab_insert(app, ui),
                                RibbonTab::Format => draw_tab_format(app, ui),
                                RibbonTab::Page => draw_tab_page(app, ui),
                                RibbonTab::Security => draw_tab_security(app, ui),
                                RibbonTab::Review => draw_tab_review(app, ui),
                                RibbonTab::Tools => draw_tab_tools(app, ui),
                                RibbonTab::TableDesign => draw_tab_table_design(app, ui),
                                RibbonTab::TableLayout => draw_tab_table(app, ui),
                                RibbonTab::Shape => draw_tab_shape(app, ui),
                                RibbonTab::Image => draw_tab_image(app, ui),
                            }
                        });
                    });
            });
    }

    // 3. Full Persistent Hangul 2018 서식 도구 상자 (Formatting Toolbar with left-side File/Undo icons)
    egui::TopBottomPanel::top("hangul_quick_format_bar")
        .frame(
            egui::Frame::new()
                .fill(pal.quick_bar_bg)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .stroke(egui::Stroke::new(1.0_f32, pal.hairline)),
        )
        .show(ctx, |ui| {
            draw_quick_format_bar(app, ui);
        });

    // 4. Classic Hangul 2018 Tab Dropdown Menu (triggered by clicking ▼ or right-clicking a top tab)
    draw_tab_dropdown_menu(app, ctx);
}
