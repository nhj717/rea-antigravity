use eframe::egui;
use hwpx_core::{Alignment, Block, ShapeBlock, Table};

use crate::config::presets::{EQUATION_SYMBOLS, SHAPE_COLOR_THEMES, SHAPE_KINDS};
use crate::fonts::HANCOM_BLUE;
use crate::state::YachaeApp;


pub(super) fn draw_header_footer_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_header_footer {
        return;
    }
    let mut open = app.show_header_footer;
    let ro = app.is_read_only();
    egui::Window::new("머리말 / 꼬리말 설정")
        .open(&mut open)
        .collapsible(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            let p = &mut app.current_mut().doc.page;
            let mut changed = false;
            ui.label("머리말 텍스트:");
            changed |= ui
                .add(egui::TextEdit::singleline(&mut p.header_text).interactive(!ro).desired_width(f32::INFINITY))
                .changed();
            ui.label("꼬리말 텍스트:");
            changed |= ui
                .add(egui::TextEdit::singleline(&mut p.footer_text).interactive(!ro).desired_width(f32::INFINITY))
                .changed();
            if changed {
                app.current_mut().dirty = true;
            }
        });
    app.show_header_footer = open;
}

/// Interactive Hangul 2018 Hover-Grid Table Picker (8×8 live hover matrix + custom rows/cols)!
pub(super) fn draw_table_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_table_dialog {
        return;
    }
    let mut open = app.show_table_dialog;
    let mut close_now = false;
    egui::Window::new("표 만들기")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            let (hr, hc) = app.hover_table_rc;
            ui.label(
                egui::RichText::new(format!("마우스로 선택: {hr}줄 × {hc}칸 표 만들기"))
                    .strong()
                    .color(HANCOM_BLUE),
            );
            ui.add_space(4.0);

            let mut clicked_rc: Option<(usize, usize)> = None;
            let cell_sz = 20.0;
            let gap = 3.0;
            let grid_size = 8usize;
            let total = grid_size as f32 * (cell_sz + gap);
            let (grid_rect, _) = ui.allocate_exact_size(egui::vec2(total, total), egui::Sense::hover());

            for r in 0..grid_size {
                for c in 0..grid_size {
                    let min = egui::pos2(
                        grid_rect.min.x + c as f32 * (cell_sz + gap),
                        grid_rect.min.y + r as f32 * (cell_sz + gap),
                    );
                    let cell_rect = egui::Rect::from_min_size(min, egui::vec2(cell_sz, cell_sz));
                    let resp = ui.interact(cell_rect, ui.id().with(("tbl_pick", r, c)), egui::Sense::click());
                    if resp.hovered() {
                        app.hover_table_rc = (r + 1, c + 1);
                    }
                    if resp.clicked() {
                        clicked_rc = Some((r + 1, c + 1));
                    }
                    let lit = (r + 1) <= app.hover_table_rc.0 && (c + 1) <= app.hover_table_rc.1;
                    let fill = if lit {
                        egui::Color32::from_rgb(209, 231, 253)
                    } else {
                        egui::Color32::WHITE
                    };
                    let stroke = if lit {
                        egui::Stroke::new(1.3_f32, HANCOM_BLUE)
                    } else {
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(185, 195, 210))
                    };
                    ui.painter().rect(cell_rect, 2.0, fill, stroke, egui::StrokeKind::Middle);
                }
            }

            if let Some((r, c)) = clicked_rc {
                app.insert_block_after_selected(Block::Table(Table::new(r, c)), &format!("표({r}×{c}) 삽입"));
                close_now = true;
            }

            ui.separator();
            ui.label("직접 입력:");
            egui::Grid::new("tbl_make_grid").num_columns(2).show(ui, |ui| {
                ui.label("줄 수 (행):");
                ui.add(egui::DragValue::new(&mut app.new_table_rows).range(1..=20));
                ui.end_row();
                ui.label("칸 수 (열):");
                ui.add(egui::DragValue::new(&mut app.new_table_cols).range(1..=10));
                ui.end_row();
            });
            ui.add_space(4.0);
            if ui.button("직접 크기 표 만들기").clicked() {
                let r = app.new_table_rows;
                let c = app.new_table_cols;
                app.insert_block_after_selected(Block::Table(Table::new(r, c)), &format!("표({r}×{c}) 삽입"));
                close_now = true;
            }
        });
    app.show_table_dialog = open && !close_now;
}

/// Vector Shape Insertion Dialog (`도형 넣기`).
pub(super) fn draw_shape_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_shape_dialog {
        return;
    }
    let mut open = app.show_shape_dialog;
    let mut close_now = false;
    egui::Window::new("도형 넣기 (야채한글)")
        .open(&mut open)
        .collapsible(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            ui.label("도형 종류:");
            ui.horizontal_wrapped(|ui| {
                for &kind in SHAPE_KINDS {
                    ui.selectable_value(&mut app.shape_kind, kind, kind.label());
                }
            });
            ui.separator();
            ui.label("도형 안 글자:");
            ui.text_edit_singleline(&mut app.shape_text);
            ui.label("색상 테마:");
            ui.horizontal(|ui| {
                for &(name, fill, stroke) in SHAPE_COLOR_THEMES {
                    let active = app.shape_fill.eq_ignore_ascii_case(fill);
                    if ui.selectable_label(active, name).clicked() {
                        app.shape_fill = fill.to_string();
                        app.shape_stroke = stroke.to_string();
                    }
                }
            });
            ui.add_space(6.0);
            if ui.button("도형 삽입").clicked() && !app.is_read_only() {
                let mut sh = ShapeBlock::new(app.shape_kind, app.shape_text.clone());
                sh.fill_color = app.shape_fill.clone();
                sh.stroke_color = app.shape_stroke.clone();
                app.insert_block_after_selected(Block::Shape(sh), &format!("도형({}) 삽입", app.shape_kind.label()));
                close_now = true;
            }
        });
    app.show_shape_dialog = open && !close_now;
}

/// Authentic Hangul 2018 `개인 정보 보호하기` dialog matching 07_보안/03_개인_정보_찾아서_보호.png!

fn draw_paragraph_note_dialog(
    app: &mut YachaeApp,
    ctx: &egui::Context,
    title: &str,
    undo_note: &str,
    open_flag: impl FnOnce(&YachaeApp) -> bool,
    set_open: impl FnOnce(&mut YachaeApp, bool),
    draft_mut: impl Fn(&mut YachaeApp) -> &mut String,
    apply_note: impl FnOnce(&mut hwpx_core::Paragraph, Option<String>),
) {
    let mut open = open_flag(app);
    if !open {
        return;
    }
    let mut close_now = false;
    let ro = app.is_read_only();
    egui::Window::new(title)
        .open(&mut open)
        .collapsible(false)
        .default_width(340.0)
        .show(ctx, |ui| {
            ui.text_edit_multiline(draft_mut(app));
            if ui.button("저장").clicked() && !ro {
                let sel = app.current().selected_block;
                let draft = draft_mut(app).trim().to_string();
                let tab = app.current_mut();
                tab.push_undo(undo_note);
                if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
                    apply_note(p, if draft.is_empty() { None } else { Some(draft) });
                }
                close_now = true;
            }
        });
    set_open(app, open && !close_now);
}

pub(super) fn draw_memo_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    draw_paragraph_note_dialog(
        app,
        ctx,
        "메모 편집",
        "메모 저장",
        |a| a.show_memo_dialog,
        |a, v| a.show_memo_dialog = v,
        |a| &mut a.memo_draft,
        |p, v| p.memo = v,
    );
}

pub(super) fn draw_footnote_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    draw_paragraph_note_dialog(
        app,
        ctx,
        "각주 편집",
        "각주 저장",
        |a| a.show_footnote_dialog,
        |a, v| a.show_footnote_dialog = v,
        |a| &mut a.footnote_draft,
        |p, v| p.footnote = v,
    );
}

pub(super) fn draw_hyperlink_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_hyperlink_dialog {
        return;
    }
    let mut open = app.show_hyperlink_dialog;
    let mut close_now = false;
    egui::Window::new("하이퍼링크 넣기")
        .open(&mut open)
        .collapsible(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            ui.label("표시할 이름 (비우면 URL 표시):");
            ui.text_edit_singleline(&mut app.hyperlink_label_draft);
            ui.label("연결할 URL:");
            ui.text_edit_singleline(&mut app.hyperlink_draft);
            ui.horizontal(|ui| {
                if ui.button("적용").clicked() && !app.is_read_only() {
                    let sel = app.current().selected_block;
                    let draft = app.hyperlink_draft.trim().to_string();
                    let lbl = app.hyperlink_label_draft.trim().to_string();
                    let tab = app.current_mut();
                    tab.push_undo("하이퍼링크 적용");
                    if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
                        p.hyperlink = if draft.is_empty() { None } else { Some(draft) };
                        p.hyperlink_label = if lbl.is_empty() { None } else { Some(lbl) };
                    }
                    close_now = true;
                }
                if ui.button("링크 해제").clicked() && !app.is_read_only() {
                    let sel = app.current().selected_block;
                    let tab = app.current_mut();
                    tab.push_undo("하이퍼링크 제거");
                    if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
                        p.hyperlink = None;
                        p.hyperlink_label = None;
                    }
                    close_now = true;
                }
            });
        });
    app.show_hyperlink_dialog = open && !close_now;
}

pub(super) fn draw_equation_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_equation_dialog {
        return;
    }
    let mut open = app.show_equation_dialog;
    let mut close_now = false;
    egui::Window::new("수식 편집기 (야채한글)")
        .open(&mut open)
        .collapsible(false)
        .default_width(390.0)
        .show(ctx, |ui| {
            ui.label("수식 입력 (자주 쓰는 수식 기호를 클릭해 추가하세요):");
            ui.horizontal_wrapped(|ui| {
                for &sym in EQUATION_SYMBOLS {
                    if ui.small_button(sym).clicked() {
                        app.equation_draft.push_str(sym);
                    }
                }
            });
            ui.text_edit_multiline(&mut app.equation_draft);
            ui.horizontal(|ui| {
                if ui.button("문서에 수식 상자로 넣기").clicked() && !app.is_read_only() {
                    let eq = app.equation_draft.trim().to_string();
                    app.insert_block_after_selected(
                        Block::TextBox(hwpx_core::TextBoxBlock {
                            title: "수식 (Equation)".to_string(),
                            text: eq,
                            border_color: "#475569".to_string(),
                            fill_color: "#F8FAFC".to_string(),
                            alignment: Alignment::Left,
                            ..Default::default()
                        }),
                        "수식 삽입",
                    );
                    close_now = true;
                }
                if ui.button("현재 문단에 텍스트로 넣기").clicked() && !app.is_read_only() {
                    let eq = app.equation_draft.trim().to_string();
                    app.append_text_to_selected_para(&eq);
                    close_now = true;
                }
            });
        });
    app.show_equation_dialog = open && !close_now;
}

