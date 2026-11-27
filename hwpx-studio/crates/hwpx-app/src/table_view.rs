use eframe::egui;
use hwpx_core::{Alignment, Table, TableCell, TableStylePreset, VertAlign};

use crate::fonts::{make_text_format, parse_hex_color, LoadedFonts, HANCOM_BLUE};
use crate::text_engine::{layout_hangul_galley, HangulLayoutSpec};

const CELL_PAD: f32 = 6.0;

#[derive(Default)]
pub struct TableViewActions {
    pub select_table: bool,
    pub dirty: bool,
    pub selected_cell: Option<(usize, usize)>,
    pub cell_selection: Option<(usize, usize, usize, usize)>,
    pub cell_block_mode: bool,
    pub pending_cell_focus: Option<(usize, usize)>,
    pub resize_col: Option<(usize, f32)>,
}

pub struct TableViewCtx<'a> {
    pub active_tab_id: usize,
    pub block_idx: usize,
    pub avail_w: f32,
    pub zoom: f32,
    pub ro: bool,
    pub shift_held: bool,
    pub tab_pressed: bool,
    pub shift_tab_pressed: bool,
    pub loaded_fonts: &'a LoadedFonts,
    pub cur_selected_cell: Option<(usize, usize)>,
    pub cur_cell_selection: Option<(usize, usize, usize, usize)>,
    pub cur_cell_block_mode: bool,
    pub pending_focus: Option<(usize, usize)>,
    pub row_range: Option<(usize, usize)>,
}

pub fn draw_table_block(ui: &mut egui::Ui, tbl: &mut Table, vctx: &TableViewCtx<'_>) -> TableViewActions {
    let mut actions = TableViewActions {
        cell_selection: vctx.cur_cell_selection,
        cell_block_mode: vctx.cur_cell_block_mode,
        ..Default::default()
    };
    tbl.ensure_col_weights();
    let weights = tbl.normalized_col_weights();
    let (row_cnt, col_cnt) = (tbl.rows.len(), weights.len().max(tbl.col_count()));
    if row_cnt == 0 || col_cnt == 0 {
        return actions;
    }
    let (r_lo, r_hi) = match vctx.row_range {
        Some((a, b)) => (a.min(row_cnt - 1), b.min(row_cnt).max(a.min(row_cnt - 1) + 1)),
        None => (0, row_cnt),
    };

    let total_tbl_w = (vctx.avail_w - 4.0).max(160.0);
    let col_x = prefix_sums(&compute_col_widths(&weights, total_tbl_w, col_cnt));

    let mut row_heights = vec![24.0 * vctx.zoom + CELL_PAD * 2.0; row_cnt];
    for pass in 0..2 {
        for (r, row) in tbl.rows.iter().enumerate() {
            for (c, cell) in row.cells.iter().enumerate() {
                if cell.hidden || (pass == 0) != (cell.row_span <= 1) { continue; }
                let c_end = (c + cell.col_span.max(1) as usize).min(col_cnt);
                let inner_w = (col_x[c_end] - col_x[c] - CELL_PAD * 2.0).max(20.0);
                let needed = measure_cell_h(ui, cell, inner_w, vctx.zoom, vctx.loaded_fonts) + CELL_PAD * 2.0;
                if pass == 0 {
                    row_heights[r] = row_heights[r].max(needed);
                } else {
                    let r_end = (r + cell.row_span.max(1) as usize).min(row_cnt);
                    let span_h: f32 = row_heights[r..r_end].iter().sum();
                    if needed > span_h {
                        let extra = (needed - span_h) / (r_end - r).max(1) as f32;
                        row_heights[r..r_end].iter_mut().for_each(|rh| *rh += extra);
                    }
                }
            }
        }
    }
    let slice_heights: Vec<f32> = row_heights[r_lo..r_hi].to_vec();
    let slice_y = prefix_sums(&slice_heights);
    let total_tbl_h = *slice_y.last().unwrap_or(&0.0);

    let visible_cells: Vec<(usize, usize)> = tbl.rows.iter().enumerate().flat_map(|(r, row)| {
        row.cells.iter().enumerate().filter_map(move |(c, cell)| (!cell.hidden).then_some((r, c)))
    }).collect();

    if actions.cell_block_mode {
        handle_cell_block_keys(ui, &mut actions, vctx.cur_selected_cell, row_cnt, col_cnt);
    }

    let (outer_rect, _) = ui.allocate_exact_size(egui::vec2(total_tbl_w, total_tbl_h.max(24.0)), egui::Sense::hover());
    let (header_bg, preset_border) = preset_colors(tbl.style);
    let sel_tint = egui::Color32::from_rgba_unmultiplied(43, 124, 211, 52);
    let mut active_cell_rect: Option<egui::Rect> = None;

    for r in r_lo..r_hi {
        let row = &mut tbl.rows[r];
        let sy0 = slice_y[r - r_lo];
        for (c, cell) in row.cells.iter_mut().enumerate() {
            if cell.hidden { continue; }
            let r_end = (r + cell.row_span.max(1) as usize).min(r_hi);
            let c_end = (c + cell.col_span.max(1) as usize).min(col_cnt);
            let sy1 = slice_y[r_end - r_lo];
            let cell_rect = egui::Rect::from_min_max(
                egui::pos2(outer_rect.min.x + col_x[c], outer_rect.min.y + sy0),
                egui::pos2(outer_rect.min.x + col_x[c_end], outer_rect.min.y + sy1),
            );

            ui.painter().rect_filled(cell_rect, 0.0, resolve_cell_bg(cell, tbl.style, r, header_bg));
            if let Some((r1, c1, r2, c2)) = actions.cell_selection {
                let ((sr0, sr1), (sc0, sc1)) = ((r1.min(r2), r1.max(r2)), (c1.min(c2), c1.max(c2)));
                if (sr0 != sr1 || sc0 != sc1 || actions.cell_block_mode)
                    && r <= sr1 && (r_end - 1) >= sr0 && c <= sc1 && (c_end - 1) >= sc0
                {
                    ui.painter().rect_filled(cell_rect, 0.0, sel_tint);
                }
            }

            let border_col = cell.border_color.as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(parse_hex_color)
                .unwrap_or(preset_border);
            ui.painter().rect_stroke(cell_rect, 0.0, egui::Stroke::new(1.0_f32, border_col), egui::StrokeKind::Inside);

            if vctx.cur_selected_cell == Some((r, c)) || actions.selected_cell == Some((r, c)) {
                active_cell_rect = Some(cell_rect);
            }

            let inner_rect = cell_rect.shrink(CELL_PAD);
            let inner_w = inner_rect.width().max(20.0);
            let cell_st = cell.to_char_style();
            let cell_align = cell.alignment;
            let text_h = cell_galley(ui, &cell.text, &cell_st, cell_align, inner_w, vctx.zoom, vctx.loaded_fonts).rect.height();
            let top_pad = match cell.vert_align {
                VertAlign::Top => 0.0,
                VertAlign::Middle => ((inner_rect.height() - text_h) * 0.5).max(0.0),
                VertAlign::Bottom => (inner_rect.height() - text_h).max(0.0),
            };
            let content_rect = egui::Rect::from_min_max(
                egui::pos2(inner_rect.min.x, (inner_rect.min.y + top_pad).min(inner_rect.max.y)),
                inner_rect.max,
            );

            let mut clicked_text = false;
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));
            let st_lay = cell_st.clone();
            let mut layouter = |ui: &egui::Ui, s: &str, ww: f32| {
                let mw = if ww.is_finite() && ww > 16.0 { ww.min(inner_w) } else { inner_w };
                cell_galley(ui, s, &st_lay, cell_align, mw, vctx.zoom, vctx.loaded_fonts)
            };
            let resp = child.add(
                egui::TextEdit::multiline(&mut cell.text)
                    .id_source(("yachae_cell", vctx.active_tab_id, vctx.block_idx, r, c))
                    .layouter(&mut layouter)
                    .margin(egui::Margin::ZERO)
                    .frame(false)
                    .interactive(!vctx.ro && !actions.cell_block_mode)
                    .desired_rows(1)
                    .desired_width(inner_w),
            );

            if vctx.pending_focus == Some((r, c)) {
                resp.request_focus();
                actions.selected_cell = Some((r, c));
            }
            if resp.clicked() && vctx.shift_held {
                clicked_text = true;
                select_cell_range(&mut actions, vctx.cur_selected_cell, r, c);
            } else if resp.gained_focus() || resp.clicked() || resp.secondary_clicked() {
                clicked_text = true;
                actions.select_table = true;
                actions.selected_cell = Some((r, c));
                if !vctx.shift_held {
                    actions.cell_selection = None;
                    actions.cell_block_mode = false;
                }
            }
            if resp.has_focus() && (vctx.tab_pressed || vctx.shift_tab_pressed) {
                if let Some(pos) = visible_cells.iter().position(|&rc| rc == (r, c)) {
                    let target = if vctx.tab_pressed { visible_cells.get(pos + 1).copied() }
                        else if pos > 0 { visible_cells.get(pos - 1).copied() }
                        else { None };
                    if let Some(next_rc) = target {
                        actions.pending_cell_focus = Some(next_rc);
                        actions.cell_selection = None;
                    }
                }
            }
            if resp.changed() { actions.dirty = true; }

            if !clicked_text && ui.rect_contains_pointer(cell_rect) && ui.input(|i| i.pointer.primary_clicked()) {
                if vctx.shift_held {
                    select_cell_range(&mut actions, vctx.cur_selected_cell, r, c);
                } else {
                    actions.select_table = true;
                    actions.selected_cell = Some((r, c));
                    actions.cell_selection = None;
                    actions.cell_block_mode = false;
                    actions.pending_cell_focus = Some((r, c));
                }
            }
        }
    }

    if let Some(ar) = active_cell_rect {
        ui.painter().rect_stroke(ar, 0.0, egui::Stroke::new(1.8_f32, HANCOM_BLUE), egui::StrokeKind::Inside);
    }

    if !vctx.ro {
        for c in 0..col_cnt.saturating_sub(1) {
            let x = outer_rect.min.x + col_x[c + 1];
            let handle = egui::Rect::from_center_size(egui::pos2(x, outer_rect.center().y), egui::vec2(6.0, outer_rect.height()));
            let drag = ui.interact(handle, ui.id().with(("tbl_col_resize", vctx.active_tab_id, vctx.block_idx, c)), egui::Sense::drag());
            if drag.hovered() || drag.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                ui.painter().line_segment([egui::pos2(x, outer_rect.min.y), egui::pos2(x, outer_rect.max.y)], egui::Stroke::new(2.0_f32, HANCOM_BLUE));
            }
            if drag.dragged() {
                actions.resize_col = Some((c, drag.drag_delta().x / total_tbl_w));
            }
        }
    }

    actions
}

fn select_cell_range(actions: &mut TableViewActions, cur_cell: Option<(usize, usize)>, r: usize, c: usize) {
    let anchor = actions.cell_selection.map(|(r1, c1, _, _)| (r1, c1)).or(cur_cell).unwrap_or((r, c));
    actions.select_table = true;
    actions.selected_cell = Some((r, c));
    actions.cell_selection = Some((anchor.0, anchor.1, r, c));
}

fn handle_cell_block_keys(
    ui: &egui::Ui,
    actions: &mut TableViewActions,
    cur_cell: Option<(usize, usize)>,
    row_cnt: usize,
    col_cnt: usize,
) {
    let (esc, up, down, left, right) = ui.input(|i| (
        i.key_pressed(egui::Key::Escape),
        i.key_pressed(egui::Key::ArrowUp),
        i.key_pressed(egui::Key::ArrowDown),
        i.key_pressed(egui::Key::ArrowLeft),
        i.key_pressed(egui::Key::ArrowRight),
    ));
    if esc {
        actions.cell_block_mode = false;
        actions.cell_selection = None;
        return;
    }
    if !(up || down || left || right) { return; }
    let (ar, ac, mut fr, mut fc) = actions.cell_selection.unwrap_or_else(|| {
        let (r, c) = cur_cell.unwrap_or((0, 0));
        (r, c, r, c)
    });
    if up { fr = fr.saturating_sub(1); }
    if down { fr = (fr + 1).min(row_cnt - 1); }
    if left { fc = fc.saturating_sub(1); }
    if right { fc = (fc + 1).min(col_cnt - 1); }
    actions.cell_selection = Some((ar, ac, fr, fc));
    actions.selected_cell = Some((fr, fc));
}

fn compute_col_widths(weights: &[f32], total_w: f32, col_cnt: usize) -> Vec<f32> {
    let min_cw = (total_w / col_cnt.max(1) as f32).min(44.0).max(24.0);
    let mut widths: Vec<f32> = (0..col_cnt)
        .map(|i| (total_w * weights.get(i).copied().unwrap_or(1.0 / col_cnt as f32)).max(min_cw))
        .collect();
    let scale = total_w / widths.iter().sum::<f32>().max(1.0);
    widths.iter_mut().for_each(|w| *w *= scale);
    widths
}

fn prefix_sums(vals: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(vals.len() + 1);
    let mut acc = 0.0_f32;
    out.push(0.0);
    for &v in vals { acc += v; out.push(acc); }
    out
}

fn preset_colors(style: TableStylePreset) -> (egui::Color32, egui::Color32) {
    match style {
        TableStylePreset::HancomBlue => (egui::Color32::from_rgb(232, 241, 252), egui::Color32::from_rgb(125, 167, 217)),
        TableStylePreset::YachaeGreen => (egui::Color32::from_rgb(230, 244, 234), egui::Color32::from_rgb(110, 178, 138)),
        TableStylePreset::Classic | TableStylePreset::Striped => (egui::Color32::from_rgb(237, 242, 247), egui::Color32::from_rgb(148, 163, 184)),
    }
}

fn resolve_cell_bg(cell: &TableCell, style: TableStylePreset, r: usize, header_bg: egui::Color32) -> egui::Color32 {
    if let Some(hex) = cell.bg_color.as_deref().filter(|s| !s.trim().is_empty()) { return parse_hex_color(hex); }
    if cell.is_header { header_bg }
    else if style == TableStylePreset::Striped && r % 2 == 1 { egui::Color32::from_rgb(248, 250, 252) }
    else { egui::Color32::WHITE }
}

fn cell_galley(
    ui: &egui::Ui, text: &str, st: &hwpx_core::CharStyle, align: Alignment, max_w: f32, zoom: f32, loaded: &LoadedFonts,
) -> std::sync::Arc<egui::Galley> {
    let base_px = (st.font_size_pt * 1.2 * zoom).clamp(9.0, 44.0);
    let mut fmt = make_text_format(st, base_px, loaded, parse_hex_color(&st.text_color));
    let lh = (fmt.font_id.size * 1.42).max(15.0);
    fmt.line_height = Some(lh);
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, fmt);
    let ratio = [(st.char_ratio as f32 / 100.0).clamp(0.5, 2.0)];
    let spec = HangulLayoutSpec {
        align, max_w, first_line_indent_px: 0.0, right_indent_px: 0.0,
        default_line_h: lh, section_ratios: &ratio, tab_stops: &[], px_per_pt: 1.33 * zoom,
    };
    ui.fonts(|f| layout_hangul_galley(f, job, &spec))
}

fn measure_cell_h(ui: &egui::Ui, cell: &TableCell, inner_w: f32, zoom: f32, loaded: &LoadedFonts) -> f32 {
    let st = cell.to_char_style();
    cell_galley(ui, &cell.text, &st, cell.alignment, inner_w, zoom, loaded).rect.height()
}
