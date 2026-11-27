use eframe::egui;
use hwpx_core::{Block, BlockAlign, ObjectWrap, ShapeKind};

use crate::canvas_objects::draw_eight_handles_and_drag;
use crate::fonts::{font_id_for, make_text_format as fonts_make_text_format, parse_hex_color, LoadedFonts, HANCOM_BLUE};
use crate::state::DocumentTab;
use crate::text_engine::layout_plain_galley;

use super::editing::set_block_sel;

fn aligned_pad_x(align: BlockAlign, col_w: f32, item_w: f32) -> f32 {
    match align {
        BlockAlign::Left => 0.0,
        BlockAlign::Center => ((col_w - item_w) * 0.5).max(0.0),
        BlockAlign::Right => (col_w - item_w).max(0.0),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_image_entry(
    ui: &mut egui::Ui,
    tab: &mut DocumentTab,
    active_tab_id: usize,
    idx: usize,
    img_tex_id: Option<(egui::TextureId, egui::Vec2)>,
    this_col_w: f32,
    px_per_mm: f32,
    ro: bool,
    is_selected: bool,
    shift_held: bool,
    show_format_codes: bool,
) {
    let Block::Image(img) = &mut tab.doc.blocks[idx] else {
        return;
    };
    if show_format_codes {
        ui.label(egui::RichText::new("[그림]").size(10.0).color(HANCOM_BLUE));
    }
    let target_w = (img.width_mm * px_per_mm).min(this_col_w - 8.0).max(40.0);
    let pad_x = aligned_pad_x(img.alignment, this_col_w, target_w);
    ui.horizontal(|ui| {
        if pad_x > 0.0 {
            ui.add_space(pad_x);
        }
        if let Some((tex_id, orig)) = img_tex_id {
            let aspect = if orig.x > 0.0 { orig.y / orig.x } else { 0.65 };
            let img_resp = ui.add(
                egui::Image::new(egui::load::SizedTexture::new(tex_id, egui::vec2(target_w, target_w * aspect)))
                    .sense(egui::Sense::click()),
            );
            if img_resp.clicked() {
                set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, shift_held);
            }
            if is_selected
                && draw_eight_handles_and_drag(
                    ui,
                    img_resp.rect,
                    ("img_res", active_tab_id, idx),
                    &mut img.width_mm,
                    None,
                    px_per_mm,
                    !ro,
                    HANCOM_BLUE,
                )
            {
                tab.dirty = true;
            }
        } else if ui.selectable_label(is_selected, format!("[그림: {}]", img.filename)).clicked() {
            set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, shift_held);
        }
    });
    ui.horizontal(|ui| {
        let cap_row_w = 340.0_f32.min(this_col_w);
        let cap_pad = aligned_pad_x(img.alignment, this_col_w, cap_row_w);
        if cap_pad > 0.0 {
            ui.add_space(cap_pad);
        }
        ui.label("캡션:");
        let rc = ui.add(
            egui::TextEdit::singleline(&mut img.caption)
                .interactive(!ro)
                .desired_width((this_col_w * 0.42).clamp(60.0, 180.0)),
        );
        if rc.clicked() || rc.gained_focus() {
            set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, false);
        }
        if rc.changed() {
            tab.dirty = true;
        }
        ui.label("너비:");
        if ui.add_enabled(!ro, egui::DragValue::new(&mut img.width_mm).range(25.0..=165.0).suffix(" mm")).changed() {
            tab.dirty = true;
        }
    });
    ui.add_space(6.0);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_textbox_entry(
    ui: &mut egui::Ui,
    tab: &mut DocumentTab,
    active_tab_id: usize,
    idx: usize,
    this_col_w: f32,
    zoom: f32,
    ro: bool,
    shift_held: bool,
    show_format_codes: bool,
    loaded_fonts: &LoadedFonts,
) {
    let Block::TextBox(tb) = &mut tab.doc.blocks[idx] else {
        return;
    };
    if show_format_codes {
        ui.label(egui::RichText::new("[글상자]").size(10.0).color(HANCOM_BLUE));
    }
    let border = parse_hex_color(&tb.border_color);
    let fill = parse_hex_color(&tb.fill_color);
    let title_font = font_id_for(&hwpx_core::CharStyle { bold: true, ..Default::default() }, 13.5 * zoom, loaded_fonts);
    let body_fmt = fonts_make_text_format(
        &tb.text_style,
        (tb.text_style.font_size_pt * 1.2 * zoom).clamp(9.0, 36.0),
        loaded_fonts,
        parse_hex_color(&tb.text_style.text_color),
    );
    let body_font = body_fmt.font_id.clone();
    let body_col = body_fmt.color;
    let tb_align = tb.alignment;
    let tb_inner_w = (this_col_w - 24.0).max(80.0);
    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.5_f32, border))
        .inner_margin(egui::Margin::same(10))
        .corner_radius(egui::CornerRadius::same(3))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(tb_inner_w);
                ui.set_max_width(tb_inner_w);
                let mut title_layouter = |ui: &egui::Ui, s: &str, ww: f32| {
                    let mw = if ww.is_finite() && ww > 20.0 { ww.min(tb_inner_w) } else { tb_inner_w };
                    layout_plain_galley(ui, s, title_font.clone(), border, tb_align, mw)
                };
                let mut body_layouter = |ui: &egui::Ui, s: &str, ww: f32| {
                    let mw = if ww.is_finite() && ww > 20.0 { ww.min(tb_inner_w) } else { tb_inner_w };
                    layout_plain_galley(ui, s, body_font.clone(), body_col, tb_align, mw)
                };
                let r1 = ui.add(
                    egui::TextEdit::singleline(&mut tb.title)
                        .id_source(("yachae_tb_t", active_tab_id, idx))
                        .layouter(&mut title_layouter)
                        .margin(egui::Margin::ZERO)
                        .frame(false)
                        .interactive(!ro)
                        .desired_width(tb_inner_w),
                );
                let r2 = ui.add(
                    egui::TextEdit::multiline(&mut tb.text)
                        .id_source(("yachae_tb_b", active_tab_id, idx))
                        .layouter(&mut body_layouter)
                        .margin(egui::Margin::ZERO)
                        .frame(false)
                        .interactive(!ro)
                        .desired_rows(2)
                        .desired_width(tb_inner_w),
                );
                if r1.gained_focus() || r2.gained_focus() || r1.clicked() || r2.clicked() {
                    set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, shift_held);
                }
                if r1.changed() || r2.changed() {
                    tab.dirty = true;
                }
            });
        });
    ui.add_space(8.0);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_shape_entry(
    ui: &mut egui::Ui,
    tab: &mut DocumentTab,
    active_tab_id: usize,
    idx: usize,
    this_col_w: f32,
    px_per_mm: f32,
    zoom: f32,
    tab_ro: bool,
    is_selected: bool,
    shift_held: bool,
    show_format_codes: bool,
    loaded_fonts: &LoadedFonts,
    pal_muted: egui::Color32,
) {
    let Block::Shape(sh) = &mut tab.doc.blocks[idx] else {
        return;
    };
    if show_format_codes {
        ui.label(egui::RichText::new(format!("[도형: {}]", sh.kind.label())).size(10.0).color(HANCOM_BLUE));
    }
    let w = (sh.width_mm * px_per_mm).clamp(90.0, (this_col_w - 8.0).max(90.0));
    let h = (sh.height_mm * px_per_mm).clamp(42.0, 240.0);
    let fill = parse_hex_color(&sh.fill_color);
    let stroke = egui::Stroke::new(2.0_f32, parse_hex_color(&sh.stroke_color));
    let pad_x = aligned_pad_x(sh.alignment, this_col_w, w);

    ui.horizontal(|ui| {
        if pad_x > 0.0 {
            ui.add_space(pad_x);
        }
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
        if resp.clicked() {
            set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, shift_held);
        }
        let painter = ui.painter();
        match sh.kind {
            ShapeKind::Rectangle => {
                painter.rect(rect, 2.0, fill, stroke, egui::StrokeKind::Middle);
            }
            ShapeKind::RoundedRect => {
                painter.rect(rect, 12.0, fill, stroke, egui::StrokeKind::Middle);
            }
            ShapeKind::Ellipse => {
                let (rx, ry, c) = (rect.width() * 0.5, rect.height() * 0.5, rect.center());
                let pts: Vec<egui::Pos2> = (0..48)
                    .map(|i| {
                        let a = (i as f32 / 48.0) * std::f32::consts::TAU;
                        egui::pos2(c.x + a.cos() * rx, c.y + a.sin() * ry)
                    })
                    .collect();
                painter.add(egui::Shape::convex_polygon(pts, fill, stroke));
            }
            ShapeKind::ArrowRight => {
                let (l, r, t, b) = (rect.min.x, rect.max.x, rect.min.y, rect.max.y);
                let mid_y = rect.center().y;
                let head_x = r - (rect.width() * 0.25).min(48.0);
                let shaft_t = t + rect.height() * 0.22;
                let shaft_b = b - rect.height() * 0.22;
                let pts = vec![
                    egui::pos2(l, shaft_t), egui::pos2(head_x, shaft_t), egui::pos2(head_x, t),
                    egui::pos2(r, mid_y), egui::pos2(head_x, b), egui::pos2(head_x, shaft_b),
                    egui::pos2(l, shaft_b),
                ];
                painter.add(egui::Shape::closed_line(pts, stroke));
                painter.rect_filled(egui::Rect::from_min_max(egui::pos2(l + 1.0, shaft_t + 1.0), egui::pos2(head_x, shaft_b - 1.0)), 0.0, fill);
                painter.add(egui::Shape::convex_polygon(vec![egui::pos2(head_x, t), egui::pos2(r, mid_y), egui::pos2(head_x, b)], fill, stroke));
            }
            ShapeKind::Callout => {
                let body = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.max.y - 10.0));
                painter.rect(body, 10.0, fill, stroke, egui::StrokeKind::Middle);
                painter.add(egui::Shape::convex_polygon(
                    vec![egui::pos2(body.min.x + 22.0, body.max.y - 1.0), egui::pos2(body.min.x + 36.0, body.max.y - 1.0), egui::pos2(body.min.x + 14.0, rect.max.y)],
                    fill,
                    stroke,
                ));
            }
        }

        let text_rect = rect.shrink2(egui::vec2(14.0, 6.0));
        let sh_fmt = fonts_make_text_format(&sh.text_style, (sh.text_style.font_size_pt * 1.2 * zoom).clamp(9.0, 36.0), loaded_fonts, parse_hex_color(&sh.text_style.text_color));
        let (sh_font, sh_col, sh_talign) = (sh_fmt.font_id.clone(), sh_fmt.color, sh.text_alignment);
        let sh_tw = text_rect.width().max(32.0);
        let sh_th = layout_plain_galley(ui, &sh.text, sh_font.clone(), sh_col, sh_talign, sh_tw).rect.height();
        let sh_top = ((text_rect.height() - sh_th) * 0.5).max(0.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
        child.vertical(|ui| {
            if sh_top > 0.0 {
                ui.add_space(sh_top);
            }
            let mut sh_layouter = |ui: &egui::Ui, s: &str, ww: f32| {
                let mw = if ww.is_finite() && ww > 16.0 { ww.min(sh_tw) } else { sh_tw };
                layout_plain_galley(ui, s, sh_font.clone(), sh_col, sh_talign, mw)
            };
            let r = ui.add(
                egui::TextEdit::singleline(&mut sh.text)
                    .id_source(("yachae_shape", active_tab_id, idx))
                    .layouter(&mut sh_layouter)
                    .margin(egui::Margin::ZERO)
                    .frame(false)
                    .desired_width(sh_tw)
                    .interactive(!tab_ro),
            );
            if r.gained_focus() || r.clicked() {
                set_block_sel(&mut tab.selected_block, &mut tab.block_selection, idx, shift_held);
            }
            if r.changed() {
                tab.dirty = true;
            }
        });
        if is_selected && draw_eight_handles_and_drag(ui, rect, ("sh_res", active_tab_id, idx), &mut sh.width_mm, Some(&mut sh.height_mm), px_per_mm, !tab_ro, HANCOM_BLUE) {
            tab.dirty = true;
        }
    });
    if show_format_codes && sh.wrap_mode != ObjectWrap::TopAndBottom {
        ui.label(egui::RichText::new(format!("[배치: {}]", sh.wrap_mode.label())).size(9.5).color(pal_muted));
    }
    ui.add_space(8.0);
}
