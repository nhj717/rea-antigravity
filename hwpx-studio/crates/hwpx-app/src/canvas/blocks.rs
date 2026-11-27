use eframe::egui;
use hwpx_core::Block;

use crate::fonts::{LoadedFonts, SkinTheme, HANCOM_BLUE, YACHAE_GREEN};
use crate::pagination::BlockSlice;
use crate::state::DocumentTab;
use crate::table_view::{draw_table_block, TableViewCtx};

use super::editing::{set_block_sel, CanvasDeferredActions, CanvasInputFlags};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_table_entry(
    ui: &mut egui::Ui,
    tab: &mut DocumentTab,
    active_tab_id: usize,
    idx: usize,
    slice: &BlockSlice,
    this_col_w: f32,
    zoom: f32,
    tab_ro: bool,
    show_format_codes: bool,
    loaded_fonts: &LoadedFonts,
    keys: CanvasInputFlags,
    deferred: &mut CanvasDeferredActions,
) {
    let cur_selected_cell = match tab.selected_cell {
        Some((b, r, c)) if b == idx => Some((r, c)),
        _ => None,
    };
    let cur_cell_selection = match tab.cell_selection {
        Some((b, r1, c1, r2, c2)) if b == idx => Some((r1, c1, r2, c2)),
        _ => None,
    };
    let cur_cell_block_mode = tab.cell_block_mode && tab.selected_block == idx;
    let pending_focus = match tab.pending_cell_focus {
        Some((b, r, c)) if b == idx => Some((r, c)),
        _ => None,
    };
    let row_range = match *slice {
        BlockSlice::TableRows { row_start, row_end, .. } => Some((row_start, row_end)),
        _ => None,
    };
    let Some(Block::Table(tbl)) = tab.doc.blocks.get_mut(idx) else {
        return;
    };
    if show_format_codes {
        ui.label(egui::RichText::new("[표]").size(10.0).color(YACHAE_GREEN));
    }
    let vctx = TableViewCtx {
        active_tab_id,
        block_idx: idx,
        avail_w: this_col_w,
        zoom,
        ro: tab_ro,
        shift_held: keys.shift_held,
        tab_pressed: keys.tab_pressed,
        shift_tab_pressed: keys.shift_tab_pressed,
        loaded_fonts,
        cur_selected_cell,
        cur_cell_selection,
        cur_cell_block_mode,
        pending_focus,
        row_range,
    };
    let acts = draw_table_block(ui, tbl, &vctx);
    if acts.dirty {
        tab.dirty = true;
    }
    if acts.select_table {
        set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, false);
        deferred.select_table = true;
    }
    if let Some((r, c)) = acts.selected_cell {
        tab.selected_cell = Some((idx, r, c));
    }
    if tab.selected_block == idx || acts.select_table {
        tab.cell_selection = acts.cell_selection.map(|(r1, c1, r2, c2)| (idx, r1, c1, r2, c2));
        tab.cell_block_mode = acts.cell_block_mode;
    }
    if pending_focus.is_some() {
        tab.pending_cell_focus = None;
    }
    if let Some((nr, nc)) = acts.pending_cell_focus {
        tab.pending_cell_focus = Some((idx, nr, nc));
    }
    if let Some((col_i, delta_frac)) = acts.resize_col {
        if col_i + 1 < tbl.col_weights.len() {
            let sum: f32 = tbl.col_weights.iter().sum::<f32>().max(0.001);
            let d = delta_frac * sum;
            if tbl.col_weights[col_i] + d > 0.25 && tbl.col_weights[col_i + 1] - d > 0.25 {
                tbl.col_weights[col_i] += d;
                tbl.col_weights[col_i + 1] -= d;
                tab.dirty = true;
            }
        }
    }
    ui.add_space(8.0);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_selection_and_context_menu(
    ui: &egui::Ui,
    block_resp: &egui::Response,
    idx: usize,
    block_count: usize,
    ro: bool,
    has_clip: bool,
    is_selected: bool,
    is_para: bool,
    in_block_sel: bool,
    multi_sel_active: bool,
    cur_skin: SkinTheme,
    deferred: &mut CanvasDeferredActions,
) {
    if (multi_sel_active && in_block_sel) || (is_selected && !is_para) {
        let r = block_resp.rect;
        if multi_sel_active && in_block_sel {
            ui.painter().rect_filled(
                r.expand2(egui::vec2(2.0, 0.0)),
                2.0,
                egui::Color32::from_rgba_unmultiplied(43, 124, 211, 20),
            );
        }
        ui.painter().line_segment(
            [
                egui::pos2(r.min.x - 6.0, r.min.y + 1.0),
                egui::pos2(r.min.x - 6.0, r.max.y - 1.0),
            ],
            egui::Stroke::new(if is_selected { 2.6_f32 } else { 2.0_f32 }, HANCOM_BLUE),
        );
    }

    block_resp.context_menu(|ui| {
        ui.label(egui::RichText::new("빠른 메뉴").strong().color(HANCOM_BLUE));
        ui.separator();
        if ui.add_enabled(!ro, egui::Button::new("오려두기")).clicked() {
            deferred.ctx_cut = true;
            ui.close_menu();
        }
        if ui.button("복사하기").clicked() {
            deferred.ctx_copy = true;
            ui.close_menu();
        }
        if ui.add_enabled(!ro && has_clip, egui::Button::new("붙이기")).clicked() {
            deferred.ctx_paste = true;
            ui.close_menu();
        }
        ui.separator();
        if ui.button("글자 모양 (Alt+L)...").clicked() {
            deferred.open_char_dlg = true;
            ui.close_menu();
        }
        if ui.button("문단 모양 (Alt+T)...").clicked() {
            deferred.open_para_dlg = true;
            ui.close_menu();
        }
        if ui.button("편집 용지 (F7)...").clicked() {
            deferred.open_page_dlg = true;
            ui.close_menu();
        }
        ui.separator();
        if !ro && idx > 0 && ui.button("블록 위로 이동").clicked() {
            deferred.move_up = Some(idx);
            ui.close_menu();
        }
        if !ro && idx + 1 < block_count && ui.button("블록 아래로 이동").clicked() {
            deferred.move_down = Some(idx);
            ui.close_menu();
        }
        if !ro && ui.button("블록 복제").clicked() {
            deferred.duplicate_idx = Some(idx);
            ui.close_menu();
        }
        if !ro && block_count > 1 && ui.button("블록 삭제").clicked() {
            deferred.delete_idx = Some(idx);
            ui.close_menu();
        }
        ui.separator();
        ui.menu_button("스킨 설정", |ui| {
            for sk in [SkinTheme::Default, SkinTheme::Pastel, SkinTheme::Dark] {
                if ui.selectable_label(cur_skin == sk, sk.label()).clicked() {
                    deferred.change_skin = Some(sk);
                    ui.close_menu();
                }
            }
        });
    });
}
