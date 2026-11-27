use eframe::egui;
use hwpx_core::{TabAlign, TabLeader, TabStop};

pub fn apply_tab_stops_to_row(
    glyphs: &mut [egui::epaint::text::Glyph],
    start_x: f32,
    row_left_x: f32,
    px_per_pt: f32,
    tab_stops: &[TabStop],
) -> Vec<(f32, f32, TabLeader)> {
    let mut leaders = Vec::new();
    let has_tab = glyphs.iter().any(|g| g.chr == '\t');
    if !has_tab {
        return leaders;
    }
    let default_step_px = (40.0 * px_per_pt.max(0.5)).max(24.0);
    let mut cx = start_x;
    let mut i = 0usize;
    while i < glyphs.len() {
        if glyphs[i].chr != '\t' {
            cx += glyphs[i].advance_width;
            i += 1;
            continue;
        }
        let rel_x = (cx - row_left_x).max(0.0);
        let picked = tab_stops
            .iter()
            .filter(|ts| ts.pos_pt * px_per_pt > rel_x + 2.0)
            .min_by(|a, b| a.pos_pt.total_cmp(&b.pos_pt))
            .copied()
            .unwrap_or(TabStop {
                pos_pt: ((rel_x / default_step_px).floor() + 1.0) * (default_step_px / px_per_pt.max(0.5)),
                align: TabAlign::Left,
                leader: TabLeader::None,
            });
        let target_x = row_left_x + picked.pos_pt * px_per_pt;
        // Measure width of segment following this tab up to next tab/end
        let next_tab = glyphs[i + 1..].iter().position(|g| g.chr == '\t').map_or(glyphs.len(), |k| i + 1 + k);
        let seg_w: f32 = glyphs[i + 1..next_tab]
            .iter()
            .filter(|g| !g.chr.is_control())
            .map(|g| g.advance_width)
            .sum();
        let desired_tab_end = match picked.align {
            TabAlign::Left => target_x,
            TabAlign::Center => (target_x - seg_w * 0.5).max(cx + 4.0),
            TabAlign::Right => (target_x - seg_w).max(cx + 4.0),
            TabAlign::Decimal => {
                let dec_pos = glyphs[i + 1..next_tab].iter().position(|g| g.chr == '.').map_or(next_tab, |k| i + 1 + k);
                let pre_w: f32 = glyphs[i + 1..dec_pos].iter().map(|g| g.advance_width).sum();
                (target_x - pre_w).max(cx + 4.0)
            }
        };
        let adv = (desired_tab_end - cx).max(4.0);
        if picked.leader != TabLeader::None && adv > 6.0 {
            leaders.push((cx + 2.0, cx + adv - 2.0, picked.leader));
        }
        glyphs[i].advance_width = adv;
        cx += adv;
        i += 1;
    }
    leaders
}

pub fn emit_tab_leaders(
    mesh: &mut egui::Mesh,
    leaders: &[(f32, f32, TabLeader)],
    y_base: f32,
    color: egui::Color32,
) {
    for &(x0, x1, leader) in leaders {
        if x1 <= x0 + 2.0 {
            continue;
        }
        match leader {
            TabLeader::None => {}
            TabLeader::Solid => {
                mesh.add_colored_rect(
                    egui::Rect::from_min_max(egui::pos2(x0, y_base - 1.0), egui::pos2(x1, y_base)),
                    color,
                );
            }
            TabLeader::Dot => {
                let mut x = x0;
                while x + 1.5 <= x1 {
                    mesh.add_colored_rect(
                        egui::Rect::from_min_max(egui::pos2(x, y_base - 1.5), egui::pos2(x + 1.5, y_base)),
                        color,
                    );
                    x += 4.5;
                }
            }
            TabLeader::Dash => {
                let mut x = x0;
                while x + 3.0 <= x1 {
                    let end = (x + 4.0).min(x1);
                    mesh.add_colored_rect(
                        egui::Rect::from_min_max(egui::pos2(x, y_base - 1.0), egui::pos2(end, y_base)),
                        color,
                    );
                    x += 7.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text_engine::{can_break_after, layout_hangul_galley, HangulLayoutSpec};
    use hwpx_core::Alignment;

    #[test]
    fn tab_stops_and_hangul_wrap_alignments_indents_and_ratio() {
        assert!(can_break_after('한', '글') && !can_break_after('한', '.') && !can_break_after('(', '한'));
        let ctx = egui::Context::default();
        let _ = crate::fonts::configure_korean_fonts(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ctx.fonts(|f| {
                let job_fn = |text: &str| {
                    let mut job = egui::text::LayoutJob::default();
                    job.append(text, 0.0, egui::TextFormat { font_id: egui::FontId::proportional(14.0), ..Default::default() });
                    job
                };
                let sp = |align, max_w, fl, ri, r: &'static [f32]| HangulLayoutSpec {
                    align, max_w, first_line_indent_px: fl, right_indent_px: ri, default_line_h: 18.0, section_ratios: r, tab_stops: &[], px_per_pt: 1.33,
                };
                let gw = layout_hangul_galley(f, job_fn("대한민국한글문서편집기테스트문장입니다"), &sp(Alignment::Justify, 110.0, 15.0, 10.0, &[1.0]));
                assert!(gw.rows.len() >= 2 && (gw.rows[0].rect.min.x - 15.0).abs() < 0.5 && (gw.rows[0].rect.max.x - 100.0).abs() < 0.5);
                let gh = layout_hangul_galley(f, job_fn("대한민국한글문서편집기테스트문장입니다"), &sp(Alignment::Justify, 110.0, -18.0, 0.0, &[1.0]));
                assert!(gh.rows[0].rect.min.x.abs() < 0.5 && (gh.rows[1].rect.min.x - 18.0).abs() < 0.5);
                for (al, ex) in [(Alignment::Left, 0.0), (Alignment::Center, 100.0), (Alignment::Right, 200.0)] {
                    assert!((layout_hangul_galley(f, job_fn(""), &sp(al, 200.0, 0.0, 0.0, &[1.0])).rows[0].x_offset(0) - ex).abs() < 0.5);
                }
                let gd = layout_hangul_galley(f, job_fn("제목"), &sp(Alignment::Distribute, 200.0, 0.0, 0.0, &[1.0]));
                assert!(gd.rows[0].rect.min.x.abs() < 0.5 && (gd.rows[0].rect.max.x - 200.0).abs() < 0.5);
                let gv = layout_hangul_galley(f, job_fn("가 나 다"), &sp(Alignment::Divide, 200.0, 0.0, 0.0, &[1.0]));
                assert!((gv.rows[0].rect.max.x - 200.0).abs() < 0.5);
                let w1 = layout_hangul_galley(f, job_fn("장평비교"), &sp(Alignment::Left, 400.0, 0.0, 0.0, &[1.0])).rows[0].rect.width();
                let w2 = layout_hangul_galley(f, job_fn("장평비교"), &sp(Alignment::Left, 400.0, 0.0, 0.0, &[1.5])).rows[0].rect.width();
                assert!((w2 / w1 - 1.5).abs() < 0.05);

                // Custom Right TabStop at 180pt snaps "\tA.1" right edge near 180*1.0 = 180px
                let ts = [TabStop { pos_pt: 180.0, align: TabAlign::Right, leader: TabLeader::Dot }];
                let ts_spec = HangulLayoutSpec {
                    align: Alignment::Left, max_w: 400.0, first_line_indent_px: 0.0, right_indent_px: 0.0, default_line_h: 18.0, section_ratios: &[1.0], tab_stops: &ts, px_per_pt: 1.0,
                };
                let gt = layout_hangul_galley(f, job_fn("\tA.1"), &ts_spec);
                assert!((gt.rows[0].rect.max.x - 180.0).abs() < 2.0);
            });
        });
    }
}
