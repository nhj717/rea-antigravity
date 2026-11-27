use eframe::egui;

pub fn draw_eight_handles_and_drag(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id_seed: impl std::hash::Hash,
    w_mm: &mut f32,
    mut h_mm: Option<&mut f32>,
    px_per_mm: f32,
    editable: bool,
    accent: egui::Color32,
) -> bool {
    let mut changed = false;
    let painter = ui.painter();
    painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0_f32, accent), egui::StrokeKind::Outside);

    let pts = [
        (rect.left_top(), -1.0_f32, -1.0_f32, egui::CursorIcon::ResizeNwSe, "nw"),
        (egui::pos2(rect.center().x, rect.min.y), 0.0, -1.0, egui::CursorIcon::ResizeVertical, "n"),
        (rect.right_top(), 1.0, -1.0, egui::CursorIcon::ResizeNeSw, "ne"),
        (egui::pos2(rect.max.x, rect.center().y), 1.0, 0.0, egui::CursorIcon::ResizeHorizontal, "e"),
        (rect.right_bottom(), 1.0, 1.0, egui::CursorIcon::ResizeNwSe, "se"),
        (egui::pos2(rect.center().x, rect.max.y), 0.0, 1.0, egui::CursorIcon::ResizeVertical, "s"),
        (rect.left_bottom(), -1.0, 1.0, egui::CursorIcon::ResizeNeSw, "sw"),
        (egui::pos2(rect.min.x, rect.center().y), -1.0, 0.0, egui::CursorIcon::ResizeHorizontal, "w"),
    ];

    for (pos, dx_sign, dy_sign, cursor, tag) in pts {
        let hrect = egui::Rect::from_center_size(pos, egui::vec2(7.0, 7.0));
        painter.rect(hrect, 0.5, egui::Color32::WHITE, egui::Stroke::new(1.2_f32, accent), egui::StrokeKind::Inside);
        if editable {
            let resp = ui.interact(hrect, ui.id().with((&id_seed, tag)), egui::Sense::drag())
                .on_hover_text("드래그하여 크기 조절");
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(cursor);
            }
            if resp.dragged() {
                let d = resp.drag_delta();
                let inv = 1.0 / px_per_mm.max(0.5);
                if dx_sign != 0.0 {
                    *w_mm = (*w_mm + d.x * dx_sign * inv).clamp(20.0, 170.0);
                    changed = true;
                }
                if dy_sign != 0.0 {
                    if let Some(ref mut hm) = h_mm {
                        **hm = (**hm + d.y * dy_sign * inv).clamp(12.0, 140.0);
                        changed = true;
                    }
                }
            }
        }
    }
    changed
}

pub fn open_external_url(url: &str) {
    crate::platform::open_external_url(url);
}
