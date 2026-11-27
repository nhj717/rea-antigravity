use eframe::egui;

use super::{IconDrawCtx, IconKind};

/// Paints a crisp 2D vector Hangul-2018-style icon inside `rect` — zero Unicode emoji dependency.
pub fn paint_icon(painter: &egui::Painter, rect: egui::Rect, kind: IconKind, dark: bool) {
    let ctx = IconDrawCtx::new(painter, rect, dark);
    let c = ctx.c;
    let s = ctx.s;
    let u = ctx.u;
    let blue = ctx.blue;
    let green = ctx.green;
    let slate = ctx.slate;
    let amber = ctx.amber;
    let red = ctx.red;
    let soft_blue = ctx.soft_blue;
    let soft_green = ctx.soft_green;
    let st = ctx.st;
    let st_blue = ctx.st_blue;
    let st_green = ctx.st_green;
    let st_red = ctx.st_red;
    let r_box = |dx1: f32, dy1: f32, dx2: f32, dy2: f32| ctx.r_box(dx1, dy1, dx2, dy2);
    let pt = |dx: f32, dy: f32| ctx.pt(dx, dy);

    match kind {
        IconKind::Open => {
            painter.rect_filled(r_box(-8.0, -4.0, 8.0, 6.5), 1.5, egui::Color32::from_rgb(252, 211, 77));
            painter.rect_stroke(r_box(-8.0, -4.0, 8.0, 6.5), 1.5, egui::Stroke::new(1.2_f32, amber), egui::StrokeKind::Middle);
            painter.rect_filled(r_box(-8.0, -6.5, -1.5, -3.5), 1.0, amber);
        }
        IconKind::Save => {
            painter.rect_filled(r_box(-7.0, -7.0, 7.0, 7.0), 1.5, blue);
            painter.rect_filled(r_box(-4.0, -7.0, 4.0, -1.5), 0.5, egui::Color32::WHITE);
            painter.rect_filled(r_box(-4.5, 1.5, 4.5, 7.0), 0.5, soft_blue);
        }
        IconKind::Undo => {
            painter.line_segment([pt(-6.0, -1.0), pt(4.0, -1.0)], st_blue);
            painter.line_segment([pt(4.0, -1.0), pt(4.0, 5.0)], st_blue);
            painter.line_segment([pt(-6.0, -1.0), pt(-2.0, -5.0)], st_blue);
            painter.line_segment([pt(-6.0, -1.0), pt(-2.0, 3.0)], st_blue);
        }
        IconKind::Redo => {
            painter.line_segment([pt(-4.0, -1.0), pt(6.0, -1.0)], st_blue);
            painter.line_segment([pt(-4.0, -1.0), pt(-4.0, 5.0)], st_blue);
            painter.line_segment([pt(6.0, -1.0), pt(2.0, -5.0)], st_blue);
            painter.line_segment([pt(6.0, -1.0), pt(2.0, 3.0)], st_blue);
        }
        IconKind::Cut => {
            painter.circle_stroke(pt(-4.0, 4.5), 2.5 * u, st);
            painter.circle_stroke(pt(4.0, 4.5), 2.5 * u, st);
            painter.line_segment([pt(-2.5, 2.5), pt(5.0, -6.5)], st);
            painter.line_segment([pt(2.5, 2.5), pt(-5.0, -6.5)], st);
        }
        IconKind::Copy | IconKind::Duplicate => {
            painter.rect_filled(r_box(-6.0, -7.0, 3.0, 4.0), 1.0, egui::Color32::WHITE);
            painter.rect_stroke(r_box(-6.0, -7.0, 3.0, 4.0), 1.0, st, egui::StrokeKind::Middle);
            painter.rect_filled(r_box(-2.0, -3.5, 6.5, 7.0), 1.0, soft_blue);
            painter.rect_stroke(r_box(-2.0, -3.5, 6.5, 7.0), 1.0, st_blue, egui::StrokeKind::Middle);
        }
        IconKind::Paste => {
            painter.rect_filled(r_box(-6.0, -5.5, 6.0, 7.5), 1.5, egui::Color32::from_rgb(245, 222, 179));
            painter.rect_stroke(r_box(-6.0, -5.5, 6.0, 7.5), 1.5, egui::Stroke::new(1.2_f32, amber), egui::StrokeKind::Middle);
            painter.rect_filled(r_box(-3.0, -7.5, 3.0, -4.0), 1.0, slate);
            painter.rect_filled(r_box(-3.5, -1.5, 3.5, 5.0), 0.5, egui::Color32::WHITE);
        }
        IconKind::Find | IconKind::Zoom => {
            painter.circle_stroke(pt(-1.5, -1.5), 5.0 * u, st_blue);
            painter.line_segment([pt(2.2, 2.2), pt(7.0, 7.0)], egui::Stroke::new((2.2 * u).max(1.8), blue));
        }
        IconKind::Replace => {
            painter.line_segment([pt(-6.5, -3.0), pt(5.5, -3.0)], st_blue);
            painter.line_segment([pt(2.5, -6.0), pt(5.5, -3.0)], st_blue);
            painter.line_segment([pt(5.5, 3.0), pt(-6.5, 3.0)], st_green);
            painter.line_segment([pt(-3.5, 6.0), pt(-6.5, 3.0)], st_green);
        }
        IconKind::Table => {
            painter.rect_filled(r_box(-7.5, -6.5, 7.5, -2.0), 0.5, soft_blue);
            painter.rect_stroke(r_box(-7.5, -6.5, 7.5, 6.5), 0.5, st_blue, egui::StrokeKind::Middle);
            painter.line_segment([pt(-7.5, -2.0), pt(7.5, -2.0)], st_blue);
            painter.line_segment([pt(-7.5, 2.3), pt(7.5, 2.3)], st_blue);
            painter.line_segment([pt(-2.5, -6.5), pt(-2.5, 6.5)], st_blue);
            painter.line_segment([pt(2.5, -6.5), pt(2.5, 6.5)], st_blue);
        }
        IconKind::Image => {
            painter.rect_filled(r_box(-7.5, -6.0, 7.5, 6.0), 1.0, soft_green);
            painter.rect_stroke(r_box(-7.5, -6.0, 7.5, 6.0), 1.0, st_green, egui::StrokeKind::Middle);
            painter.circle_filled(pt(-3.5, -2.5), 1.7 * u, amber);
            painter.line_segment([pt(-6.5, 5.0), pt(-1.0, 0.0)], st_green);
            painter.line_segment([pt(-1.0, 0.0), pt(2.0, 3.0)], st_green);
            painter.line_segment([pt(1.0, 2.0), pt(4.5, -1.0)], st_green);
            painter.line_segment([pt(4.5, -1.0), pt(6.5, 5.0)], st_green);
        }
        IconKind::TextBox => {
            painter.rect_filled(r_box(-7.5, -5.5, 7.5, 5.5), 1.5, soft_blue);
            painter.rect_stroke(r_box(-7.5, -5.5, 7.5, 5.5), 1.5, st_blue, egui::StrokeKind::Middle);
            painter.line_segment([pt(-4.5, -2.0), pt(4.5, -2.0)], st);
            painter.line_segment([pt(-4.5, 1.5), pt(2.5, 1.5)], st);
        }
        IconKind::HorizLine => {
            painter.line_segment([pt(-7.5, 0.0), pt(7.5, 0.0)], egui::Stroke::new((2.2 * u).max(1.8), slate));
        }
        IconKind::PageBreak => {
            painter.rect_stroke(r_box(-6.0, -7.5, 6.0, -2.0), 0.5, st, egui::StrokeKind::Middle);
            painter.rect_stroke(r_box(-6.0, 2.0, 6.0, 7.5), 0.5, st, egui::StrokeKind::Middle);
            painter.line_segment([pt(-7.5, 0.0), pt(7.5, 0.0)], st_blue);
        }
        IconKind::HeaderFooter => {
            painter.rect_stroke(r_box(-6.0, -7.5, 6.0, 7.5), 1.0, st, egui::StrokeKind::Middle);
            painter.rect_filled(r_box(-4.5, -6.0, 4.5, -3.5), 0.5, blue);
            painter.rect_filled(r_box(-4.5, 3.5, 4.5, 6.0), 0.5, blue);
        }
        IconKind::Footnote | IconKind::NewPara | IconKind::MergePara => {
            painter.rect_stroke(r_box(-6.0, -7.0, 6.0, 7.0), 1.0, st, egui::StrokeKind::Middle);
            painter.line_segment([pt(-3.5, -3.0), pt(3.5, -3.0)], st);
            painter.line_segment([pt(-3.5, 0.5), pt(3.5, 0.5)], st);
            painter.line_segment([pt(-3.5, 4.0), pt(2.0, 4.0)], st_blue);
        }
        IconKind::Hyperlink => {
            painter.rect_stroke(r_box(-7.5, -3.0, 0.5, 3.0), 3.0, st_blue, egui::StrokeKind::Middle);
            painter.rect_stroke(r_box(-0.5, -3.0, 7.5, 3.0), 3.0, st_blue, egui::StrokeKind::Middle);
        }
        IconKind::CharMap => {
            painter.rect_filled(r_box(-6.5, -6.5, 6.5, 6.5), 2.0, soft_blue);
            painter.rect_stroke(r_box(-6.5, -6.5, 6.5, 6.5), 2.0, st_blue, egui::StrokeKind::Middle);
            painter.text(c, egui::Align2::CENTER_CENTER, "※", egui::FontId::proportional(s * 0.65), blue);
        }
        IconKind::Calendar => {
            painter.rect_stroke(r_box(-6.5, -5.5, 6.5, 6.5), 1.0, st, egui::StrokeKind::Middle);
            painter.rect_filled(r_box(-6.5, -5.5, 6.5, -2.0), 0.5, blue);
            painter.line_segment([pt(-3.0, -7.0), pt(-3.0, -4.5)], st);
            painter.line_segment([pt(3.0, -7.0), pt(3.0, -4.5)], st);
        }
        IconKind::Memo => {
            painter.rect_filled(r_box(-6.5, -6.5, 6.5, 6.5), 1.5, egui::Color32::from_rgb(254, 240, 138));
            painter.rect_stroke(r_box(-6.5, -6.5, 6.5, 6.5), 1.5, egui::Stroke::new(1.2_f32, amber), egui::StrokeKind::Middle);
            painter.line_segment([pt(-3.5, -2.0), pt(3.5, -2.0)], st);
            painter.line_segment([pt(-3.5, 2.0), pt(2.0, 2.0)], st);
        }
        IconKind::CharShape => {
            painter.text(pt(0.0, -1.0), egui::Align2::CENTER_CENTER, "가", egui::FontId::proportional(s * 0.72), blue);
            painter.line_segment([pt(-6.0, 6.5), pt(6.0, 6.5)], egui::Stroke::new(2.0_f32, red));
        }
        IconKind::ParaShape => {
            for dy in [-5.0, -1.5, 2.0, 5.5] {
                painter.line_segment([pt(-6.5, dy), pt(6.5, dy)], st);
            }
            painter.line_segment([pt(-6.5, -5.0), pt(-2.0, -5.0)], st_blue);
        }
        IconKind::StylePainter => {
            painter.rect_filled(r_box(-5.5, -6.5, 5.5, -1.5), 1.0, amber);
            painter.line_segment([pt(0.0, -1.5), pt(0.0, 6.5)], egui::Stroke::new((2.4 * u).max(1.8), slate));
        }
        IconKind::ClearFormat | IconKind::Delete => {
            painter.line_segment([pt(-5.5, -5.5), pt(5.5, 5.5)], st_red);
            painter.line_segment([pt(5.5, -5.5), pt(-5.5, 5.5)], st_red);
        }
        IconKind::Indent => {
            painter.line_segment([pt(-7.0, 0.0), pt(-2.0, 0.0)], st_blue);
            painter.line_segment([pt(-4.0, -2.5), pt(-2.0, 0.0)], st_blue);
            painter.line_segment([pt(-4.0, 2.5), pt(-2.0, 0.0)], st_blue);
            for dy in [-4.5, 0.0, 4.5] {
                painter.line_segment([pt(0.5, dy), pt(7.0, dy)], st);
            }
        }
        IconKind::Outdent => {
            painter.line_segment([pt(-2.0, 0.0), pt(-7.0, 0.0)], st_blue);
            painter.line_segment([pt(-4.5, -2.5), pt(-7.0, 0.0)], st_blue);
            painter.line_segment([pt(-4.5, 2.5), pt(-7.0, 0.0)], st_blue);
            for dy in [-4.5, 0.0, 4.5] {
                painter.line_segment([pt(0.5, dy), pt(7.0, dy)], st);
            }
        }
        IconKind::PageSetup | IconKind::PageBorder => {
            painter.rect_filled(r_box(-6.0, -7.5, 6.0, 7.5), 1.0, egui::Color32::WHITE);
            painter.rect_stroke(r_box(-6.0, -7.5, 6.0, 7.5), 1.0, st_blue, egui::StrokeKind::Middle);
            painter.rect_stroke(r_box(-3.5, -4.5, 3.5, 4.5), 0.5, st, egui::StrokeKind::Middle);
        }
        IconKind::Orientation => {
            painter.rect_stroke(r_box(-7.5, -4.5, 3.5, 5.5), 1.0, st_blue, egui::StrokeKind::Middle);
            painter.rect_stroke(r_box(-2.0, -7.0, 7.0, 2.5), 1.0, st_green, egui::StrokeKind::Middle);
        }
        IconKind::Columns => {
            painter.rect_stroke(r_box(-7.0, -6.5, -1.0, 6.5), 0.5, st_blue, egui::StrokeKind::Middle);
            painter.rect_stroke(r_box(1.0, -6.5, 7.0, 6.5), 0.5, st_blue, egui::StrokeKind::Middle);
        }
        IconKind::PageNum => {
            painter.rect_stroke(r_box(-6.0, -7.0, 6.0, 7.0), 1.0, st, egui::StrokeKind::Middle);
            painter.text(pt(0.0, 2.5), egui::Align2::CENTER_CENTER, "1", egui::FontId::proportional(s * 0.45), blue);
        }
        IconKind::Lock => {
            painter.circle_stroke(pt(0.0, -3.5), 3.3 * u, st_blue);
            painter.rect_filled(r_box(-5.5, -1.5, 5.5, 6.5), 1.5, amber);
            painter.rect_stroke(r_box(-5.5, -1.5, 5.5, 6.5), 1.5, egui::Stroke::new(1.2_f32, slate), egui::StrokeKind::Middle);
        }
        IconKind::Shield => {
            let pts = vec![pt(0.0, -7.5), pt(6.5, -4.5), pt(5.5, 2.5), pt(0.0, 7.5), pt(-5.5, 2.5), pt(-6.5, -4.5)];
            painter.add(egui::Shape::convex_polygon(pts, soft_green, st_green));
        }
        IconKind::Mask => {
            painter.rect_filled(r_box(-7.5, -3.0, 7.5, 3.5), 2.0, slate);
            painter.text(c, egui::Align2::CENTER_CENTER, "***", egui::FontId::proportional(s * 0.5), egui::Color32::WHITE);
        }
        IconKind::CleanMeta | IconKind::AutoCorrect => {
            painter.circle_filled(pt(0.0, 0.0), 6.0 * u, soft_blue);
            painter.text(c, egui::Align2::CENTER_CENTER, "✦", egui::FontId::proportional(s * 0.65), blue);
        }
        IconKind::ExportDoc => {
            painter.rect_stroke(r_box(-6.5, -6.5, 3.5, 6.5), 1.0, st, egui::StrokeKind::Middle);
            painter.line_segment([pt(0.0, 0.0), pt(7.0, 0.0)], st_blue);
            painter.line_segment([pt(4.0, -3.0), pt(7.0, 0.0)], st_blue);
            painter.line_segment([pt(4.0, 3.0), pt(7.0, 0.0)], st_blue);
        }
        IconKind::Spellcheck => {
            painter.line_segment([pt(-6.0, 0.5), pt(-1.5, 5.5)], st_green);
            painter.line_segment([pt(-1.5, 5.5), pt(6.5, -5.0)], egui::Stroke::new((2.0 * u).max(1.6), green));
        }
        IconKind::WordCount => {
            painter.rect_filled(r_box(-6.5, 1.0, -3.0, 6.5), 0.5, blue);
            painter.rect_filled(r_box(-1.7, -3.0, 1.7, 6.5), 0.5, green);
            painter.rect_filled(r_box(3.0, -6.5, 6.5, 6.5), 0.5, amber);
        }
        _ => super::paint_more::paint_icon_more(&ctx, kind),
    }
}
