use eframe::egui;
use hwpx_core::Block;

use crate::fonts::CROP_MARK_BLUE;
use crate::state::DocumentTab;
use crate::text_engine::{paint_inline_para_mark, paint_sliced_galley};

use super::editing::{set_block_sel, CanvasDeferredActions};
use super::paragraph::ParaRenderCfg;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_para_fragment<'a>(
    ui: &mut egui::Ui,
    tab: &mut DocumentTab,
    cfg: &ParaRenderCfg<'_>,
    deferred: &mut CanvasDeferredActions,
    text: &mut String,
    prev_plain: &str,
    orig_override: bool,
    tab_ro: bool,
    edit_w: f32,
    extra_sp: f32,
    primary_font_id: &egui::FontId,
    primary_color: egui::Color32,
    ls: usize,
    le: usize,
    layouter: &mut dyn FnMut(&egui::Ui, &str, f32) -> std::sync::Arc<egui::Galley>,
) -> bool {
    let idx = cfg.idx;
    let zoom = cfg.zoom;
    let full_galley = layouter(ui, text, edit_w);
    let total_l = full_galley.rows.len().max(1);
    let ls = ls.min(total_l - 1);
    let le = le.clamp(ls + 1, total_l);
    let is_last_frag = le >= total_l;
    let row_h = (full_galley.rect.height() / total_l as f32).max(12.0);
    deferred.para_metrics.push((idx, (total_l, row_h, extra_sp)));

    let y0 = full_galley.rows[ls].rect.min.y;
    let y1 = full_galley.rows[le - 1].rect.max.y;
    let frag_h = (y1 - y0).max(12.0);
    let (frag_rect, frag_resp) = ui.allocate_exact_size(egui::vec2(edit_w, frag_h), egui::Sense::click());

    if ls == 0 && !tab_ro && !orig_override {
        let mut sub_ui = ui.new_child(egui::UiBuilder::new().max_rect(frag_rect));
        sub_ui.set_clip_rect(frag_rect.intersect(ui.clip_rect()));
        let out = egui::TextEdit::multiline(text)
            .id_source(("yachae_para", cfg.active_tab_id, idx))
            .layouter(layouter)
            .margin(egui::Margin::ZERO)
            .horizontal_align(egui::Align::LEFT)
            .frame(false)
            .interactive(true)
            .desired_rows(1)
            .desired_width(edit_w)
            .show(&mut sub_ui);
        if out.response.changed() {
            if let Some(Block::Paragraph(para)) = tab.doc.blocks.get_mut(idx) {
                para.update_text_preserving_runs(text);
            }
            deferred.typing_undo_before = Some((idx, prev_plain.to_string()));
            tab.dirty = true;
        }
        if out.response.gained_focus() || out.response.clicked() {
            set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, cfg.keys.shift_held);
        }
        if let Some(range) = out.cursor_range.filter(|_| out.response.has_focus()) {
            let (a, b) = (range.primary.ccursor.index, range.secondary.ccursor.index);
            tab.text_selection = Some((idx, a.min(b), a.max(b)));
        }
    } else {
        paint_sliced_galley(ui.painter(), frag_rect.min, &full_galley, ls, le, primary_color);
        if frag_resp.clicked() {
            set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, cfg.keys.shift_held);
            if let Some(p) = frag_resp.interact_pointer_pos() {
                let cc = full_galley.cursor_from_pos(p - frag_rect.min + egui::vec2(0.0, y0)).ccursor.index;
                tab.text_selection = Some((idx, cc, cc));
            }
        }
    }
    if ls == 0 && !cfg.list_prefix.is_empty() {
        let r0 = &full_galley.rows[0];
        ui.painter().text(
            egui::pos2(frag_rect.min.x + r0.rect.min.x - 4.0 * zoom, frag_rect.min.y + r0.rect.center().y),
            egui::Align2::RIGHT_CENTER,
            cfg.list_prefix.trim_end(),
            primary_font_id.clone(),
            primary_color,
        );
    }
    if is_last_frag && cfg.show_para_marks {
        paint_inline_para_mark(
            ui.painter(),
            egui::pos2(frag_rect.min.x, frag_rect.min.y - y0),
            &full_galley,
            edit_w,
            CROP_MARK_BLUE,
        );
    }
    is_last_frag
}
