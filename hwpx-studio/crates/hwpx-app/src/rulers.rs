use eframe::egui;
use hwpx_core::{TabAlign, TabLeader, TabStop};

use crate::fonts::SkinPalette;
pub use crate::rulers_tabs::{HorizontalRulerDelta, TabStopKind};
use crate::rulers_tabs::{draw_ruler_ticks, paint_tab_stop_icon};

#[allow(clippy::too_many_arguments)]
pub fn draw_horizontal_ruler(
    ui: &mut egui::Ui,
    paper_offset_x: f32,
    paper_w: f32,
    margin_l: f32,
    margin_r: f32,
    page_w_mm: f32,
    px_per_mm: f32,
    in_cm: bool,
    pal: &SkinPalette,
    editable: bool,
    tab_stop: &mut TabStopKind,
    para_indent_level: u8,
    para_first_line_pt: f32,
    para_right_indent_pt: f32,
    para_tab_stops: &[TabStop],
) -> HorizontalRulerDelta {
    let ruler_h = 22.0;
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), ruler_h),
        egui::Sense::hover(),
    );
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, pal.ruler_bg);
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        egui::Stroke::new(1.0_f32, pal.hairline),
    );

    // Top-left Tab-Stop Selector (vector-painted Left / Center / Right / Decimal)
    let tab_box = egui::Rect::from_min_size(rect.min, egui::vec2(22.0, ruler_h));
    painter.rect_filled(tab_box, 0.0, pal.ruler_active);
    painter.rect_stroke(tab_box, 0.0, egui::Stroke::new(1.0_f32, pal.hairline), egui::StrokeKind::Inside);
    paint_tab_stop_icon(painter, tab_box, *tab_stop, pal.text_primary);
    let tab_resp = ui
        .interact(tab_box, ui.id().with("ruler_tab_stop"), egui::Sense::click())
        .on_hover_text(format!("탭 종류: {} (클릭하여 전환)", tab_stop.label()));
    if tab_resp.clicked() {
        *tab_stop = tab_stop.next();
    }

    let paper_min_x = rect.min.x + paper_offset_x;
    let paper_max_x = paper_min_x + paper_w;
    let content_min_x = paper_min_x + margin_l;
    let content_max_x = (paper_max_x - margin_r).max(content_min_x + 40.0);

    let ruler_strip = egui::Rect::from_min_max(
        egui::pos2(paper_min_x, rect.min.y + 3.0),
        egui::pos2(paper_max_x, rect.max.y - 3.0),
    );
    painter.rect_filled(ruler_strip, 0.0, pal.ruler_margin);
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(content_min_x, rect.min.y + 3.0),
            egui::pos2(content_max_x, rect.max.y - 3.0),
        ),
        0.0,
        pal.ruler_active,
    );
    painter.rect_stroke(ruler_strip, 0.0, egui::Stroke::new(1.0_f32, pal.hairline), egui::StrokeKind::Inside);

    let scale = paper_w / page_w_mm.max(1.0);
    draw_ruler_ticks(painter, content_min_x, paper_min_x, -1.0, (margin_l / scale).floor() as i32, scale, 2, false, rect, in_cm, pal.text_muted);
    let content_mm = ((content_max_x - content_min_x) / scale).round() as i32;
    draw_ruler_ticks(painter, content_min_x, content_max_x, 1.0, content_mm, scale, 0, false, rect, in_cm, pal.text_muted);
    draw_ruler_ticks(painter, content_max_x, paper_max_x, 1.0, (margin_r / scale).floor() as i32, scale, 2, false, rect, in_cm, pal.text_muted);

    let mut delta = HorizontalRulerDelta::default();
    let px_per_pt = px_per_mm * (25.4 / 72.0);
    let _ = TabLeader::None;

    // Interactive Custom Tab Stops on Horizontal Ruler (click empty ruler to add, drag to move, right-click to remove)
    let active_band = egui::Rect::from_min_max(egui::pos2(content_min_x + 4.0, rect.min.y + 3.0), egui::pos2(content_max_x - 4.0, rect.max.y - 3.0));
    if editable {
        let band_resp = ui.interact(active_band, ui.id().with("h_ruler_tab_bar"), egui::Sense::click()).on_hover_text("클릭: 탭 위치 추가 | 기존 탭 마커 우클릭: 제거");
        if band_resp.clicked() {
            if let Some(pos) = band_resp.interact_pointer_pos() {
                let pt = ((pos.x - content_min_x) / px_per_pt.max(0.1)).round().max(4.0);
                delta.add_tab_pt = Some((pt, tab_stop.to_tab_align()));
            }
        }
    }
    for (ti, ts) in para_tab_stops.iter().enumerate() {
        let tx = (content_min_x + ts.pos_pt * px_per_pt).clamp(content_min_x + 2.0, content_max_x - 2.0);
        let mark_r = egui::Rect::from_center_size(egui::pos2(tx, rect.max.y - 7.5), egui::vec2(10.0, 12.0));
        let kind = match ts.align {
            TabAlign::Left => TabStopKind::Left,
            TabAlign::Center => TabStopKind::Center,
            TabAlign::Right => TabStopKind::Right,
            TabAlign::Decimal => TabStopKind::Decimal,
        };
        paint_tab_stop_icon(painter, mark_r, kind, pal.accent);
        if editable {
            let tr = ui.interact(mark_r, ui.id().with(("ruler_ts", ti)), egui::Sense::click_and_drag())
                .on_hover_text(format!("{} {:.1}pt (드래그: 이동, 우클릭: 삭제)", kind.label(), ts.pos_pt));
            if tr.dragged() {
                let new_pt = (ts.pos_pt + tr.drag_delta().x / px_per_pt.max(0.1)).clamp(4.0, (content_max_x - content_min_x) / px_per_pt.max(0.1));
                delta.move_tab = Some((ti, new_pt));
            } else if tr.secondary_clicked() {
                delta.remove_tab_idx = Some(ti);
            }
        }
    }

    // Draggable Page Margin Boundaries (at content_min_x and content_max_x)
    let left_margin_zone = egui::Rect::from_center_size(egui::pos2(content_min_x, rect.center().y), egui::vec2(6.0, ruler_h));
    let right_margin_zone = egui::Rect::from_center_size(egui::pos2(content_max_x, rect.center().y), egui::vec2(6.0, ruler_h));
    if editable {
        let rl = ui.interact(left_margin_zone, ui.id().with("h_margin_l"), egui::Sense::drag()).on_hover_text("왼쪽 용지 여백 조절");
        if rl.dragged() {
            delta.margin_l_mm = rl.drag_delta().x / px_per_mm;
        }
        if rl.hovered() || rl.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        let rr = ui.interact(right_margin_zone, ui.id().with("h_margin_r"), egui::Sense::drag()).on_hover_text("오른쪽 용지 여백 조절");
        if rr.dragged() {
            delta.margin_r_mm = -rr.drag_delta().x / px_per_mm;
        }
        if rr.hovered() || rr.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
    }

    // 3 Draggable Paragraph Indent Triangles (첫 줄 / 왼쪽 / 오른쪽)
    let left_indent_px = (para_indent_level as f32) * 20.0 * px_per_pt;
    let first_x = (content_min_x + left_indent_px + para_first_line_pt * px_per_pt).clamp(content_min_x - 20.0, content_max_x - 16.0);
    let left_x = (content_min_x + left_indent_px).clamp(content_min_x, content_max_x - 16.0);
    let right_x = (content_max_x - para_right_indent_pt * px_per_pt).clamp(content_min_x + 16.0, content_max_x);

    let first_tri = egui::Rect::from_center_size(egui::pos2(first_x, rect.min.y + 6.5), egui::vec2(10.0, 9.0));
    let left_tri = egui::Rect::from_center_size(egui::pos2(left_x, rect.max.y - 6.0), egui::vec2(10.0, 9.0));
    let right_tri = egui::Rect::from_center_size(egui::pos2(right_x, rect.max.y - 6.0), egui::vec2(10.0, 9.0));

    if editable {
        let rf = ui.interact(first_tri, ui.id().with("h_indent_first"), egui::Sense::drag()).on_hover_text("첫 줄 들여쓰기 / 내어쓰기");
        if rf.dragged() {
            delta.first_line_pt = rf.drag_delta().x / px_per_pt.max(0.1);
        }
        let rli = ui.interact(left_tri, ui.id().with("h_indent_left"), egui::Sense::drag()).on_hover_text("문단 왼쪽 여백 (들여쓰기 단계)");
        if rli.dragged() {
            if rli.drag_delta().x > 4.0 {
                delta.left_indent_delta = 1;
            } else if rli.drag_delta().x < -4.0 {
                delta.left_indent_delta = -1;
            }
        }
        let rri = ui.interact(right_tri, ui.id().with("h_indent_right"), egui::Sense::drag()).on_hover_text("문단 오른쪽 여백");
        if rri.dragged() {
            delta.right_indent_pt = -rri.drag_delta().x / px_per_pt.max(0.1);
        }
    }

    let tri_fill = if pal.is_dark { pal.text_muted } else { egui::Color32::WHITE };
    let tri_stroke = egui::Stroke::new(1.0_f32, pal.text_muted);
    // Authentic HWP 2018 crisp white-filled / gray-outlined indent triangles
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(first_x - 4.0, rect.min.y + 2.0),
            egui::pos2(first_x + 4.0, rect.min.y + 2.0),
            egui::pos2(first_x, rect.min.y + 8.5),
        ],
        tri_fill,
        tri_stroke,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(left_x, rect.max.y - 9.5),
            egui::pos2(left_x - 4.0, rect.max.y - 2.5),
            egui::pos2(left_x + 4.0, rect.max.y - 2.5),
        ],
        tri_fill,
        tri_stroke,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(right_x, rect.max.y - 9.5),
            egui::pos2(right_x - 4.0, rect.max.y - 2.5),
            egui::pos2(right_x + 4.0, rect.max.y - 2.5),
        ],
        tri_fill,
        tri_stroke,
    ));

    delta
}

#[allow(clippy::too_many_arguments)]
pub fn draw_vertical_ruler(
    ui: &mut egui::Ui,
    paper_h: f32,
    margin_t: f32,
    margin_b: f32,
    page_h_mm: f32,
    px_per_mm: f32,
    in_cm: bool,
    pal: &SkinPalette,
    editable: bool,
    page_idx: usize,
) -> (f32, f32) {
    let ruler_w = 22.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ruler_w, paper_h), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, pal.ruler_bg);
    painter.line_segment([rect.right_top(), rect.right_bottom()], egui::Stroke::new(1.0_f32, pal.hairline));

    let content_min_y = rect.min.y + margin_t;
    let content_max_y = (rect.max.y - margin_b).max(content_min_y + 60.0);

    painter.rect_filled(
        egui::Rect::from_min_max(egui::pos2(rect.min.x + 3.0, rect.min.y), egui::pos2(rect.max.x - 3.0, rect.max.y)),
        0.0,
        pal.ruler_margin,
    );
    painter.rect_filled(
        egui::Rect::from_min_max(egui::pos2(rect.min.x + 3.0, content_min_y), egui::pos2(rect.max.x - 3.0, content_max_y)),
        0.0,
        pal.ruler_active,
    );

    let scale = paper_h / page_h_mm.max(1.0);
    let tick_stroke = egui::Stroke::new(1.0_f32, pal.text_muted);

    // Top margin ticks + cm/mm numbers matching HWP 2018 vertical ruler
    let top_mm = (margin_t / scale).floor() as i32;
    let mut mm = 10;
    while mm <= top_mm {
        let y = content_min_y - mm as f32 * scale;
        if y >= rect.min.y {
            painter.line_segment([egui::pos2(rect.max.x - 7.0, y), egui::pos2(rect.max.x - 3.0, y)], tick_stroke);
            let lbl = if in_cm { format!("{}", mm / 10) } else { format!("{mm}") };
            painter.text(egui::pos2(rect.min.x + 8.0, y), egui::Align2::CENTER_CENTER, lbl, egui::FontId::proportional(8.8), pal.text_muted);
        }
        mm += 10;
    }

    // Active body ticks (every 10mm cm label on ALL pages)
    let content_mm = ((content_max_y - content_min_y) / scale).round() as i32;
    mm = 0;
    while mm <= content_mm {
        let y = content_min_y + mm as f32 * scale;
        if mm % 10 == 0 {
            painter.line_segment([egui::pos2(rect.max.x - 8.0, y), egui::pos2(rect.max.x - 3.0, y)], tick_stroke);
            if mm > 0 {
                let lbl = if in_cm { format!("{}", mm / 10) } else { format!("{mm}") };
                painter.text(egui::pos2(rect.min.x + 8.0, y), egui::Align2::CENTER_CENTER, lbl, egui::FontId::proportional(9.0), pal.text_muted);
            }
        }
        mm += 5;
    }

    let top_handle = egui::Rect::from_center_size(egui::pos2(rect.max.x - 6.0, content_min_y), egui::vec2(12.0, 10.0));
    let bot_handle = egui::Rect::from_center_size(egui::pos2(rect.max.x - 6.0, content_max_y), egui::vec2(12.0, 10.0));
    let mut delta_t_mm = 0.0;
    let mut delta_b_mm = 0.0;

    if editable {
        let rt = ui.interact(top_handle, ui.id().with(("v_margin_t", page_idx)), egui::Sense::drag()).on_hover_text("위쪽 여백 조절");
        if rt.dragged() {
            delta_t_mm = rt.drag_delta().y / px_per_mm;
        }
        if rt.hovered() || rt.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        let rb = ui.interact(bot_handle, ui.id().with(("v_margin_b", page_idx)), egui::Sense::drag()).on_hover_text("아래쪽 여백 조절");
        if rb.dragged() {
            delta_b_mm = -rb.drag_delta().y / px_per_mm;
        }
        if rb.hovered() || rb.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
    }

    let v_fill = if pal.is_dark { pal.text_muted } else { egui::Color32::WHITE };
    painter.rect(top_handle.shrink(2.5), 1.0, v_fill, egui::Stroke::new(1.0_f32, pal.text_muted), egui::StrokeKind::Inside);
    painter.rect(bot_handle.shrink(2.5), 1.0, v_fill, egui::Stroke::new(1.0_f32, pal.text_muted), egui::StrokeKind::Inside);

    (delta_t_mm, delta_b_mm)
}
