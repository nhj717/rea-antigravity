use eframe::egui;
use hwpx_core::{Block, PageNumberPos, PageSettings, TabLeader, TabStop};

use crate::fonts::{SkinPalette, CROP_MARK_BLUE};
use crate::pagination::PageLayout;
use crate::rulers::{draw_horizontal_ruler, draw_vertical_ruler};
use crate::state::YachaeApp;

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_horizontal_ruler(
    app: &mut YachaeApp,
    ui: &mut egui::Ui,
    v_ruler_w: f32,
    left_pad: f32,
    paper_w: f32,
    margin_l_px: f32,
    margin_r_px: f32,
    page_w_mm: f32,
    px_per_mm: f32,
    ruler_in_cm: bool,
    pal: &SkinPalette,
    ro: bool,
) {
    let (p_ind, p_first, p_right, p_tabs) = match app.current().doc.blocks.get(app.current().selected_block) {
        Some(Block::Paragraph(p)) => (
            p.indent_level,
            p.first_line_indent_pt,
            p.right_indent_pt,
            p.tab_stops.clone(),
        ),
        _ => (0, 0.0, 0.0, Vec::new()),
    };
    let rdelta = draw_horizontal_ruler(
        ui,
        v_ruler_w + left_pad,
        paper_w,
        margin_l_px,
        margin_r_px,
        page_w_mm,
        px_per_mm,
        ruler_in_cm,
        pal,
        !ro,
        &mut app.tab_stop_kind,
        p_ind,
        p_first,
        p_right,
        &p_tabs,
    );
    if rdelta.margin_l_mm.abs() > 0.01 {
        let tab = app.current_mut();
        tab.doc.page.margin_left_mm = (tab.doc.page.margin_left_mm + rdelta.margin_l_mm).clamp(10.0, 70.0);
        tab.dirty = true;
    }
    if rdelta.margin_r_mm.abs() > 0.01 {
        let tab = app.current_mut();
        tab.doc.page.margin_right_mm = (tab.doc.page.margin_right_mm + rdelta.margin_r_mm).clamp(10.0, 70.0);
        tab.dirty = true;
    }
    let sel_b = app.current().selected_block;
    if rdelta.first_line_pt.abs() > 0.05
        || rdelta.left_indent_delta != 0
        || rdelta.right_indent_pt.abs() > 0.05
        || rdelta.add_tab_pt.is_some()
        || rdelta.move_tab.is_some()
        || rdelta.remove_tab_idx.is_some()
    {
        let tab = app.current_mut();
        if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel_b) {
            if rdelta.first_line_pt.abs() > 0.05 {
                p.first_line_indent_pt = (p.first_line_indent_pt + rdelta.first_line_pt).clamp(-40.0, 80.0);
            }
            if rdelta.left_indent_delta > 0 {
                p.indent_level = (p.indent_level + 1).min(5);
            } else if rdelta.left_indent_delta < 0 {
                p.indent_level = p.indent_level.saturating_sub(1);
            }
            if rdelta.right_indent_pt.abs() > 0.05 {
                p.right_indent_pt = (p.right_indent_pt + rdelta.right_indent_pt).clamp(0.0, 120.0);
            }
            if let Some((pos_pt, align)) = rdelta.add_tab_pt {
                if !p.tab_stops.iter().any(|t| (t.pos_pt - pos_pt).abs() < 4.0) {
                    p.tab_stops.push(TabStop {
                        pos_pt,
                        align,
                        leader: TabLeader::None,
                    });
                    p.tab_stops.sort_by(|a, b| a.pos_pt.total_cmp(&b.pos_pt));
                }
            }
            if let Some((ti, new_pt)) = rdelta.move_tab {
                if let Some(ts) = p.tab_stops.get_mut(ti) {
                    ts.pos_pt = new_pt;
                }
            }
            if let Some(ti) = rdelta.remove_tab_idx {
                if ti < p.tab_stops.len() {
                    p.tab_stops.remove(ti);
                }
            }
            tab.dirty = true;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_left_vertical_ruler(
    ui: &mut egui::Ui,
    show_v_ruler: bool,
    is_two_page: bool,
    paper_h: f32,
    margin_t_px: f32,
    margin_b_px: f32,
    page_h_mm: f32,
    px_per_mm: f32,
    ruler_in_cm: bool,
    pal: &SkinPalette,
    ro: bool,
    chunk_idx: usize,
    delta_t_mm: &mut f32,
    delta_b_mm: &mut f32,
) {
    if show_v_ruler && !is_two_page {
        let (dt, db) = draw_vertical_ruler(
            ui,
            paper_h,
            margin_t_px,
            margin_b_px,
            page_h_mm,
            px_per_mm,
            ruler_in_cm,
            pal,
            !ro,
            chunk_idx,
        );
        *delta_t_mm += dt;
        *delta_b_mm += db;
    }
}

pub(super) fn paint_header_or_footer_bar(
    ui: &mut egui::Ui,
    content_w: f32,
    band_h: f32,
    zoom: f32,
    text: &str,
    page_num_pos: PageNumberPos,
    page_num_label: &str,
    is_header: bool,
) {
    let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(content_w, band_h.max(16.0 * zoom)), egui::Sense::hover());
    let col = egui::Color32::from_rgb(100, 116, 139);
    let font = egui::FontId::proportional(10.5 * zoom);
    let y = if is_header { bar_rect.center().y } else { bar_rect.center().y };
    if !text.is_empty() {
        ui.painter().text(
            egui::pos2(bar_rect.min.x, y),
            egui::Align2::LEFT_CENTER,
            text,
            font.clone(),
            col,
        );
    }
    let show_num = if is_header {
        page_num_pos.is_top()
    } else {
        page_num_pos.is_bottom()
    };
    if show_num {
        let (pos, align) = match page_num_pos {
            PageNumberPos::TopLeft | PageNumberPos::BottomLeft => {
                (egui::pos2(bar_rect.min.x, y), egui::Align2::LEFT_CENTER)
            }
            PageNumberPos::TopRight | PageNumberPos::BottomRight => {
                (egui::pos2(bar_rect.max.x, y), egui::Align2::RIGHT_CENTER)
            }
            _ => (egui::pos2(bar_rect.center().x, y), egui::Align2::CENTER_CENTER),
        };
        ui.painter().text(pos, align, page_num_label, font, col);
    }
}

pub(super) fn paint_page_footnotes(
    ui: &mut egui::Ui,
    blocks: &[Block],
    page_layout: &PageLayout,
    content_w: f32,
    zoom: f32,
) {
    let mut page_footnotes: Vec<String> = Vec::new();
    for col_blocks in &page_layout.columns {
        for &b_idx in col_blocks {
            if let Some(Block::Paragraph(p)) = blocks.get(b_idx) {
                if let Some(fn_txt) = &p.footnote {
                    if !fn_txt.trim().is_empty() {
                        page_footnotes.push(fn_txt.clone());
                    }
                }
            }
        }
    }
    if !page_footnotes.is_empty() {
        ui.add_space(10.0);
        let (rule_rect, _) = ui.allocate_exact_size(
            egui::vec2((content_w * 0.33).max(80.0), 4.0),
            egui::Sense::hover(),
        );
        ui.painter().line_segment(
            [rule_rect.left_center(), rule_rect.right_center()],
            egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(100, 116, 139)),
        );
        for (fi, fn_txt) in page_footnotes.iter().enumerate() {
            ui.label(
                egui::RichText::new(format!("{}) {}", fi + 1, fn_txt))
                    .size(9.5 * zoom)
                    .color(egui::Color32::from_rgb(51, 65, 85)),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_page_overlays(
    ui: &egui::Ui,
    rect: egui::Rect,
    margins: (f32, f32, f32, f32),
    header_h: f32,
    footer_h: f32,
    col_w: f32,
    col_gap: f32,
    page: &PageSettings,
    show_grid: bool,
    show_crop_marks: bool,
    zoom: f32,
    page_num: usize,
    total_pages: usize,
    pal: &SkinPalette,
) {
    let (ml, mr, mt, mb) = margins;
    let painter = ui.painter();
    let inner_rect = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + ml, rect.min.y + mt),
        egui::pos2(rect.max.x - mr, rect.max.y - mb),
    );

    if show_grid {
        let step = 24.0 * zoom;
        let gstroke = egui::Stroke::new(
            0.5_f32,
            egui::Color32::from_rgba_unmultiplied(148, 163, 184, 70),
        );
        let mut x = inner_rect.min.x;
        while x < inner_rect.max.x {
            painter.line_segment(
                [egui::pos2(x, inner_rect.min.y), egui::pos2(x, inner_rect.max.y)],
                gstroke,
            );
            x += step;
        }
        let mut y = inner_rect.min.y;
        while y < inner_rect.max.y {
            painter.line_segment(
                [egui::pos2(inner_rect.min.x, y), egui::pos2(inner_rect.max.x, y)],
                gstroke,
            );
            y += step;
        }
    }

    if page.line_grid > 0 {
        let lines_n = page.line_grid.clamp(5, 60) as f32;
        let step_y = (inner_rect.height() / lines_n).max(12.0);
        let lg_stroke = egui::Stroke::new(
            0.5_f32,
            egui::Color32::from_rgba_unmultiplied(148, 163, 184, 55),
        );
        let mut gy = inner_rect.min.y + step_y;
        while gy < inner_rect.max.y {
            painter.line_segment(
                [egui::pos2(inner_rect.min.x, gy), egui::pos2(inner_rect.max.x, gy)],
                lg_stroke,
            );
            gy += step_y;
        }
    }

    if page.columns >= 2 && (page.col_divider_line || show_crop_marks) {
        let col_n = page.columns.clamp(1, 3) as usize;
        let guide_stroke = egui::Stroke::new(
            if page.col_divider_line { 1.0_f32 } else { 0.8_f32 },
            if page.col_divider_line {
                egui::Color32::from_rgb(148, 163, 184)
            } else {
                egui::Color32::from_rgba_unmultiplied(122, 168, 224, 150)
            },
        );
        let y_top = inner_rect.min.y + header_h;
        let y_bot = (inner_rect.max.y - footer_h).max(y_top);
        for c_i in 1..col_n {
            let gx = inner_rect.min.x + (c_i as f32) * col_w + (c_i as f32 - 0.5) * col_gap;
            painter.line_segment([egui::pos2(gx, y_top), egui::pos2(gx, y_bot)], guide_stroke);
        }
    }

    if show_crop_marks {
        let arm = 12.0;
        let stroke = egui::Stroke::new(1.0_f32, CROP_MARK_BLUE);
        for (corner, dx, dy) in [
            (inner_rect.left_top(), -arm, -arm),
            (inner_rect.right_top(), arm, -arm),
            (inner_rect.left_bottom(), -arm, arm),
            (inner_rect.right_bottom(), arm, arm),
        ] {
            painter.line_segment([egui::pos2(corner.x + dx, corner.y), corner], stroke);
            painter.line_segment([egui::pos2(corner.x, corner.y + dy), corner], stroke);
        }
    }

    if total_pages > 1 {
        painter.text(
            egui::pos2(rect.max.x + 12.0, rect.min.y + 12.0),
            egui::Align2::LEFT_CENTER,
            format!("{page_num}/{total_pages}쪽"),
            egui::FontId::proportional(10.5),
            pal.text_muted,
        );
    }
}
