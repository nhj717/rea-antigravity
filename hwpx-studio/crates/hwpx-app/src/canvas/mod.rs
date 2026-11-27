mod blocks;
mod editing;
mod objects;
mod page_chrome;
mod panels;
mod para_frag;
mod paragraph;

use eframe::egui;
use hwpx_core::{Block, ListKind};

use crate::config::metrics::PX_PER_MM;
use crate::fonts::{parse_hex_color, HANCOM_BLUE};
use crate::pagination::{
    column_width, page_of_block, paginate_document_with_metrics, BlockSlice, PageLayout,
};
use crate::state::YachaeApp;
use crate::status_bar::ViewMode;

pub use crate::status_bar::draw_status_bar;
pub use panels::{draw_left_outline_panel, draw_right_inspector};

use blocks::{draw_selection_and_context_menu, draw_table_entry};
use objects::{draw_image_entry, draw_shape_entry, draw_textbox_entry};
use editing::{ensure_image_textures, CanvasDeferredActions, CanvasInputFlags};
use page_chrome::{
    draw_left_vertical_ruler, paint_header_or_footer_bar, paint_page_footnotes,
    paint_page_overlays, sync_horizontal_ruler,
};
use paragraph::{draw_paragraph_block, ParaRenderCfg};

pub fn draw_editor_canvas(app: &mut YachaeApp, ctx: &egui::Context) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();
    let (zoom, show_rulers, show_v_ruler, ruler_in_cm) = (app.zoom, app.show_rulers, app.show_vertical_ruler, app.ruler_in_cm);
    let (show_crop_marks, show_para_marks, show_format_codes, show_grid) = (app.show_crop_marks, app.show_para_marks, app.show_format_codes, app.show_grid);
    let (insert_mode, auto_correct_enabled, loaded_fonts) = (app.insert_mode, app.auto_correct_enabled, app.loaded_fonts.clone());

    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(pal.desk_bg))
        .show(ctx, |ui| {
            let page = app.current().doc.page.clone();
            let page_w_mm = if page.landscape { page.height_mm } else { page.width_mm };
            let page_h_mm = if page.landscape { page.width_mm } else { page.height_mm };

            let is_two_page = app.view_mode == ViewMode::TwoPage;
            let zoom = if is_two_page { (zoom * 0.62).clamp(0.40, 0.85) } else { zoom };
            let px_per_mm = PX_PER_MM * zoom;
            let paper_w = match app.view_mode {
                ViewMode::Web => (ui.available_width() - 48.0).clamp(480.0, 1400.0),
                ViewMode::TwoPage => (page_w_mm * px_per_mm).clamp(240.0, 760.0),
                ViewMode::Page => (page_w_mm * px_per_mm).clamp(200.0, 4000.0),
            };
            let paper_h = (page_h_mm * px_per_mm).clamp(240.0, 5600.0);
            let ml = (page.margin_left_mm * px_per_mm).clamp(10.0, paper_w * 0.4);
            let mr = (page.margin_right_mm * px_per_mm).clamp(10.0, paper_w * 0.4);
            let mt = (page.margin_top_mm * px_per_mm).clamp(10.0, paper_h * 0.3);
            let mb = (page.margin_bottom_mm * px_per_mm).clamp(10.0, paper_h * 0.3);
            let has_header = !page.header_text.is_empty() || page.page_number_pos.is_top();
            let has_footer = !page.footer_text.is_empty() || page.page_number_pos.is_bottom();
            let mh_band = (page.header_mm * px_per_mm).max(if has_header { 18.0 * zoom } else { 0.0 });
            let mf_band = (page.footer_mm * px_per_mm).max(if has_footer { 18.0 * zoom } else { 0.0 });

            let v_ruler_w = if show_v_ruler && !is_two_page { 22.0 } else { 0.0 };
            let row_pages_w = if is_two_page { paper_w * 2.0 + 20.0 } else { paper_w };
            let left_pad = ((ui.available_width() - v_ruler_w - row_pages_w) * 0.5).max(16.0);

            if show_rulers {
                sync_horizontal_ruler(app, ui, v_ruler_w, left_pad, paper_w, ml, mr, page_w_mm, px_per_mm, ruler_in_cm, &pal, ro);
            }
            ensure_image_textures(app, ctx);

            let content_w = (paper_w - ml - mr).max(160.0);
            let page_body_h = (paper_h - mt - mh_band - mf_band - mb).max(120.0 * zoom);
            let col_gap = if page.columns >= 2 { (page.col_gap_mm * px_per_mm).max(12.0 * zoom) } else { 0.0 };
            let col_w = column_width(content_w, page.columns, col_gap);
            let layout_key = (col_w.round() as u32, (zoom * 100.0).round() as u32);
            if app.current().cached_layout_key != layout_key {
                let tab = app.current_mut();
                tab.cached_layout_key = layout_key;
                tab.block_heights.clear();
                tab.para_metrics.clear();
            }

            let pages: Vec<PageLayout> = paginate_document_with_metrics(
                &app.current().doc, &app.current().block_heights, &app.current().para_metrics,
                content_w, page_body_h, col_gap, zoom,
            );
            let total_pages = pages.len().max(1);
            let cur_page_num = page_of_block(&pages, app.current().selected_block);
            {
                let tab = app.current_mut();
                if tab.cached_page_count != total_pages || tab.cached_cur_page != cur_page_num {
                    tab.cached_page_count = total_pages;
                    tab.cached_cur_page = cur_page_num;
                    ctx.request_repaint();
                }
            }

            let format_painter_armed = app.format_painter_armed;
            let mut measured_heights: Vec<(usize, f32)> = Vec::new();
            let mut deferred = CanvasDeferredActions::default();
            let keys = CanvasInputFlags::capture(ui);

            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space(14.0);
                let (mut list_counter, mut prev_list_kind) = (0usize, ListKind::None);
                let per_row = if is_two_page { 2 } else { 1 };

                for (chunk_idx, page_chunk) in pages.chunks(per_row).enumerate() {
                    ui.horizontal_top(|ui| {
                        draw_left_vertical_ruler(
                            ui, show_v_ruler, is_two_page, paper_h, mt + mh_band, mb + mf_band,
                            page_h_mm, px_per_mm, ruler_in_cm, &pal, ro, chunk_idx,
                            &mut deferred.delta_t_mm, &mut deferred.delta_b_mm,
                        );
                        ui.add_space(left_pad);

                        for (sub_idx, page_layout) in page_chunk.iter().enumerate() {
                            let page_num = page.page_num_start.max(1) as usize + chunk_idx * per_row + sub_idx;
                            let page_num_pos = page.page_number_pos.resolve_side(page_num);
                            let page_num_label = page.page_num_format.format_num(page_num, page.page_num_dash);
                            if sub_idx > 0 { ui.add_space(20.0); }

                            let paper_fill = parse_hex_color(&page.paper_tint);
                            let paper_stroke = if page.page_border {
                                egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(71, 85, 105))
                            } else {
                                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(178, 182, 190))
                            };

                            let paper_resp = egui::Frame::new()
                                .fill(paper_fill)
                                .stroke(paper_stroke)
                                .shadow(egui::epaint::Shadow { offset: [0, 1], blur: 3, spread: 0, color: egui::Color32::from_black_alpha(18) })
                                .inner_margin(egui::Margin::ZERO)
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 0.0;
                                        ui.add_space(mt);
                                        ui.horizontal_top(|ui| {
                                            ui.spacing_mut().item_spacing.x = 0.0;
                                            ui.add_space(ml);
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing = egui::vec2(5.0, 0.0);
                                                ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(20, 24, 31));
                                                ui.visuals_mut().extreme_bg_color = paper_fill;
                                                ui.set_min_width(content_w);
                                                ui.set_max_width(content_w);

                                                if has_header {
                                                    paint_header_or_footer_bar(ui, content_w, mh_band, zoom, &page.header_text, page_num_pos, &page_num_label, true);
                                                } else if mh_band > 0.0 {
                                                    ui.add_space(mh_band);
                                                }

                                                ui.vertical(|ui| {
                                                    ui.set_min_height(page_body_h);
                                                    let block_count = app.current().doc.blocks.len();
                                                    let cols_count = page_layout.slice_cols.len().max(1);
                                                    ui.horizontal_top(|ui| {
                                                        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                                                        for (c_idx, col_slices) in page_layout.slice_cols.iter().enumerate() {
                                                            if c_idx > 0 { ui.add_space(col_gap); }
                                                            let this_col_w = if cols_count == 1 { content_w } else { col_w };
                                                            ui.vertical(|ui| {
                                                                ui.spacing_mut().item_spacing = egui::vec2(5.0, 0.0);
                                                                ui.set_min_width(this_col_w);
                                                                ui.set_max_width(this_col_w);

                                                                for slice in col_slices {
                                                                    let idx = slice.block_idx();
                                                                    let is_full_slice = matches!(slice, BlockSlice::Full(_));
                                                                    let sel_range = app.current().selected_block_range();
                                                                    let is_selected = app.current().selected_block == idx;
                                                                    let in_block_sel = sel_range.contains(&idx);
                                                                    let multi_sel_active = *sel_range.start() < *sel_range.end();
                                                                    let is_para = matches!(&app.current().doc.blocks[idx], Block::Paragraph(_));
                                                                    let list_prefix = match &app.current().doc.blocks[idx] {
                                                                        Block::Paragraph(p) => {
                                                                            list_counter = if p.list_kind != ListKind::None && p.list_kind == prev_list_kind { list_counter + 1 } else { 0 };
                                                                            prev_list_kind = p.list_kind;
                                                                            p.list_kind.marker(list_counter)
                                                                        }
                                                                        _ => { prev_list_kind = ListKind::None; list_counter = 0; String::new() }
                                                                    };
                                                                    let footnote_num = match &app.current().doc.blocks[idx] {
                                                                        Block::Paragraph(p) if p.footnote.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false) => {
                                                                            Some(app.current().doc.blocks[..=idx].iter().filter(|b| matches!(b, Block::Paragraph(pp) if pp.footnote.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false))).count().max(1))
                                                                        }
                                                                        _ => None,
                                                                    };
                                                                    let img_tex_id = match &app.current().doc.blocks[idx] {
                                                                        Block::Image(im) => app.image_textures.get(&im.id).map(|t| (t.id(), t.size_vec2())),
                                                                        _ => None,
                                                                    };
                                                                    let rev_view = app.current().revision_view_mode;
                                                                    let para_revs: Vec<(String, String, Option<bool>)> = app.current().doc.revisions.iter().filter(|r| r.block_idx == idx).map(|r| (r.before.clone(), r.after.clone(), r.accepted)).collect();
                                                                    let active_tab_id = app.active_tab;
                                                                    let has_clip = app.rich_clipboard.has_content() || app.clipboard_block.is_some();

                                                                    let block_resp = ui.vertical(|ui| {
                                                                        ui.spacing_mut().item_spacing.y = 0.0;
                                                                        let tab = app.current_mut();
                                                                        let tab_ro = ro || matches!(slice, BlockSlice::ParaLines { line_start, .. } if *line_start > 0);
                                                                        match &tab.doc.blocks[idx] {
                                                                            Block::Paragraph(_) => {
                                                                                let pcfg = ParaRenderCfg {
                                                                                    active_tab_id, idx, slice, block_count, this_col_w, zoom, ro,
                                                                                    show_para_marks, insert_mode, auto_correct_enabled, format_painter_armed,
                                                                                    list_prefix: &list_prefix, footnote_num, rev_view, para_revs: &para_revs,
                                                                                    loaded_fonts: &loaded_fonts, keys,
                                                                                };
                                                                                draw_paragraph_block(ui, tab, &pcfg, &mut deferred);
                                                                            }
                                                                            Block::Table(_) => draw_table_entry(ui, tab, active_tab_id, idx, slice, this_col_w, zoom, ro, show_format_codes, &loaded_fonts, keys, &mut deferred),
                                                                            Block::Image(_) => draw_image_entry(ui, tab, active_tab_id, idx, img_tex_id, this_col_w, px_per_mm, ro, is_selected, keys.shift_held, show_format_codes),
                                                                            Block::TextBox(_) => draw_textbox_entry(ui, tab, active_tab_id, idx, this_col_w, zoom, ro, keys.shift_held, show_format_codes, &loaded_fonts),
                                                                            Block::Shape(_) => draw_shape_entry(ui, tab, active_tab_id, idx, this_col_w, px_per_mm, zoom, tab_ro, is_selected, keys.shift_held, show_format_codes, &loaded_fonts, pal.text_muted),
                                                                            Block::HorizontalRule => { ui.add_space(4.0); ui.separator(); ui.add_space(4.0); }
                                                                            Block::PageBreak => {}
                                                                            Block::ColumnBreak if show_format_codes || is_selected => {
                                                                                ui.label(egui::RichText::new("── 단 나누기 ──").size(9.5).color(HANCOM_BLUE));
                                                                            }
                                                                            Block::ColumnBreak => {}
                                                                        }
                                                                    });
                                                                    if is_full_slice {
                                                                        measured_heights.push((idx, block_resp.response.rect.height()));
                                                                    }
                                                                    draw_selection_and_context_menu(
                                                                        ui, &block_resp.response, idx, block_count, ro, has_clip,
                                                                        is_selected, is_para, in_block_sel, multi_sel_active, app.skin, &mut deferred,
                                                                    );
                                                                }
                                                            });
                                                        }
                                                    });
                                                    paint_page_footnotes(ui, &app.current().doc.blocks, page_layout, content_w, zoom);
                                                });

                                                if has_footer {
                                                    paint_header_or_footer_bar(ui, content_w, mf_band, zoom, &page.footer_text, page_num_pos, &page_num_label, false);
                                                } else if mf_band > 0.0 {
                                                    ui.add_space(mf_band);
                                                }
                                            });
                                            ui.add_space(mr);
                                        });
                                        ui.add_space(mb);
                                    });
                                });

                            paint_page_overlays(
                                ui, paper_resp.response.rect, (ml, mr, mt + mh_band, mb + mf_band),
                                0.0, 0.0, col_w, col_gap, &page, show_grid, show_crop_marks, zoom,
                                page_num, total_pages, &pal,
                            );
                        }
                    });
                    ui.add_space(22.0);
                }
                ui.add_space(28.0);
            });

            let para_metrics_snap = std::mem::take(&mut deferred.para_metrics);
            {
                let tab = app.current_mut();
                let n_blocks = tab.doc.blocks.len();
                tab.block_heights.retain(|&k, _| k < n_blocks);
                tab.para_metrics.retain(|&k, _| k < n_blocks);
                let mut changed = false;
                for (b_idx, h) in measured_heights {
                    if h.is_finite() && h > 1.0 && tab.block_heights.get(&b_idx).map_or(true, |p| (p - h).abs() > 1.5) {
                        tab.block_heights.insert(b_idx, h);
                        changed = true;
                    }
                }
                for (b_idx, pm) in para_metrics_snap {
                    let prev = tab.para_metrics.get(&b_idx);
                    if prev.map_or(true, |&(pl, ph, _)| pl != pm.0 || (ph - pm.1).abs() > 0.5) {
                        tab.para_metrics.insert(b_idx, pm);
                        changed = true;
                    }
                }
                if changed { ctx.request_repaint(); }
            }
            deferred.apply(app);
        });
}
