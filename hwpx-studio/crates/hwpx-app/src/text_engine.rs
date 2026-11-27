use std::sync::Arc;

use eframe::egui;
use hwpx_core::{Alignment, TabStop};

use crate::text_tabs::{apply_tab_stops_to_row, emit_tab_leaders};

pub struct HangulLayoutSpec<'a> {
    pub align: Alignment,
    pub max_w: f32,
    pub first_line_indent_px: f32,
    pub right_indent_px: f32,
    pub default_line_h: f32,
    pub section_ratios: &'a [f32],
    pub tab_stops: &'a [TabStop],
    pub px_per_pt: f32,
}

#[derive(Clone)]
struct ExtractedGlyph {
    glyph: egui::epaint::text::Glyph,
    orig_pos: egui::Pos2,
    ratio: f32,
    quad: Option<([egui::epaint::Vertex; 4], [u32; 6])>,
}

pub fn is_hangul_or_cjk(c: char) -> bool {
    matches!(
        c,
        '\u{1100}'..='\u{11FF}' | '\u{3000}'..='\u{30FF}' | '\u{3130}'..='\u{318F}'
            | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7AF}'
            | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}'
    )
}

pub fn can_break_after(c: char, next_c: char) -> bool {
    if c == ' ' || c == '\t' {
        return true;
    }
    let opening = matches!(c, '(' | '[' | '{' | '〈' | '《' | '「' | '『' | '【' | '‘' | '“');
    let closing = matches!(
        next_c,
        '.' | ',' | '!' | '?' | ':' | ';' | ')' | ']' | '}' | '%' | '·' | '…' | '。' | '，'
            | '〉' | '》' | '」' | '』' | '】' | '’' | '”'
    );
    !opening && !closing && (c == '-' || c == '/' || is_hangul_or_cjk(c))
}

pub fn layout_plain_galley(
    ui: &egui::Ui,
    text: &str,
    font_id: egui::FontId,
    color: egui::Color32,
    align: Alignment,
    max_w: f32,
) -> Arc<egui::Galley> {
    let line_h = (font_id.size * 1.42).max(15.0);
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, egui::TextFormat { font_id, color, line_height: Some(line_h), ..Default::default() });
    let spec = HangulLayoutSpec {
        align,
        max_w,
        first_line_indent_px: 0.0,
        right_indent_px: 0.0,
        default_line_h: line_h,
        section_ratios: &[1.0],
        tab_stops: &[],
        px_per_pt: 1.33,
    };
    ui.fonts(|f| layout_hangul_galley(f, job, &spec))
}

pub fn layout_hangul_galley(
    fonts: &egui::text::Fonts,
    mut job: egui::text::LayoutJob,
    spec: &HangulLayoutSpec<'_>,
) -> Arc<egui::Galley> {
    job.wrap.max_width = f32::INFINITY;
    job.halign = egui::Align::LEFT;
    job.justify = false;
    for sec in &mut job.sections {
        sec.leading_space = 0.0;
    }

    let unwrapped = fonts.layout_job(job);
    let mut galley = (*unwrapped).clone();
    let max_w = spec.max_w.max(40.0);
    let row_right_x = (max_w - spec.right_indent_px.max(0.0)).max(40.0);
    let row_left_for = |is_first: bool| -> f32 {
        if spec.first_line_indent_px >= 0.0 {
            if is_first { spec.first_line_indent_px.min(row_right_x - 24.0) } else { 0.0 }
        } else if is_first {
            0.0
        } else {
            (-spec.first_line_indent_px).min(row_right_x - 24.0)
        }
    };

    let (mut out_rows, mut cur_y) = (Vec::new(), 0.0_f32);
    if unwrapped.rows.is_empty() {
        let h = spec.default_line_h.max(14.0);
        out_rows.push(build_empty_row(spec.align, row_left_for(true), row_right_x, 0.0, h, 0, false));
        cur_y = h;
    }

    for src_row in &unwrapped.rows {
        let (src_y0, row_h) = (src_row.rect.min.y, src_row.rect.height().max(spec.default_line_h.max(14.0)));
        let extracted = extract_row_glyphs(src_row, spec.section_ratios);
        if extracted.is_empty() {
            let r = build_empty_row(
                spec.align, row_left_for(true), row_right_x, cur_y, cur_y + row_h,
                src_row.section_index_at_start, src_row.ends_with_newline,
            );
            out_rows.push(r);
            cur_y += row_h;
            continue;
        }
        let slices = wrap_extracted_glyphs(&extracted, row_right_x, &row_left_for);
        let n_slices = slices.len();
        for (s_idx, range) in slices.into_iter().enumerate() {
            let is_last = s_idx + 1 == n_slices;
            let row = build_placed_row(
                &extracted[range], &unwrapped.job.sections, spec, row_left_for(s_idx == 0),
                row_right_x, cur_y, cur_y + row_h, src_y0, src_row.section_index_at_start,
                is_last, is_last && src_row.ends_with_newline,
            );
            cur_y += row_h;
            out_rows.push(row);
        }
    }

    galley.mesh_bounds = out_rows.iter().fold(egui::Rect::NOTHING, |b, r| b.union(r.visuals.mesh_bounds));
    galley.num_vertices = out_rows.iter().map(|r| r.visuals.mesh.vertices.len()).sum();
    galley.num_indices = out_rows.iter().map(|r| r.visuals.mesh.indices.len()).sum();
    galley.rows = out_rows;
    galley.rect = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(max_w, cur_y));
    Arc::new(galley)
}

fn extract_row_glyphs(src_row: &egui::epaint::text::Row, ratios: &[f32]) -> Vec<ExtractedGlyph> {
    let (v_base, i_base) = (src_row.visuals.glyph_vertex_range.start, src_row.visuals.glyph_index_start);
    let (verts, indices) = (&src_row.visuals.mesh.vertices, &src_row.visuals.mesh.indices);
    let mut tex_idx = 0usize;
    src_row.glyphs.iter().map(|g| {
        let (mut glyph, orig_pos) = (*g, g.pos);
        let ratio = ratios.get(glyph.section_index as usize).copied().unwrap_or(1.0).clamp(0.5, 2.0);
        glyph.advance_width *= ratio;
        if glyph.chr == '\t' { glyph.advance_width = glyph.advance_width.max(36.0); }
        glyph.uv_rect.size.x *= ratio;
        glyph.uv_rect.offset.x *= ratio;
        let quad = if !glyph.uv_rect.is_nothing() {
            let (vo, io) = (v_base + tex_idx * 4, i_base + tex_idx * 6);
            tex_idx += 1;
            (vo + 4 <= verts.len() && io + 6 <= indices.len()).then(|| {
                let b = vo as u32;
                ([verts[vo], verts[vo + 1], verts[vo + 2], verts[vo + 3]], std::array::from_fn(|k| indices[io + k].saturating_sub(b)))
            })
        } else {
            None
        };
        ExtractedGlyph { glyph, orig_pos, ratio, quad }
    }).collect()
}

fn wrap_extracted_glyphs(
    glyphs: &[ExtractedGlyph],
    row_right_x: f32,
    row_left_for: &dyn Fn(bool) -> f32,
) -> Vec<std::ops::Range<usize>> {
    let (n, mut start, mut ranges) = (glyphs.len(), 0usize, Vec::new());
    while start < n {
        let avail_w = (row_right_x - row_left_for(ranges.is_empty())).max(20.0);
        let (mut acc_w, mut last_break, mut idx) = (0.0_f32, None, start);
        while idx < n {
            let (gw, c) = (glyphs[idx].glyph.advance_width, glyphs[idx].glyph.chr);
            if idx > start && acc_w + gw > avail_w && (!(c == ' ' || c == '\t') || acc_w > avail_w + 14.0) {
                break;
            }
            acc_w += gw;
            if idx + 1 < n && can_break_after(c, glyphs[idx + 1].glyph.chr) {
                last_break = Some(idx);
            }
            idx += 1;
        }
        let end = if idx >= n { n } else { last_break.map_or_else(|| idx.max(start + 1), |b| b + 1) };
        ranges.push(start..end);
        start = end;
    }
    ranges
}

fn build_empty_row(
    align: Alignment, left_x: f32, right_x: f32, y0: f32, y1: f32, sec_idx: u32, ends_nl: bool,
) -> egui::epaint::text::Row {
    let x = match align {
        Alignment::Center => (left_x + right_x) * 0.5,
        Alignment::Right => right_x,
        _ => left_x,
    };
    egui::epaint::text::Row {
        section_index_at_start: sec_idx,
        glyphs: Vec::new(),
        visuals: Default::default(),
        rect: egui::Rect::from_min_max(egui::pos2(x, y0), egui::pos2(x, y1)),
        ends_with_newline: ends_nl,
    }
}

#[allow(clippy::too_many_arguments)]
fn build_placed_row(
    slice: &[ExtractedGlyph], sections: &[egui::text::LayoutSection], spec: &HangulLayoutSpec<'_>,
    left_x: f32, right_x: f32, y0: f32, y1: f32, src_y0: f32, fallback_sec: u32,
    is_last_row: bool, ends_with_newline: bool,
) -> egui::epaint::text::Row {
    let align = spec.align;
    let sec_start = slice.first().map_or(fallback_sec, |eg| eg.glyph.section_index);
    let Some(last_idx) = slice.iter().rposition(|eg| !eg.glyph.chr.is_whitespace()) else {
        let mut r = build_empty_row(align, left_x, right_x, y0, y1, sec_start, ends_with_newline);
        let mut cx = r.rect.min.x;
        for eg in slice {
            let mut g = eg.glyph;
            g.pos = egui::pos2(cx, y0 + (eg.orig_pos.y - src_y0));
            if align == Alignment::Right { g.advance_width = 0.0; }
            cx += g.advance_width;
            r.glyphs.push(g);
        }
        r.rect = egui::Rect::from_min_max(egui::pos2(r.rect.min.x, y0), egui::pos2(cx, y1));
        return r;
    };

    let avail_w = (right_x - left_x).max(1.0);
    let content_w: f32 = slice[..=last_idx].iter().map(|eg| eg.glyph.advance_width).sum();
    let slack = (avail_w - content_w).max(0.0);
    let ws_gaps = slice[..last_idx].iter().filter(|eg| matches!(eg.glyph.chr, ' ' | '\t')).count();
    let (start_x, sp_ex, gl_ex) = match align {
        Alignment::Left => (left_x, 0.0, 0.0),
        Alignment::Center => (left_x + slack * 0.5, 0.0, 0.0),
        Alignment::Right => (left_x + slack, 0.0, 0.0),
        Alignment::Justify if is_last_row || ends_with_newline || last_idx == 0 => (left_x, 0.0, 0.0),
        Alignment::Justify if ws_gaps > 0 => (left_x, slack / ws_gaps as f32, 0.0),
        Alignment::Justify => (left_x, 0.0, slack / last_idx as f32),
        Alignment::Distribute if last_idx == 0 => (left_x + slack * 0.5, 0.0, 0.0),
        Alignment::Distribute => (left_x, 0.0, slack / last_idx as f32),
        Alignment::Divide if ws_gaps > 0 => (left_x, slack / ws_gaps as f32, 0.0),
        Alignment::Divide if last_idx > 0 => (left_x, 0.0, slack / last_idx as f32),
        Alignment::Divide => (left_x + slack * 0.5, 0.0, 0.0),
    };

    let mut raw_glyphs: Vec<egui::epaint::text::Glyph> = slice.iter().enumerate().map(|(i, eg)| {
        let mut g = eg.glyph;
        if i < last_idx && !matches!(g.chr, '\t') {
            g.advance_width += gl_ex + if g.chr == ' ' { sp_ex } else { 0.0 };
        } else if i > last_idx && (!is_last_row || align == Alignment::Right) {
            g.advance_width = 0.0;
        }
        g
    }).collect();
    let tab_leaders = apply_tab_stops_to_row(&mut raw_glyphs, start_x, left_x, spec.px_per_pt, spec.tab_stops);
    let (mut placed, mut cx) = (Vec::with_capacity(slice.len()), start_x);
    for (mut g, eg) in raw_glyphs.into_iter().zip(slice.iter()) {
        g.pos = egui::pos2(cx, y0 + (eg.orig_pos.y - src_y0));
        cx = (cx + g.advance_width).min(right_x.max(start_x + content_w));
        placed.push((g, eg));
    }

    let mut mesh = egui::Mesh::default();
    for (g, _) in &placed {
        if let Some(sec) = sections.get(g.section_index as usize) {
            if sec.format.background != egui::Color32::TRANSPARENT && g.advance_width > 0.0 {
                mesh.add_colored_rect(egui::Rect::from_min_max(egui::pos2(g.pos.x, y0), egui::pos2(g.pos.x + g.advance_width, y1)), sec.format.background);
            }
        }
    }
    emit_tab_leaders(&mut mesh, &tab_leaders, (y0 + y1) * 0.62, egui::Color32::from_gray(110));
    let (glyph_index_start, v_start) = (mesh.indices.len(), mesh.vertices.len());
    for (g, eg) in &placed {
        if let Some((qv, qi)) = eg.quad {
            let base = mesh.vertices.len() as u32;
            for v in qv {
                let pos = egui::pos2(g.pos.x + (v.pos.x - eg.orig_pos.x) * eg.ratio, g.pos.y + (v.pos.y - eg.orig_pos.y));
                mesh.vertices.push(egui::epaint::Vertex { pos, uv: v.uv, color: v.color });
            }
            mesh.indices.extend(qi.into_iter().map(|r| base + r));
        }
    }
    let glyph_vertex_range = v_start..mesh.vertices.len();
    for (g, _) in &placed {
        if let Some(sec) = sections.get(g.section_index as usize) {
            if g.advance_width > 0.0 && sec.format.underline != egui::Stroke::NONE {
                let w = sec.format.underline.width.max(1.0);
                mesh.add_colored_rect(egui::Rect::from_min_max(egui::pos2(g.pos.x, y1 - 2.0), egui::pos2(g.pos.x + g.advance_width, y1 - 2.0 + w)), sec.format.underline.color);
            }
            if g.advance_width > 0.0 && sec.format.strikethrough != egui::Stroke::NONE {
                let (w, sy) = (sec.format.strikethrough.width.max(1.0), (y0 + y1 - sec.format.strikethrough.width.max(1.0)) * 0.5);
                mesh.add_colored_rect(egui::Rect::from_min_max(egui::pos2(g.pos.x, sy), egui::pos2(g.pos.x + g.advance_width, sy + w)), sec.format.strikethrough.color);
            }
        }
    }
    let mesh_bounds = mesh.calc_bounds();
    egui::epaint::text::Row {
        section_index_at_start: sec_start,
        glyphs: placed.into_iter().map(|(g, _)| g).collect(),
        visuals: egui::epaint::text::RowVisuals { mesh, mesh_bounds, glyph_index_start, glyph_vertex_range },
        rect: egui::Rect::from_min_max(egui::pos2(start_x, y0), egui::pos2(cx, y1)),
        ends_with_newline,
    }
}

pub fn paint_sliced_galley(
    painter: &egui::Painter, pos: egui::Pos2, full_galley: &Arc<egui::Galley>,
    line_start: usize, line_end: usize, fallback_color: egui::Color32,
) {
    let rows = &full_galley.rows;
    if rows.is_empty() || line_start >= rows.len() { return; }
    let le = line_end.clamp(line_start + 1, rows.len());
    let y0 = rows[line_start].rect.min.y;
    let mut sub = (**full_galley).clone();
    sub.rows = rows[line_start..le].to_vec();
    for r in &mut sub.rows {
        r.rect = r.rect.translate(egui::vec2(0.0, -y0));
        r.visuals.mesh_bounds = r.visuals.mesh_bounds.translate(egui::vec2(0.0, -y0));
        for g in &mut r.glyphs { g.pos.y -= y0; }
        for v in &mut r.visuals.mesh.vertices { v.pos.y -= y0; }
    }
    sub.rect = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(full_galley.rect.width(), (rows[le - 1].rect.max.y - y0).max(1.0)));
    painter.galley(pos, Arc::new(sub), fallback_color);
}

pub fn paint_inline_para_mark(
    painter: &egui::Painter, galley_pos: egui::Pos2, galley: &egui::Galley, max_w: f32, color: egui::Color32,
) {
    let Some(last_row) = galley.rows.last() else { return };
    let x = galley_pos.x + (last_row.rect.right() + 4.0).min(max_w + 14.0);
    let c = egui::pos2(x + 3.5, galley_pos.y + last_row.rect.center().y);
    let st = egui::Stroke::new(1.15_f32, color);
    painter.line_segment([egui::pos2(c.x + 3.2, c.y - 3.5), egui::pos2(c.x + 3.2, c.y + 1.5)], st);
    painter.line_segment([egui::pos2(c.x + 3.2, c.y + 1.5), egui::pos2(c.x - 3.2, c.y + 1.5)], st);
    painter.line_segment([egui::pos2(c.x - 3.2, c.y + 1.5), egui::pos2(c.x - 0.8, c.y - 0.9)], st);
    painter.line_segment([egui::pos2(c.x - 3.2, c.y + 1.5), egui::pos2(c.x - 0.8, c.y + 3.9)], st);
}
