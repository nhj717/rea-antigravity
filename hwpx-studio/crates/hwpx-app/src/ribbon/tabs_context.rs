use eframe::egui;
use hwpx_core::{format_korean_number, Alignment, Block, VertAlign};

use crate::icons::{ribbon_group, ribbon_large_button, ribbon_small_button, IconKind};
use crate::state::YachaeApp;
use crate::ui_helpers::button_fill_color;

use super::compact_icon_btn;

const CELL_BTN_ACTIVE_BG: (egui::Color32, egui::Color32) = (
    egui::Color32::from_rgb(212, 231, 252),
    egui::Color32::from_rgb(44, 72, 112),
);
const CELL_BTN_HOVER_BG: (egui::Color32, egui::Color32) = (
    egui::Color32::from_rgb(227, 238, 251),
    egui::Color32::from_rgb(56, 63, 76),
);

fn cell_9way_btn(
    ui: &mut egui::Ui,
    ha: Alignment,
    va: VertAlign,
    active: bool,
    enabled: bool,
    pal: &crate::fonts::SkinPalette,
) -> egui::Response {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(17.0, 15.0), sense);
    let bg = button_fill_color(
        active,
        resp.hovered() && enabled,
        pal.is_dark,
        CELL_BTN_ACTIVE_BG,
        CELL_BTN_HOVER_BG,
    );
    let border = if active { pal.accent } else { pal.hairline };
    ui.painter().rect(
        rect,
        2.0,
        bg,
        egui::Stroke::new(1.0_f32, border),
        egui::StrokeKind::Middle,
    );
    let dx = match ha {
        Alignment::Left => -3.5,
        Alignment::Right => 3.5,
        _ => 0.0,
    };
    let dy = match va {
        VertAlign::Top => -3.2,
        VertAlign::Middle => 0.0,
        VertAlign::Bottom => 3.2,
    };
    let p = rect.center() + egui::vec2(dx, dy);
    ui.painter().line_segment(
        [egui::pos2(p.x - 2.6, p.y), egui::pos2(p.x + 2.6, p.y)],
        egui::Stroke::new(
            2.0_f32,
            if active {
                pal.accent
            } else {
                pal.text_primary
            },
        ),
    );
    resp.on_hover_text(format!("셀 정렬: {} · {}", ha.label(), va.label()))
}

fn apply_table_formula(
    app: &mut YachaeApp,
    sel: usize,
    r: usize,
    c: usize,
    undo_note: &str,
    label: &str,
    by_col: bool,
    is_avg: bool,
) {
    let tab = app.current_mut();
    tab.push_undo(undo_note);
    let msg = if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
        let (sum, cnt) = if by_col {
            t.column_numbers(c, Some(r))
        } else {
            t.row_numbers(r, Some(c))
        };
        if cnt > 0 {
            let val = if is_avg { sum / cnt as f64 } else { sum };
            let txt = format_korean_number(val);
            if let Some(cell) = t.rows.get_mut(r).and_then(|row| row.cells.get_mut(c)) {
                cell.text = txt.clone();
            }
            format!("{label} 계산 완료: {txt} ({cnt}개 셀)")
        } else {
            let axis = if by_col { "열" } else { "행" };
            format!("이 {axis}에 계산할 숫자가 없습니다.")
        }
    } else {
        String::new()
    };
    app.status_message = msg;
}

pub(super) fn draw_tab_table(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();
    let sel = app.current().selected_block;
    if !matches!(app.current().doc.blocks.get(sel), Some(Block::Table(_))) {
        ui.label("표를 선택해 주세요.");
        return;
    }

    ribbon_group(ui, "행 / 열 편집", &pal, |ui| {
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::RowAdd, "위에 줄 추가", false, !ro, &pal).clicked()
            {
                app.table_insert_row(true);
            }
            if ribbon_small_button(ui, IconKind::RowAdd, "아래에 줄 추가", false, !ro, &pal)
                .clicked()
            {
                app.table_insert_row(false);
            }
        });
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::ColAdd, "왼쪽에 칸 추가", false, !ro, &pal)
                .clicked()
            {
                app.table_insert_col(true);
            }
            if ribbon_small_button(ui, IconKind::ColAdd, "오른쪽에 칸 추가", false, !ro, &pal)
                .clicked()
            {
                app.table_insert_col(false);
            }
        });
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::RowDel, "줄 지우기", false, !ro, &pal).clicked() {
                app.table_delete_row();
            }
            if ribbon_small_button(ui, IconKind::ColDel, "칸 지우기", false, !ro, &pal).clicked() {
                app.table_delete_col();
            }
        });
    });

    ribbon_group(ui, "셀 합치기 · 나누기", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::CellMerge, "셀 합치기", false, !ro, &pal)
            .on_hover_text("선택 셀 영역(Shift+클릭/F5) 또는 오른쪽 셀과 합칩니다 (M)")
            .clicked()
        {
            app.table_merge_selected();
        }
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::CellMerge, "아래 셀 합치기", false, !ro, &pal)
                .on_hover_text("현재 셀과 바로 아래 셀을 세로로 합칩니다")
                .clicked()
            {
                app.table_merge_down();
            }
            if ribbon_small_button(ui, IconKind::CellSplit, "셀 나누기...", false, !ro, &pal)
                .on_hover_text("병합 셀 해제 또는 R×C 줄·칸 나누기 (S)")
                .clicked()
            {
                app.show_cell_split_dialog = true;
            }
            if ribbon_small_button(ui, IconKind::CellSplit, "병합 해제", false, !ro, &pal)
                .on_hover_text("합쳐진 셀만 즉시 원상태로 되돌립니다")
                .clicked()
            {
                app.table_split_selected();
            }
        });
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::Columns, "열 너비 같게", false, !ro, &pal)
                .clicked()
            {
                let tab = app.current_mut();
                tab.push_undo("열 너비 균등화");
                if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                    t.equalize_col_widths();
                }
                app.status_message = "모든 열 너비를 균등하게 맞췄습니다.".to_string();
            }
            let cbm = app.current().cell_block_mode;
            if ribbon_small_button(ui, IconKind::Table, "셀 블록(F5)", cbm, !ro, &pal)
                .on_hover_text("F5 셀 블록 선택 모드 전환 (방향키로 범위 지정)")
                .clicked()
            {
                let tab = app.current_mut();
                tab.cell_block_mode = !tab.cell_block_mode;
                if tab.cell_block_mode {
                    let (r, c) = match tab.selected_cell {
                        Some((b, r, c)) if b == sel => (r, c),
                        _ => (0, 0),
                    };
                    tab.selected_cell = Some((sel, r, c));
                    tab.cell_selection = Some((sel, r, c, r, c));
                }
            }
        });
    });

    ribbon_group(ui, "내용 정렬", &pal, |ui| {
        let cur_ha = app.active_alignment();
        let cur_va = app.active_cell_vert_align().unwrap_or(VertAlign::Middle);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
            for va in [VertAlign::Top, VertAlign::Middle, VertAlign::Bottom] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for ha in [Alignment::Left, Alignment::Center, Alignment::Right] {
                        if cell_9way_btn(ui, ha, va, cur_ha == ha && cur_va == va, !ro, &pal)
                            .clicked()
                        {
                            app.set_selected_cell_9way_align(ha, va);
                        }
                    }
                });
            }
        });
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for (va, ic, tip) in [
                    (VertAlign::Top, IconKind::VertTop, "세로 정렬: 위"),
                    (VertAlign::Middle, IconKind::VertMiddle, "세로 정렬: 가운데"),
                    (VertAlign::Bottom, IconKind::VertBottom, "세로 정렬: 아래"),
                ] {
                    if compact_icon_btn(ui, ic, tip, cur_va == va, pal.is_dark).clicked() && !ro {
                        app.set_selected_cell_vert_align(va);
                    }
                }
                ui.separator();
                if ribbon_small_button(ui, IconKind::Sort, "열 정렬↑", false, !ro, &pal).clicked()
                {
                    app.sort_selected(true);
                }
                if ribbon_small_button(ui, IconKind::Table, "표 뒤집기", false, !ro, &pal)
                    .clicked()
                {
                    let tab = app.current_mut();
                    tab.push_undo("표 뒤집기");
                    if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                        t.transpose();
                    }
                    app.status_message = "표의 행과 열을 뒤집었습니다.".to_string();
                }
            });
            ui.horizontal(|ui| {
                for (ha, ic, tip) in [
                    (Alignment::Justify, IconKind::AlignJustify, "양쪽 정렬"),
                    (Alignment::Left, IconKind::AlignLeft, "왼쪽 정렬"),
                    (Alignment::Center, IconKind::AlignCenter, "가운데 정렬"),
                    (Alignment::Right, IconKind::AlignRight, "오른쪽 정렬"),
                    (Alignment::Distribute, IconKind::AlignDistribute, "배분 정렬"),
                    (Alignment::Divide, IconKind::AlignDivide, "나눔 정렬"),
                ] {
                    if compact_icon_btn(ui, ic, tip, cur_ha == ha, pal.is_dark).clicked() && !ro {
                        app.set_selected_alignment(ha);
                    }
                }
            });
        });
    });

    ribbon_group(ui, "블록 계산식", &pal, |ui| {
        let cell_pos = match app.current().selected_cell {
            Some((b, r, c)) if b == sel => Some((r, c)),
            _ => None,
        };
        if ribbon_large_button(ui, IconKind::FormulaSum, "열 합계", false, !ro && cell_pos.is_some(), &pal)
            .on_hover_text("현재 열의 숫자를 더해 선택 셀에 입력")
            .clicked()
        {
            if let Some((r, c)) = cell_pos {
                apply_table_formula(app, sel, r, c, "표 열 합계", "열 합계", true, false);
            }
        }
        ui.vertical(|ui| {
            for (lbl, undo, is_col, is_avg) in [
                ("열 평균", "표 열 평균", true, true),
                ("행 합계", "표 행 합계", false, false),
            ] {
                if ribbon_small_button(ui, IconKind::FormulaSum, lbl, false, !ro && cell_pos.is_some(), &pal).clicked() {
                    if let Some((r, c)) = cell_pos {
                        apply_table_formula(app, sel, r, c, undo, lbl, is_col, is_avg);
                    }
                }
            }
        });
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.add_enabled(
                    !ro && cell_pos.is_some(),
                    egui::TextEdit::singleline(&mut app.formula_draft)
                        .desired_width(92.0)
                        .hint_text("=SUM(A1:C1)"),
                );
                if ui
                    .add_enabled(
                        !ro && cell_pos.is_some(),
                        egui::Button::new("계산").small(),
                    )
                    .on_hover_text("SUM/AVG/MIN/MAX/PROD 범위 수식을 계산해 선택 셀에 입력")
                    .clicked()
                {
                    if let Some((r, c)) = cell_pos {
                        let expr = app.formula_draft.clone();
                        let tab = app.current_mut();
                        tab.push_undo("표 범위 계산식");
                        let msg = if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                            if let Some(val) = t.eval_formula(&expr) {
                                let txt = format_korean_number(val);
                                if let Some(cell) = t.rows.get_mut(r).and_then(|row| row.cells.get_mut(c)) {
                                    cell.text = txt.clone();
                                }
                                format!("계산식 적용 ({expr}): {txt}")
                            } else {
                                format!("계산식 오류 또는 숫자 없음: {expr}")
                            }
                        } else {
                            String::new()
                        };
                        app.status_message = msg;
                    }
                }
            });
            ui.label(
                egui::RichText::new("예: SUM(A1:C1), AVG(B2:B4)")
                    .size(9.5)
                    .color(pal.text_muted),
            );
        });
    });
}
