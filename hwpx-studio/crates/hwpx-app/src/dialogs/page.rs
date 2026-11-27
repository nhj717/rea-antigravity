use eframe::egui;
use hwpx_core::{ColumnKind, GutterSide, PageNumberFormat, PageNumberPos, PageSettings};

use crate::config::presets::PAPER_TINT_SWATCHES;
use crate::fonts::{parse_hex_color, HANCOM_BLUE};
use crate::state::YachaeApp;

/// Authentic Hangul 2018 `F7` 편집 용지 dialog (Transactional 설정/취소, A3/B4/Legal, 제본, 줄격자)
pub(super) fn draw_page_setup_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_page_setup_dialog {
        app.page_draft = None;
        return;
    }
    if app.page_draft.is_none() {
        app.page_draft = Some(app.current().doc.page.clone());
    }
    let mut open = app.show_page_setup_dialog;
    let ro = app.is_read_only();
    let mut commit_pg: Option<PageSettings> = None;
    let mut cancel_now = false;

    egui::Window::new("편집 용지 (F7)")
        .open(&mut open)
        .collapsible(false)
        .default_width(500.0)
        .show(ctx, |ui| {
            let Some(ref mut p) = app.page_draft else { return; };
            ui.horizontal(|ui| {
                ui.selectable_value(&mut app.page_dlg_tab, 0, "기본");
                ui.selectable_value(&mut app.page_dlg_tab, 1, "배경 / 격자");
            });
            ui.separator();

            if app.page_dlg_tab == 1 {
                ui.label(egui::RichText::new("쪽 테두리 / 배경색 / 격자").strong().color(HANCOM_BLUE));
                ui.add_enabled(!ro, egui::Checkbox::new(&mut p.page_border, "쪽 테두리 표시"));
                ui.horizontal(|ui| {
                    ui.label("용지 배경색:");
                    for &(hex, name) in PAPER_TINT_SWATCHES {
                        if ui.add_enabled(!ro, egui::SelectableLabel::new(p.paper_tint.eq_ignore_ascii_case(hex), name)).clicked() {
                            p.paper_tint = hex.to_string();
                        }
                    }
                });
                ui.add_space(6.0);
                egui::Grid::new("grid_setup").num_columns(2).show(ui, |ui| {
                    ui.label("줄 격자 (줄 수, 0=끔):");
                    ui.add_enabled(!ro, egui::DragValue::new(&mut p.line_grid).range(0..=50));
                    ui.end_row();
                    ui.label("글자 격자 (칸 수, 0=끔):");
                    ui.add_enabled(!ro, egui::DragValue::new(&mut p.char_grid).range(0..=50));
                    ui.end_row();
                });
            } else {
                ui.label(egui::RichText::new("용지 종류").strong().color(HANCOM_BLUE));
                ui.horizontal_wrapped(|ui| {
                    for (lbl, preset) in [
                        ("A4", PageSettings::a4()),
                        ("A3", PageSettings::a3()),
                        ("B4", PageSettings::b4()),
                        ("B5", PageSettings::b5()),
                        ("A5", PageSettings::a5()),
                        ("Letter", PageSettings::letter()),
                        ("Legal", PageSettings::legal()),
                    ] {
                        if ui.add_enabled(!ro, egui::Button::new(lbl)).clicked() {
                            p.width_mm = preset.width_mm;
                            p.height_mm = preset.height_mm;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("폭:");
                    ui.add_enabled(!ro, egui::DragValue::new(&mut p.width_mm).range(100.0..=450.0).suffix(" mm"));
                    ui.label("길이:");
                    ui.add_enabled(!ro, egui::DragValue::new(&mut p.height_mm).range(120.0..=620.0).suffix(" mm"));
                    ui.label("제본:");
                    ui.add_enabled(!ro, egui::DragValue::new(&mut p.gutter_mm).range(0.0..=40.0).suffix(" mm"));
                    egui::ComboBox::from_id_salt("gutter_side_cb").selected_text(p.gutter_side.label()).width(68.0).show_ui(ui, |ui| {
                        for gs in [GutterSide::Left, GutterSide::BothSides, GutterSide::Top] {
                            ui.selectable_value(&mut p.gutter_side, gs, gs.label());
                        }
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("용지 방향").strong().color(HANCOM_BLUE));
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(!p.landscape, "세로 (좁게)")).clicked() {
                        p.landscape = false;
                    }
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(p.landscape, "가로 (넓게)")).clicked() {
                        p.landscape = true;
                    }
                });
                ui.separator();
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(120.0);
                        ui.label("위쪽");
                        ui.add_enabled(!ro, egui::DragValue::new(&mut p.margin_top_mm).range(5.0..=60.0).suffix(" mm"));
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(108.0);
                        ui.label("머리말");
                        ui.add_enabled(!ro, egui::DragValue::new(&mut p.header_mm).range(0.0..=40.0).suffix(" mm"));
                    });
                });
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.add_space(38.0);
                        ui.label("왼쪽");
                        ui.add_enabled(!ro, egui::DragValue::new(&mut p.margin_left_mm).range(5.0..=70.0).suffix(" mm"));
                    });
                    ui.add_space(12.0);
                    let (box_rect, _) = ui.allocate_exact_size(egui::vec2(148.0, 140.0), egui::Sense::hover());
                    let painter = ui.painter();
                    painter.rect_filled(box_rect, 2.0, egui::Color32::from_rgb(240, 242, 246));
                    painter.rect_stroke(box_rect, 2.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(205, 212, 222)), egui::StrokeKind::Middle);
                    let w_mm = if p.landscape { p.height_mm } else { p.width_mm };
                    let h_mm = if p.landscape { p.width_mm } else { p.height_mm };
                    let scale = (114.0 / w_mm).min(124.0 / h_mm);
                    let paper = egui::Rect::from_center_size(box_rect.center(), egui::vec2(w_mm * scale, h_mm * scale));
                    painter.rect_filled(paper, 1.0, parse_hex_color(&p.paper_tint));
                    painter.rect_stroke(paper, 1.0, egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(55, 65, 81)), egui::StrokeKind::Middle);
                    let inner = egui::Rect::from_min_max(
                        egui::pos2(paper.min.x + p.margin_left_mm * scale, paper.min.y + p.margin_top_mm * scale),
                        egui::pos2(paper.max.x - p.margin_right_mm * scale, paper.max.y - p.margin_bottom_mm * scale),
                    );
                    painter.rect_stroke(inner, 0.0, egui::Stroke::new(1.0_f32, HANCOM_BLUE), egui::StrokeKind::Middle);
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.add_space(38.0);
                        ui.label("오른쪽");
                        ui.add_enabled(!ro, egui::DragValue::new(&mut p.margin_right_mm).range(5.0..=70.0).suffix(" mm"));
                    });
                });
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(108.0);
                        ui.label("꼬리말");
                        ui.add_enabled(!ro, egui::DragValue::new(&mut p.footer_mm).range(0.0..=40.0).suffix(" mm"));
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(108.0);
                        ui.label("아래쪽");
                        ui.add_enabled(!ro, egui::DragValue::new(&mut p.margin_bottom_mm).range(5.0..=60.0).suffix(" mm"));
                    });
                });
            }

            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro, egui::Button::new("설정(D)").min_size(egui::vec2(72.0, 24.0))).clicked() {
                    commit_pg = Some(p.clone());
                }
                if ui.button("취소").clicked() {
                    cancel_now = true;
                }
            });
        });

    if let Some(new_pg) = commit_pg {
        let tab = app.current_mut();
        tab.push_undo("편집 용지 변경");
        tab.doc.page = new_pg;
        app.show_page_setup_dialog = false;
        app.page_draft = None;
    } else if cancel_now || !open {
        app.show_page_setup_dialog = false;
        app.page_draft = None;
    }
}


pub(super) fn draw_columns_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_columns_dialog {
        return;
    }
    let mut open = app.show_columns_dialog;
    let mut close_now = false;
    let ro = app.is_read_only();
    egui::Window::new("단 설정 (다단)")
        .open(&mut open)
        .collapsible(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            let mut cols = app.current().doc.page.columns;
            let mut gap = app.current().doc.page.col_gap_mm;
            let mut div = app.current().doc.page.col_divider_line;
            let mut kind = app.current().doc.page.col_kind;
            let mut changed = false;

            ui.horizontal(|ui| {
                for c in [1u8, 2, 3] {
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(cols == c, format!("{c}단"))).clicked() {
                        cols = c;
                        changed = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("다단 종류:");
                for k in [ColumnKind::Newspaper, ColumnKind::Balanced] {
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(kind == k, k.label())).clicked() {
                        kind = k;
                        changed = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("단 간격:");
                changed |= ui.add_enabled(!ro, egui::DragValue::new(&mut gap).range(2.0..=30.0).speed(0.5).suffix(" mm")).changed();
                changed |= ui.add_enabled(!ro, egui::Checkbox::new(&mut div, "단 구분선 넣기")).changed();
            });

            // Live miniature preview diagram
            let (rect, _) = ui.allocate_exact_size(egui::vec2(180.0, 96.0), egui::Sense::hover());
            ui.painter().rect(rect, 2.0, egui::Color32::WHITE, egui::Stroke::new(1.0_f32, egui::Color32::GRAY), egui::StrokeKind::Inside);
            let n = cols.clamp(1, 3) as usize;
            let col_w = (rect.width() - 20.0 - gap * (n - 1) as f32) / n as f32;
            for ci in 0..n {
                let x0 = rect.min.x + 10.0 + ci as f32 * (col_w + gap);
                let cr = egui::Rect::from_min_max(egui::pos2(x0, rect.min.y + 10.0), egui::pos2(x0 + col_w.max(12.0), rect.max.y - 10.0));
                ui.painter().rect_filled(cr, 1.0, egui::Color32::from_rgb(232, 241, 252));
                if div && ci > 0 {
                    let dx = x0 - gap * 0.5;
                    ui.painter().line_segment([egui::pos2(dx, rect.min.y + 8.0), egui::pos2(dx, rect.max.y - 8.0)], egui::Stroke::new(1.0_f32, HANCOM_BLUE));
                }
            }

            if changed && !ro {
                let tab = app.current_mut();
                tab.doc.page.columns = cols;
                tab.doc.page.col_gap_mm = gap;
                tab.doc.page.col_divider_line = div;
                tab.doc.page.col_kind = kind;
                tab.dirty = true;
            }
            ui.separator();
            if ui.button("닫기").clicked() {
                close_now = true;
            }
        });
    app.show_columns_dialog = open && !close_now;
}

pub(super) fn draw_page_number_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_page_number_dialog {
        return;
    }
    let mut open = app.show_page_number_dialog;
    let mut close_now = false;
    let ro = app.is_read_only();
    egui::Window::new("쪽 번호 매기기")
        .open(&mut open)
        .collapsible(false)
        .default_width(380.0)
        .show(ctx, |ui| {
            let mut pos = app.current().doc.page.page_number_pos;
            let mut fmt = app.current().doc.page.page_num_format;
            let mut start = app.current().doc.page.page_num_start;
            let mut dash = app.current().doc.page.page_num_dash;
            let mut changed = false;

            ui.label(egui::RichText::new("번호 위치 (9방향)").strong().color(HANCOM_BLUE));
            for row in [
                [Some(PageNumberPos::TopLeft), Some(PageNumberPos::TopCenter), Some(PageNumberPos::TopRight)],
                [Some(PageNumberPos::InsideTop), Some(PageNumberPos::None), Some(PageNumberPos::OutsideTop)],
                [Some(PageNumberPos::BottomLeft), Some(PageNumberPos::BottomCenter), Some(PageNumberPos::BottomRight)],
                [Some(PageNumberPos::InsideBottom), None, Some(PageNumberPos::OutsideBottom)],
            ] {
                ui.horizontal(|ui| {
                    for cell in row {
                        if let Some(p) = cell {
                            if ui.add_enabled(!ro, egui::Button::new(p.label()).selected(pos == p).min_size(egui::vec2(108.0, 24.0))).clicked() {
                                pos = p;
                                changed = true;
                            }
                        } else {
                            ui.add_space(112.0);
                        }
                    }
                });
            }
            ui.separator();
            egui::Grid::new("pnum_opts").num_columns(2).show(ui, |ui| {
                ui.label("번호 모양:");
                egui::ComboBox::from_id_salt("pnum_fmt_cb")
                    .selected_text(fmt.label())
                    .show_ui(ui, |ui| {
                        for opt in [
                            PageNumberFormat::Digit,
                            PageNumberFormat::RomanUpper,
                            PageNumberFormat::RomanLower,
                            PageNumberFormat::AlphaUpper,
                            PageNumberFormat::HangulGanada,
                            PageNumberFormat::Circled,
                        ] {
                            if ui.selectable_label(fmt == opt, opt.label()).clicked() {
                                fmt = opt;
                                changed = true;
                            }
                        }
                    });
                ui.end_row();
                ui.label("시작 번호:");
                changed |= ui.add_enabled(!ro, egui::DragValue::new(&mut start).range(1..=999)).changed();
                ui.end_row();
                ui.label("줄표 넣기 (- 1 -):");
                changed |= ui.add_enabled(!ro, egui::Checkbox::new(&mut dash, "양옆에 줄표 표시")).changed();
                ui.end_row();
            });
            ui.label(egui::RichText::new(format!("미리 보기: {}", fmt.format_num(start.max(1) as usize, dash))).color(HANCOM_BLUE));
            if changed && !ro {
                let tab = app.current_mut();
                tab.push_undo("쪽 번호 설정");
                tab.doc.page.page_number_pos = pos;
                tab.doc.page.page_num_format = fmt;
                tab.doc.page.page_num_start = start.max(1);
                tab.doc.page.page_num_dash = dash;
            }
            ui.separator();
            if ui.button("닫기").clicked() {
                close_now = true;
            }
        });
    app.show_page_number_dialog = open && !close_now;
}

