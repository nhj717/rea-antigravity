use eframe::egui;

use super::{IconDrawCtx, IconKind};

pub(super) fn paint_icon_more(ctx: &IconDrawCtx<'_>, kind: IconKind) {
    let painter = ctx.painter;
    let c = ctx.c;
    let s = ctx.s;
    let u = ctx.u;
    let blue = ctx.blue;
    let green = ctx.green;
    let slate = ctx.slate;
    let amber = ctx.amber;
    let soft_blue = ctx.soft_blue;
    let soft_green = ctx.soft_green;
    let st = ctx.st;
    let st_blue = ctx.st_blue;
    let st_green = ctx.st_green;
    let st_red = ctx.st_red;
    let r_box = |dx1: f32, dy1: f32, dx2: f32, dy2: f32| ctx.r_box(dx1, dy1, dx2, dy2);
    let pt = |dx: f32, dy: f32| ctx.pt(dx, dy);

    match kind {
        IconKind::TrackChanges => {
            painter.line_segment([pt(-6.5, -3.5), pt(6.5, -3.5)], st_red);
            painter.line_segment([pt(-6.5, 2.5), pt(6.5, 2.5)], st_green);
        }
        IconKind::Compare => {
            painter.rect_stroke(r_box(-7.5, -6.0, -1.0, 6.0), 1.0, st_blue, egui::StrokeKind::Middle);
            painter.rect_stroke(r_box(1.0, -6.0, 7.5, 6.0), 1.0, st_green, egui::StrokeKind::Middle);
        }
        IconKind::XmlCode => {
            painter.text(c, egui::Align2::CENTER_CENTER, "</>", egui::FontId::monospace(s * 0.52), blue);
        }
        IconKind::Settings => {
            painter.circle_stroke(c, 5.0 * u, st);
            painter.circle_filled(c, 2.0 * u, blue);
        }
        IconKind::Skin => {
            painter.circle_filled(pt(-3.0, -2.0), 3.3 * u, blue);
            painter.circle_filled(pt(3.0, -2.0), 3.3 * u, green);
            painter.circle_filled(pt(0.0, 3.0), 3.3 * u, amber);
        }
        IconKind::RowAdd => {
            painter.rect_stroke(r_box(-7.0, -5.5, 7.0, 2.0), 0.5, st, egui::StrokeKind::Middle);
            painter.rect_filled(r_box(-7.0, 2.5, 7.0, 6.5), 0.5, soft_green);
            painter.rect_stroke(r_box(-7.0, 2.5, 7.0, 6.5), 0.5, st_green, egui::StrokeKind::Middle);
        }
        IconKind::RowDel => {
            painter.rect_stroke(r_box(-7.0, -5.5, 7.0, 2.0), 0.5, st, egui::StrokeKind::Middle);
            painter.line_segment([pt(-4.0, 4.5), pt(4.0, 4.5)], st_red);
        }
        IconKind::ColAdd => {
            painter.rect_stroke(r_box(-7.0, -6.0, 1.5, 6.0), 0.5, st, egui::StrokeKind::Middle);
            painter.rect_filled(r_box(2.5, -6.0, 7.0, 6.0), 0.5, soft_green);
            painter.rect_stroke(r_box(2.5, -6.0, 7.0, 6.0), 0.5, st_green, egui::StrokeKind::Middle);
        }
        IconKind::ColDel => {
            painter.rect_stroke(r_box(-7.0, -6.0, 1.5, 6.0), 0.5, st, egui::StrokeKind::Middle);
            painter.line_segment([pt(4.5, -4.0), pt(4.5, 4.0)], st_red);
        }
        IconKind::HeaderRow => {
            painter.rect_filled(r_box(-7.0, -6.0, 7.0, -1.5), 0.5, blue);
            painter.rect_stroke(r_box(-7.0, -6.0, 7.0, 6.0), 0.5, st_blue, egui::StrokeKind::Middle);
        }
        IconKind::NewDoc => {
            painter.rect_filled(r_box(-5.5, -7.0, 5.5, 7.0), 1.0, egui::Color32::WHITE);
            painter.rect_stroke(r_box(-5.5, -7.0, 5.5, 7.0), 1.0, st_blue, egui::StrokeKind::Middle);
            painter.line_segment([pt(1.5, -7.0), pt(5.5, -3.0)], st_blue);
        }
        IconKind::Print => {
            painter.rect_filled(r_box(-7.0, -2.5, 7.0, 4.5), 1.5, slate);
            painter.rect_filled(r_box(-4.5, -6.5, 4.5, -2.0), 0.5, egui::Color32::WHITE);
            painter.rect_stroke(r_box(-4.5, -6.5, 4.5, -2.0), 0.5, st, egui::StrokeKind::Middle);
            painter.rect_filled(r_box(-4.5, 2.0, 4.5, 7.0), 0.5, soft_blue);
            painter.rect_stroke(r_box(-4.5, 2.0, 4.5, 7.0), 0.5, st_blue, egui::StrokeKind::Middle);
        }
        IconKind::Preview => {
            painter.rect_stroke(r_box(-6.5, -7.0, 4.5, 6.5), 1.0, st, egui::StrokeKind::Middle);
            painter.circle_filled(pt(3.0, 2.5), 3.4 * u, soft_blue);
            painter.circle_stroke(pt(3.0, 2.5), 3.4 * u, st_blue);
            painter.line_segment([pt(5.3, 4.8), pt(7.5, 7.0)], st_blue);
        }
        IconKind::Equation => {
            painter.text(c, egui::Align2::CENTER_CENTER, "√x", egui::FontId::proportional(s * 0.58), blue);
        }
        IconKind::Toc => {
            for dy in [-5.0, -1.0, 3.0] {
                painter.circle_filled(pt(-5.5, dy), 1.2 * u, blue);
                painter.line_segment([pt(-2.5, dy), pt(6.5, dy)], st);
            }
        }
        IconKind::Hanja => {
            painter.rect_filled(r_box(-6.5, -6.5, 6.5, 6.5), 2.0, soft_green);
            painter.rect_stroke(r_box(-6.5, -6.5, 6.5, 6.5), 2.0, st_green, egui::StrokeKind::Middle);
            painter.text(c, egui::Align2::CENTER_CENTER, "漢", egui::FontId::proportional(s * 0.62), green);
        }
        IconKind::Snippet => {
            painter.rect_filled(r_box(-6.5, -6.0, 6.5, 6.0), 1.5, soft_blue);
            painter.rect_stroke(r_box(-6.5, -6.0, 6.5, 6.0), 1.5, st_blue, egui::StrokeKind::Middle);
            painter.text(c, egui::Align2::CENTER_CENTER, "T+", egui::FontId::proportional(s * 0.52), blue);
        }
        IconKind::AlignJustify => {
            for dy in [-5.0, -1.7, 1.7, 5.0] {
                painter.line_segment([pt(-6.5, dy), pt(6.5, dy)], st);
            }
        }
        IconKind::AlignLeft => {
            painter.line_segment([pt(-6.5, -5.0), pt(6.5, -5.0)], st);
            painter.line_segment([pt(-6.5, -1.7), pt(2.5, -1.7)], st);
            painter.line_segment([pt(-6.5, 1.7), pt(6.5, 1.7)], st);
            painter.line_segment([pt(-6.5, 5.0), pt(1.5, 5.0)], st);
        }
        IconKind::AlignCenter => {
            painter.line_segment([pt(-6.5, -5.0), pt(6.5, -5.0)], st);
            painter.line_segment([pt(-4.0, -1.7), pt(4.0, -1.7)], st);
            painter.line_segment([pt(-6.5, 1.7), pt(6.5, 1.7)], st);
            painter.line_segment([pt(-3.5, 5.0), pt(3.5, 5.0)], st);
        }
        IconKind::AlignRight => {
            painter.line_segment([pt(-6.5, -5.0), pt(6.5, -5.0)], st);
            painter.line_segment([pt(-2.5, -1.7), pt(6.5, -1.7)], st);
            painter.line_segment([pt(-6.5, 1.7), pt(6.5, 1.7)], st);
            painter.line_segment([pt(-1.5, 5.0), pt(6.5, 5.0)], st);
        }
        IconKind::AlignDistribute => {
            painter.line_segment([pt(-6.5, -6.2), pt(-6.5, 6.2)], st_blue);
            painter.line_segment([pt(6.5, -6.2), pt(6.5, 6.2)], st_blue);
            for dy in [-4.2, 0.0, 4.2] {
                for dx in [-4.5, -1.5, 1.5, 4.5] {
                    painter.circle_filled(pt(dx, dy), 0.9 * u, slate);
                }
            }
        }
        IconKind::AlignDivide => {
            painter.line_segment([pt(-6.5, -6.2), pt(-6.5, 6.2)], st_blue);
            painter.line_segment([pt(6.5, -6.2), pt(6.5, 6.2)], st_blue);
            for dy in [-4.2, 0.0, 4.2] {
                painter.line_segment([pt(-5.2, dy), pt(-1.2, dy)], st);
                painter.line_segment([pt(1.2, dy), pt(5.2, dy)], st);
            }
        }
        IconKind::VertTop => {
            painter.rect_stroke(r_box(-6.5, -6.5, 6.5, 6.5), 1.0, st, egui::StrokeKind::Middle);
            painter.line_segment([pt(-4.2, -3.8), pt(4.2, -3.8)], st_blue);
            painter.line_segment([pt(-4.2, -1.2), pt(2.5, -1.2)], st_blue);
        }
        IconKind::VertMiddle => {
            painter.rect_stroke(r_box(-6.5, -6.5, 6.5, 6.5), 1.0, st, egui::StrokeKind::Middle);
            painter.line_segment([pt(-4.2, -1.3), pt(4.2, -1.3)], st_blue);
            painter.line_segment([pt(-4.2, 1.3), pt(2.5, 1.3)], st_blue);
        }
        IconKind::VertBottom => {
            painter.rect_stroke(r_box(-6.5, -6.5, 6.5, 6.5), 1.0, st, egui::StrokeKind::Middle);
            painter.line_segment([pt(-4.2, 1.2), pt(4.2, 1.2)], st_blue);
            painter.line_segment([pt(-4.2, 3.8), pt(2.5, 3.8)], st_blue);
        }
        IconKind::Sort => {
            painter.text(pt(-3.3, -3.2), egui::Align2::CENTER_CENTER, "가", egui::FontId::proportional(s * 0.42), blue);
            painter.text(pt(-3.3, 3.4), egui::Align2::CENTER_CENTER, "하", egui::FontId::proportional(s * 0.42), slate);
            painter.line_segment([pt(3.8, -5.5), pt(3.8, 5.5)], st_blue);
            painter.line_segment([pt(1.5, 2.8), pt(3.8, 5.5)], st_blue);
            painter.line_segment([pt(6.1, 2.8), pt(3.8, 5.5)], st_blue);
        }
        IconKind::BulletList => {
            for dy in [-4.5, 0.0, 4.5] {
                painter.circle_filled(pt(-5.5, dy), 1.3 * u, blue);
                painter.line_segment([pt(-2.0, dy), pt(6.5, dy)], st);
            }
        }
        IconKind::NumberList => {
            painter.text(pt(-5.0, -4.0), egui::Align2::CENTER_CENTER, "1", egui::FontId::proportional(s * 0.36), blue);
            painter.text(pt(-5.0, 4.0), egui::Align2::CENTER_CENTER, "2", egui::FontId::proportional(s * 0.36), blue);
            painter.line_segment([pt(-1.5, -4.0), pt(6.5, -4.0)], st);
            painter.line_segment([pt(-1.5, 0.0), pt(6.5, 0.0)], st);
            painter.line_segment([pt(-1.5, 4.0), pt(6.5, 4.0)], st);
        }
        IconKind::Shape => {
            painter.rect_filled(r_box(-7.0, -6.0, 1.5, 2.5), 1.0, soft_blue);
            painter.rect_stroke(r_box(-7.0, -6.0, 1.5, 2.5), 1.0, st_blue, egui::StrokeKind::Middle);
            painter.circle_filled(pt(3.0, 2.5), 4.2 * u, soft_green);
            painter.circle_stroke(pt(3.0, 2.5), 4.2 * u, st_green);
        }
        IconKind::CellMerge => {
            painter.rect_filled(r_box(-7.0, -5.0, 7.0, 5.0), 0.5, soft_blue);
            painter.rect_stroke(r_box(-7.0, -5.0, 7.0, 5.0), 0.5, st_blue, egui::StrokeKind::Middle);
            painter.line_segment([pt(-3.5, 0.0), pt(3.5, 0.0)], st_green);
            painter.line_segment([pt(-1.0, -2.5), pt(-3.5, 0.0)], st_green);
            painter.line_segment([pt(1.0, -2.5), pt(3.5, 0.0)], st_green);
        }
        IconKind::CellSplit => {
            painter.rect_stroke(r_box(-7.0, -5.0, 7.0, 5.0), 0.5, st_blue, egui::StrokeKind::Middle);
            painter.line_segment([pt(0.0, -5.0), pt(0.0, 5.0)], st_red);
        }
        IconKind::FormulaSum => {
            painter.text(c, egui::Align2::CENTER_CENTER, "Σ", egui::FontId::proportional(s * 0.72), blue);
        }
        _ => {}
    }
}
