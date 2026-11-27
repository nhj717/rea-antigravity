use eframe::egui;
use hwpx_core::{Alignment, Block, HeadingLevel, RevisionViewMode};

use crate::config::metrics::PX_PER_PT;
use crate::fonts::{font_id_for, parse_hex_color, LoadedFonts, CROP_MARK_BLUE, HANCOM_BLUE};
use crate::pagination::BlockSlice;
use crate::state::DocumentTab;
use crate::text_engine::{layout_hangul_galley, paint_inline_para_mark, HangulLayoutSpec};

use super::editing::{
    apply_live_autocorrect, apply_overtype_edit, make_text_format, set_block_sel,
    CanvasDeferredActions, CanvasInputFlags,
};
use super::para_frag::draw_para_fragment;

pub(super) struct ParaRenderCfg<'a> {
    pub active_tab_id: usize,
    pub idx: usize,
    pub slice: &'a BlockSlice,
    pub block_count: usize,
    pub this_col_w: f32,
    pub zoom: f32,
    pub ro: bool,
    pub show_para_marks: bool,
    pub insert_mode: bool,
    pub auto_correct_enabled: bool,
    pub format_painter_armed: bool,
    pub list_prefix: &'a str,
    pub footnote_num: Option<usize>,
    pub rev_view: RevisionViewMode,
    pub para_revs: &'a [(String, String, Option<bool>)],
    pub loaded_fonts: &'a LoadedFonts,
    pub keys: CanvasInputFlags,
}

pub(super) fn draw_paragraph_block(
    ui: &mut egui::Ui,
    tab: &mut DocumentTab,
    cfg: &ParaRenderCfg<'_>,
    deferred: &mut CanvasDeferredActions,
) {
    let (is_first_frag, frag_range) = match *cfg.slice {
        BlockSlice::ParaLines { line_start, line_end, .. } => (line_start == 0, Some((line_start, line_end))),
        _ => (true, None),
    };
    let tab_ro = cfg.ro || !is_first_frag;
    let idx = cfg.idx;
    let zoom = cfg.zoom;
    let this_col_w = cfg.this_col_w;

    let at_start_caret = tab.text_selection == Some((idx, 0, 0));
    if !tab_ro && at_start_caret && cfg.keys.backspace_pressed && idx > 0 {
        deferred.merge_with_prev = Some(idx);
    }
    let prev_caret = tab.text_selection.filter(|(b, _, _)| *b == idx).map(|(_, a, _)| a);

    let (
        sb_pt, sa_pt, primary, para_align, is_quote, base_indent_pt, first_indent_pt,
        right_indent_pt, runs_snapshot, ls_pct, ls_kind, tab_stops_snap, prev_plain,
        p_border_hex, p_bg_hex, has_memo, hyperlink, hyperlink_label,
    ) = {
        let Block::Paragraph(para) = &tab.doc.blocks[idx] else {
            return;
        };
        (
            para.space_before_pt,
            para.space_after_pt,
            para.primary_style(),
            para.alignment,
            para.heading == HeadingLevel::Quote,
            para.effective_left_indent_pt(),
            para.first_line_indent_pt,
            para.right_indent_pt,
            para.runs.clone(),
            para.line_spacing_pct,
            para.line_spacing_kind,
            para.tab_stops.clone(),
            para.plain_text(),
            para.border_color.clone(),
            para.bg_color.clone(),
            para.memo.clone(),
            para.hyperlink.clone(),
            para.hyperlink_label.clone(),
        )
    };

    let sb_px = if is_first_frag && sb_pt > 0.0 { sb_pt * PX_PER_PT * zoom } else { 0.0 };
    if sb_px > 0.0 { ui.add_space(sb_px); }

    let primary_font_px = (primary.font_size_pt * PX_PER_PT * zoom).clamp(8.0, 72.0);
    let primary_color = parse_hex_color(&primary.text_color);
    let primary_font_id = font_id_for(&primary, primary_font_px, cfg.loaded_fonts);
    let base_indent_px = base_indent_pt * PX_PER_PT * zoom;
    let quote_pad = if is_quote { 14.0 * zoom } else { 0.0 };
    let list_pad = if !cfg.list_prefix.is_empty() { 22.0 * zoom } else { 0.0 };
    let detach_free = matches!(para_align, Alignment::Center | Alignment::Right);
    let left_gutter_px = if detach_free { base_indent_px } else { base_indent_px + quote_pad + list_pad };
    let first_line_indent_px = first_indent_pt * PX_PER_PT * zoom
        + if detach_free { quote_pad + list_pad } else { 0.0 };
    let right_indent_px = right_indent_pt.max(0.0) * PX_PER_PT * zoom;
    let edit_w = (this_col_w - left_gutter_px).max(80.0);
    let px_per_pt = PX_PER_PT * zoom;
    let loaded_fonts = cfg.loaded_fonts;
    let mut layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
        let target_w = if wrap_width.is_finite() && wrap_width > 20.0 { wrap_width.min(edit_w) } else { edit_w };
        let mut job = egui::text::LayoutJob::default();
        let mut ratios = Vec::new();
        let def_fmt = make_text_format(&primary, ls_pct, ls_kind, zoom, loaded_fonts);
        let default_line_h = def_fmt.line_height.unwrap_or(18.0);

        if runs_snapshot.len() <= 1 {
            let st = runs_snapshot.first().map(|r| &r.style).unwrap_or(&primary);
            job.append(string, 0.0, make_text_format(st, ls_pct, ls_kind, zoom, loaded_fonts));
            ratios.push((st.char_ratio as f32 / 100.0).clamp(0.5, 2.0));
        } else {
            let (mut byte_pos, total_bytes) = (0usize, string.len());
            for (r_i, run) in runs_snapshot.iter().enumerate() {
                if byte_pos >= total_bytes { break; }
                let end = if r_i + 1 == runs_snapshot.len() {
                    total_bytes
                } else {
                    let mut cand = (byte_pos + run.text.len()).min(total_bytes);
                    while cand < total_bytes && !string.is_char_boundary(cand) { cand += 1; }
                    cand
                };
                if end > byte_pos {
                    job.append(&string[byte_pos..end], 0.0, make_text_format(&run.style, ls_pct, ls_kind, zoom, loaded_fonts));
                    ratios.push((run.style.char_ratio as f32 / 100.0).clamp(0.5, 2.0));
                    byte_pos = end;
                }
            }
            if byte_pos < total_bytes {
                let st = runs_snapshot.last().map(|r| &r.style).unwrap_or(&primary);
                job.append(&string[byte_pos..], 0.0, make_text_format(st, ls_pct, ls_kind, zoom, loaded_fonts));
                ratios.push((st.char_ratio as f32 / 100.0).clamp(0.5, 2.0));
            }
        }
        let spec = HangulLayoutSpec {
            align: para_align,
            max_w: target_w,
            first_line_indent_px,
            right_indent_px,
            default_line_h,
            section_ratios: &ratios,
            tab_stops: &tab_stops_snap,
            px_per_pt,
        };
        ui.fonts(|f| layout_hangul_galley(f, job, &spec))
    };

    let orig_override = (cfg.rev_view == RevisionViewMode::Original).then(|| {
        cfg.para_revs.iter().find(|(_, _, acc)| acc.is_none()).map(|(b, _, _)| b.clone())
    }).flatten();
    let mut text = orig_override.clone().unwrap_or_else(|| prev_plain.clone());
    let p_border = p_border_hex.as_deref().map(parse_hex_color);
    let p_bg = p_bg_hex.as_deref().map(parse_hex_color);
    let para_frame = egui::Frame::new()
        .fill(p_bg.unwrap_or(egui::Color32::TRANSPARENT))
        .stroke(p_border.map(|c| egui::Stroke::new(1.0_f32, c)).unwrap_or(egui::Stroke::NONE))
        .inner_margin(if p_border.is_some() || p_bg.is_some() { egui::Margin::symmetric(5, 3) } else { egui::Margin::ZERO });

    let extra_sp = (sb_pt.max(0.0) + sa_pt.max(0.0)) * px_per_pt;
    let mut is_last_frag = true;

    para_frame.show(ui, |ui| {
        ui.horizontal_top(|ui| {
            if left_gutter_px > 0.0 {
                ui.add_space(left_gutter_px);
            }
            if let Some((ls, le)) = frag_range {
                let mut frag_layouter = |u: &egui::Ui, s: &str, ww: f32| layouter(u, s, ww);
                is_last_frag = draw_para_fragment(
                    ui, tab, cfg, deferred, &mut text, &prev_plain, orig_override.is_some(),
                    tab_ro, edit_w, extra_sp, &primary_font_id, primary_color, ls, le, &mut frag_layouter,
                );
            } else {
            let edit = egui::TextEdit::multiline(&mut text)
                .id_source(("yachae_para", cfg.active_tab_id, idx))
                .layouter(&mut layouter)
                .margin(egui::Margin::ZERO)
                .horizontal_align(egui::Align::LEFT)
                .frame(false)
                .interactive(!tab_ro && orig_override.is_none())
                .desired_rows(1)
                .desired_width(edit_w)
                .hint_text(if cfg.block_count == 1 && idx == 0 { "내용을 입력하세요..." } else { "" });
            let mut output = edit.show(ui);
            let total_l = output.galley.rows.len().max(1);
            let row_h = (output.galley.rect.height() / total_l as f32).max(12.0);
            deferred.para_metrics.push((idx, (total_l, row_h, extra_sp)));

            if let Some(first_row) = output.galley.rows.first() {
                let gp = output.galley_pos;
                if !cfg.list_prefix.is_empty() {
                    ui.painter().text(
                        egui::pos2(gp.x + first_row.rect.min.x - 4.0 * zoom, gp.y + first_row.rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        cfg.list_prefix.trim_end(),
                        primary_font_id.clone(),
                        primary_color,
                    );
                }
                if is_quote {
                    let min_rx = output.galley.rows.iter().map(|r| r.rect.min.x).fold(first_row.rect.min.x, f32::min);
                    let qx = gp.x + min_rx - list_pad - 7.0 * zoom;
                    ui.painter().line_segment(
                        [egui::pos2(qx, gp.y + 1.0), egui::pos2(qx, gp.y + output.galley.rect.height() - 1.0)],
                        egui::Stroke::new(2.4_f32, HANCOM_BLUE),
                    );
                }
            }

            if let Some((target_idx, caret_pos)) = tab.pending_para_focus {
                if target_idx == idx {
                    output.response.request_focus();
                    let c = egui::text::CCursor::new(caret_pos);
                    output.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(c)));
                    output.state.clone().store(ui.ctx(), output.response.id);
                    tab.pending_para_focus = None;
                    tab.text_selection = Some((idx, caret_pos, caret_pos));
                }
            }

            if output.response.clicked() && cfg.keys.shift_held {
                set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, true);
                if cfg.format_painter_armed { deferred.apply_format_painter = true; }
            } else if output.response.gained_focus() || output.response.clicked() || output.response.secondary_clicked() {
                if !cfg.keys.shift_held {
                    set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, false);
                }
                if output.response.clicked() && cfg.format_painter_armed { deferred.apply_format_painter = true; }
            }

            if output.response.has_focus() {
                if let Some(range) = output.cursor_range {
                    let (a, b) = (range.primary.ccursor.index, range.secondary.ccursor.index);
                    tab.text_selection = Some((idx, a.min(b), a.max(b)));
                    let (rrow, rcol, total_rows) = (range.primary.rcursor.row, range.primary.rcursor.column, output.galley.rows.len().max(1));
                    if cfg.keys.arrow_up && rrow == 0 && prev_caret == Some(a) && idx > 0 {
                        deferred.nav_para = Some((idx - 1, rcol));
                    } else if cfg.keys.arrow_down && rrow + 1 >= total_rows && prev_caret == Some(a) && idx + 1 < cfg.block_count {
                        deferred.nav_para = Some((idx + 1, rcol));
                    }
                }
                if cfg.keys.ctrl_up && idx > 0 { deferred.nav_para = Some((idx - 1, 0)); }
                else if cfg.keys.ctrl_down && idx + 1 < cfg.block_count { deferred.nav_para = Some((idx + 1, 0)); }
            }

            if output.response.changed() && orig_override.is_none() {
                if !tab_ro && cfg.keys.enter_no_shift && output.response.has_focus() {
                    let caret_after = output.cursor_range.map(|r| r.primary.ccursor.index).unwrap_or_else(|| text.chars().count());
                    let mut chars: Vec<char> = text.chars().collect();
                    let split_pos = if caret_after > 0 && chars.get(caret_after - 1) == Some(&'\n') {
                        chars.remove(caret_after - 1);
                        caret_after - 1
                    } else { caret_after };
                    let cleaned: String = chars.into_iter().collect();
                    if let Some(Block::Paragraph(para)) = tab.doc.blocks.get_mut(idx) {
                        para.update_text_preserving_runs(&cleaned);
                    }
                    tab.pending_char_style = None;
                    deferred.split_para = Some((idx, split_pos));
                } else {
                    let mut caret_opt = output.cursor_range.map(|r| r.primary.ccursor.index);
                    let mut adjusted = false;
                    if !cfg.insert_mode && output.response.has_focus() {
                        adjusted |= apply_overtype_edit(&prev_plain, &mut text, caret_opt);
                    }
                    if cfg.auto_correct_enabled && output.response.has_focus() {
                        adjusted |= apply_live_autocorrect(&mut text, &mut caret_opt);
                    }
                    if adjusted {
                        if let Some(new_c) = caret_opt {
                            let c = egui::text::CCursor::new(new_c);
                            output.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(c)));
                            output.state.store(ui.ctx(), output.response.id);
                            tab.text_selection = Some((idx, new_c, new_c));
                        }
                    }
                    deferred.typing_undo_before = Some((idx, prev_plain.clone()));
                    let (old_chars, new_chars) = (prev_plain.chars().count(), text.chars().count());
                    if let Some(Block::Paragraph(para)) = tab.doc.blocks.get_mut(idx) {
                        para.update_text_preserving_runs(&text);
                        if let Some((pb, pa, ref mut pst)) = tab.pending_char_style.clone() {
                            if pb == idx && new_chars > old_chars && caret_opt.unwrap_or(0) > pa {
                                let new_end = caret_opt.unwrap_or(pa);
                                let st_apply = pst.clone();
                                para.apply_style_to_char_range(pa, new_end, |s| *s = st_apply.clone());
                                tab.pending_char_style = Some((idx, new_end, st_apply));
                            } else if new_chars < old_chars {
                                tab.pending_char_style = None;
                            }
                        }
                    }
                    tab.dirty = true;
                }
            }

            if cfg.show_para_marks {
                paint_inline_para_mark(ui.painter(), output.galley_pos, &output.galley, edit_w, CROP_MARK_BLUE);
            }
            if let Some(fn_num) = cfg.footnote_num {
                if let Some(last_row) = output.galley.rows.last() {
                    let gp = output.galley_pos;
                    let mx = gp.x + (last_row.rect.right() + if cfg.show_para_marks { 14.0 } else { 3.0 }).min(edit_w + 18.0);
                    let my = gp.y + last_row.rect.min.y + 3.0 * zoom;
                    ui.painter().text(egui::pos2(mx, my), egui::Align2::LEFT_TOP, format!("{fn_num})"), egui::FontId::proportional((9.0 * zoom).clamp(8.0, 14.0)), HANCOM_BLUE);
                }
            }
            }
        });
    });

    if is_last_frag && cfg.rev_view == RevisionViewMode::AllMarkup {
        for (before, after, acc) in cfg.para_revs {
            if acc.is_none() {
                ui.label(
                    egui::RichText::new(format!("[변경 추적] {}  ->  \"{after}\"", if before.is_empty() { "(신규)".into() } else { format!("이전: {before}") }))
                        .size(9.5)
                        .color(egui::Color32::from_rgb(185, 28, 28)),
                );
            }
        }
    }

    if is_last_frag && (has_memo.is_some() || hyperlink.is_some()) {
        ui.horizontal_wrapped(|ui| {
            if let Some(m) = &has_memo {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(254, 249, 195))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(234, 179, 8)))
                    .inner_margin(egui::Margin::symmetric(6, 2))
                    .show(ui, |ui| { ui.label(egui::RichText::new(format!("[메모] {m}")).size(10.5)); });
            }
            if let Some(link) = &hyperlink {
                let disp = hyperlink_label.as_deref().filter(|s| !s.is_empty()).unwrap_or(link.as_str());
                if ui.add(egui::Button::new(egui::RichText::new(disp).size(10.5).underline().color(HANCOM_BLUE)).frame(false))
                    .on_hover_text(format!("Ctrl+클릭 또는 클릭하여 열기: {link}"))
                    .clicked()
                {
                    deferred.open_url_target = Some(link.clone());
                }
            }
        });
    }

    if is_last_frag && sa_pt > 0.0 {
        ui.add_space(sa_pt * px_per_pt);
    }
}
