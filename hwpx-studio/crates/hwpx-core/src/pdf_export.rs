//! Pure-Rust PDF 1.4 exporter for KS X 6101 (`Document`) with rich Korean CIDFont runs,
//! columns, wrapped spanned tables, vector shapes, embedded PNG/JPEG images, and footnotes.

use std::fs;
use std::path::Path;

use crate::error::Result;
use crate::model::{
    Alignment, Block, BlockAlign, Document, HeadingLevel, LineSpacingKind, ListKind,
    PageNumberPos, VertAlign,
};
use crate::pdf_draw::{
    emit_pdf_run, emit_pdf_shape, est_styled_w, render_footnotes, wrap_pdf_lines, wrap_rich_lines,
};
use crate::pdf_streams::{assemble_pdf_with_images, decode_image_for_pdf, encode_utf16be_hex, parse_rgb, PdfImageXObj};

const MM_TO_PT: f32 = 72.0 / 25.4;

pub fn write_pdf_file(doc: &Document, path: impl AsRef<Path>) -> Result<()> {
    let bytes = write_pdf_bytes(doc);
    fs::write(path, bytes)?;
    Ok(())
}

pub fn write_pdf_bytes(doc: &Document) -> Vec<u8> {
    let (w_mm, h_mm) = if doc.page.landscape {
        (doc.page.height_mm, doc.page.width_mm)
    } else {
        (doc.page.width_mm, doc.page.height_mm)
    };
    let page_w = (w_mm * MM_TO_PT).max(200.0);
    let page_h = (h_mm * MM_TO_PT).max(280.0);
    let ml = (doc.page.margin_left_mm * MM_TO_PT).clamp(18.0, page_w * 0.35);
    let mr = (doc.page.margin_right_mm * MM_TO_PT).clamp(18.0, page_w * 0.35);
    let mt = (doc.page.margin_top_mm * MM_TO_PT).clamp(18.0, page_h * 0.35);
    let mb = (doc.page.margin_bottom_mm * MM_TO_PT).clamp(18.0, page_h * 0.35);
    let content_w = (page_w - ml - mr).max(120.0);
    let cols = doc.page.columns.clamp(1, 3) as usize;
    let col_gap = if cols >= 2 { (doc.page.col_gap_mm * MM_TO_PT).clamp(6.0, 48.0) } else { 0.0 };
    let col_w = ((content_w - col_gap * cols.saturating_sub(1) as f32) / cols as f32).max(80.0);
    let min_y = mb + 24.0;

    let mut page_streams: Vec<String> = Vec::new();
    let mut images: Vec<PdfImageXObj> = Vec::new();
    let mut page_footnotes: Vec<(usize, String)> = Vec::new();
    let mut cur = String::new();
    let mut col_idx = 0usize;
    let mut y = page_h - mt;
    let mut list_counter: usize = 0;
    let mut prev_list = ListKind::None;
    let mut global_fn_num = 0usize;

    let flush_page = |streams: &mut Vec<String>, s: &mut String, fns: &mut Vec<(usize, String)>| {
        render_footnotes(s, fns, ml, min_y, content_w);
        streams.push(std::mem::take(s));
        fns.clear();
    };
    let advance_col_or_page = |col_idx: &mut usize, y: &mut f32, streams: &mut Vec<String>, s: &mut String, fns: &mut Vec<(usize, String)>| {
        if *col_idx + 1 < cols {
            *col_idx += 1;
            *y = page_h - mt;
        } else {
            flush_page(streams, s, fns);
            *col_idx = 0;
            *y = page_h - mt;
        }
    };

    for block in &doc.blocks {
        let col_x = ml + (col_idx as f32) * (col_w + col_gap);
        match block {
            Block::PageBreak => {
                flush_page(&mut page_streams, &mut cur, &mut page_footnotes);
                col_idx = 0;
                y = page_h - mt;
            }
            Block::ColumnBreak => {
                advance_col_or_page(&mut col_idx, &mut y, &mut page_streams, &mut cur, &mut page_footnotes);
            }
            Block::HorizontalRule => {
                if y - 14.0 < min_y {
                    advance_col_or_page(&mut col_idx, &mut y, &mut page_streams, &mut cur, &mut page_footnotes);
                }
                let cx = ml + (col_idx as f32) * (col_w + col_gap);
                y -= 6.0;
                cur.push_str(&format!("q 0.55 0.60 0.67 RG 0.8 w {:.2} {:.2} m {:.2} {:.2} l S Q\n", cx, y, cx + col_w, y));
                y -= 8.0;
            }
            Block::Paragraph(p) => {
                if p.list_kind != ListKind::None {
                    list_counter = if p.list_kind == prev_list { list_counter + 1 } else { 0 };
                    prev_list = p.list_kind;
                } else {
                    prev_list = ListKind::None;
                }
                let primary = p.primary_style();
                let font_pt = primary.effective_font_size_pt().clamp(7.0, 36.0);
                let line_h = match p.line_spacing_kind {
                    LineSpacingKind::FixedPt | LineSpacingKind::AtLeastPt => (p.line_spacing_pct.max(8) as f32).max(font_pt * 1.15),
                    LineSpacingKind::Percent => (font_pt * (p.line_spacing_pct.max(100) as f32 / 100.0)).max(font_pt * 1.25),
                };
                let indent_pt = p.effective_left_indent_pt().clamp(0.0, col_w * 0.4);
                let prefix = p.list_kind.marker(list_counter);
                let avail_w = (col_w - indent_pt - p.right_indent_pt.max(0.0)).max(60.0);
                let wrapped = wrap_rich_lines(&prefix, &p.runs, avail_w, p.first_line_indent_pt);
                let has_fn = p.footnote.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
                if has_fn {
                    global_fn_num += 1;
                    page_footnotes.push((global_fn_num, p.footnote.clone().unwrap_or_default()));
                }
                y -= p.space_before_pt.max(0.0);
                let total_lines = wrapped.len();
                for (li, (line_segs, first_off)) in wrapped.into_iter().enumerate() {
                    let needed_h = line_h + if has_fn && li + 1 == total_lines { 18.0 } else { 0.0 };
                    if y - needed_h < min_y {
                        advance_col_or_page(&mut col_idx, &mut y, &mut page_streams, &mut cur, &mut page_footnotes);
                    }
                    let cx = ml + (col_idx as f32) * (col_w + col_gap) + indent_pt + first_off;
                    let line_w: f32 = line_segs.iter().map(|(txt, st)| est_styled_w(txt, st)).sum();
                    let row_w = (avail_w - first_off).max(40.0);
                    let x0 = match p.alignment {
                        Alignment::Center => cx + ((row_w - line_w) * 0.5).max(0.0),
                        Alignment::Right => cx + (row_w - line_w).max(0.0),
                        _ => cx,
                    };
                    y -= font_pt;
                    let mut x = x0;
                    let spread = if (p.alignment == Alignment::Distribute || p.alignment == Alignment::Divide) && row_w > line_w + 4.0 {
                        let chars_n: usize = line_segs.iter().map(|(s, _)| s.chars().count()).sum();
                        if chars_n > 1 { (row_w - line_w) / (chars_n - 1) as f32 } else { 0.0 }
                    } else if p.alignment == Alignment::Justify && li + 1 < total_lines && row_w > line_w + 4.0 {
                        let chars_n: usize = line_segs.iter().map(|(s, _)| s.chars().count()).sum();
                        if chars_n > 1 { ((row_w - line_w) / (chars_n - 1) as f32).min(4.0) } else { 0.0 }
                    } else {
                        0.0
                    };
                    for (txt, st) in &line_segs {
                        let seg_w = est_styled_w(txt, st) + spread * txt.chars().count() as f32;
                        emit_pdf_run(&mut cur, txt, st, x, y, seg_w, spread);
                        x += seg_w;
                    }
                    if has_fn && li + 1 == total_lines {
                        cur.push_str(&format!(
                            "BT /F1 7.0 Tf 0.11 0.51 0.82 rg {:.2} {:.2} Td {} Tj ET\n",
                            x + 1.5, y + font_pt * 0.35, encode_utf16be_hex(&format!("{global_fn_num})"))
                        ));
                    }
                    y -= (line_h - font_pt).max(2.0);
                }
                y -= p.space_after_pt.max(2.0) + if p.heading != HeadingLevel::Body { 3.0 } else { 0.0 };
            }
            Block::Table(t) => {
                let c_n = t.col_count().max(1);
                let weights = t.normalized_col_weights();
                let col_widths: Vec<f32> = (0..c_n).map(|i| col_w * weights.get(i).copied().unwrap_or(1.0 / c_n as f32)).collect();
                let col_xs: Vec<f32> = std::iter::once(0.0).chain(col_widths.iter().scan(0.0, |a, &w| { *a += w; Some(*a) })).collect();
                y -= 4.0;
                for (r_idx, row) in t.rows.iter().enumerate() {
                    let row_h = row.cells.iter().enumerate().filter(|(_, c)| !c.hidden).map(|(ci, cell)| {
                        let ce = (ci + cell.col_span.max(1) as usize).min(c_n);
                        let cw = (col_xs[ce] - col_xs[ci] - 8.0).max(20.0);
                        let st = cell.to_char_style();
                        let lines = wrap_pdf_lines(&cell.text, st.effective_font_size_pt(), cw).len().max(1);
                        (lines as f32 * (st.effective_font_size_pt() * 1.35) + 8.0) / cell.row_span.max(1) as f32
                    }).fold(20.0_f32, f32::max);
                    if y - row_h < min_y {
                        advance_col_or_page(&mut col_idx, &mut y, &mut page_streams, &mut cur, &mut page_footnotes);
                    }
                    let rx0 = ml + (col_idx as f32) * (col_w + col_gap);
                    for (c_idx, cell) in row.cells.iter().enumerate().take(c_n) {
                        if cell.hidden { continue; }
                        let ce = (c_idx + cell.col_span.max(1) as usize).min(c_n);
                        let cw = col_xs[ce] - col_xs[c_idx];
                        let rs_h = row_h * cell.row_span.max(1) as f32;
                        let cx = rx0 + col_xs[c_idx];
                        if let Some(bg) = &cell.bg_color {
                            let (r, g, b) = parse_rgb(bg);
                            cur.push_str(&format!("q {r:.3} {g:.3} {b:.3} rg {cx:.2} {:.2} {cw:.2} {rs_h:.2} re f Q\n", y - rs_h));
                        } else if cell.is_header {
                            cur.push_str(&format!("q 0.90 0.94 0.99 rg {cx:.2} {:.2} {cw:.2} {rs_h:.2} re f Q\n", y - rs_h));
                        }
                        let (br, bgc, bb) = cell.border_color.as_deref().map(parse_rgb).unwrap_or((0.55, 0.62, 0.72));
                        cur.push_str(&format!("q {br:.3} {bgc:.3} {bb:.3} RG 0.6 w {cx:.2} {:.2} {cw:.2} {rs_h:.2} re S Q\n", y - rs_h));
                        let st = cell.to_char_style();
                        let fpt = st.effective_font_size_pt().clamp(7.0, 24.0);
                        let clines = wrap_pdf_lines(&cell.text, fpt, (cw - 8.0).max(16.0));
                        let block_h = clines.len() as f32 * (fpt * 1.32);
                        let top_off = match cell.vert_align {
                            VertAlign::Top => 4.0,
                            VertAlign::Middle => ((rs_h - block_h) * 0.5).max(3.0),
                            VertAlign::Bottom => (rs_h - block_h - 3.0).max(3.0),
                        };
                        for (li, line) in clines.iter().enumerate() {
                            if li as f32 * fpt * 1.32 > rs_h { break; }
                            let lw = est_styled_w(line, &st);
                            let lx = match cell.alignment {
                                Alignment::Center => cx + ((cw - lw) * 0.5).max(3.0),
                                Alignment::Right => cx + (cw - lw - 4.0).max(3.0),
                                _ => cx + 4.0,
                            };
                            let ly = y - top_off - fpt - li as f32 * (fpt * 1.32);
                            emit_pdf_run(&mut cur, line, &st, lx, ly, lw, 0.0);
                        }
                    }
                    let _ = r_idx;
                    y -= row_h;
                }
                y -= 6.0;
            }
            Block::TextBox(tb) => {
                let lines = wrap_pdf_lines(&tb.text, 9.5, (col_w - 16.0).max(40.0));
                let box_h = (26.0 + lines.len() as f32 * 13.0).clamp(42.0, 260.0);
                if y - box_h < min_y {
                    advance_col_or_page(&mut col_idx, &mut y, &mut page_streams, &mut cur, &mut page_footnotes);
                }
                let cx = ml + (col_idx as f32) * (col_w + col_gap);
                let (fr, fg, fb) = parse_rgb(&tb.fill_color);
                let (sr, sg, sb) = parse_rgb(&tb.border_color);
                cur.push_str(&format!("q {fr:.3} {fg:.3} {fb:.3} rg {sr:.3} {sg:.3} {sb:.3} RG 1.0 w {cx:.2} {:.2} {col_w:.2} {box_h:.2} re B Q\n", y - box_h));
                cur.push_str(&format!("BT /F1 10.5 Tf {sr:.3} {sg:.3} {sb:.3} rg {:.2} {:.2} Td {} Tj ET\n", cx + 8.0, y - 16.0, encode_utf16be_hex(&tb.title)));
                for (li, ln) in lines.iter().enumerate() {
                    emit_pdf_run(&mut cur, ln, &tb.text_style, cx + 8.0, y - 30.0 - li as f32 * 13.0, col_w - 16.0, 0.0);
                }
                y -= box_h + 8.0;
            }
            Block::Shape(sh) => {
                let sh_w = (sh.width_mm * MM_TO_PT).min(col_w).max(50.0);
                let sh_h = (sh.height_mm * MM_TO_PT).clamp(24.0, 140.0);
                if y - sh_h < min_y {
                    advance_col_or_page(&mut col_idx, &mut y, &mut page_streams, &mut cur, &mut page_footnotes);
                }
                let cx = ml + (col_idx as f32) * (col_w + col_gap);
                let x = match sh.alignment {
                    BlockAlign::Left => cx,
                    BlockAlign::Right => cx + (col_w - sh_w).max(0.0),
                    BlockAlign::Center => cx + ((col_w - sh_w) * 0.5).max(0.0),
                };
                emit_pdf_shape(&mut cur, sh.kind, x, y - sh_h, sh_w, sh_h, &sh.fill_color, &sh.stroke_color);
                if !sh.text.is_empty() {
                    let tw = est_styled_w(&sh.text, &sh.text_style);
                    let tx = x + ((sh_w - tw) * 0.5).max(6.0);
                    emit_pdf_run(&mut cur, &sh.text, &sh.text_style, tx, y - sh_h * 0.55, tw, 0.0);
                }
                y -= sh_h + 8.0;
            }
            Block::Image(im) => {
                let target_w = (im.width_mm * MM_TO_PT).min(col_w).max(40.0);
                let xobj_opt = decode_image_for_pdf(&im.bytes);
                let target_h = if let Some(ref xo) = xobj_opt {
                    (target_w * (xo.height as f32 / xo.width.max(1) as f32)).clamp(24.0, 320.0)
                } else {
                    32.0
                };
                if y - target_h - 14.0 < min_y {
                    advance_col_or_page(&mut col_idx, &mut y, &mut page_streams, &mut cur, &mut page_footnotes);
                }
                let cx = ml + (col_idx as f32) * (col_w + col_gap);
                let ix = match im.alignment {
                    BlockAlign::Left => cx,
                    BlockAlign::Right => cx + (col_w - target_w).max(0.0),
                    BlockAlign::Center => cx + ((col_w - target_w) * 0.5).max(0.0),
                };
                if let Some(xo) = xobj_opt {
                    images.push(xo);
                    let im_id = images.len();
                    cur.push_str(&format!("q {target_w:.2} 0 0 {target_h:.2} {ix:.2} {:.2} cm /Im{im_id} Do Q\n", y - target_h));
                } else {
                    cur.push_str(&format!("q 0.95 0.96 0.98 rg 0.6 0.65 0.72 RG 0.8 w {ix:.2} {:.2} {target_w:.2} {target_h:.2} re B Q\n", y - target_h));
                }
                if !im.caption.is_empty() {
                    cur.push_str(&format!("BT /F1 8.5 Tf 0.35 0.40 0.48 rg {ix:.2} {:.2} Td {} Tj ET\n", y - target_h - 11.0, encode_utf16be_hex(&im.caption)));
                    y -= target_h + 18.0;
                } else {
                    y -= target_h + 8.0;
                }
            }
        }
        let _ = col_x;
    }
    if !cur.is_empty() || page_streams.is_empty() {
        flush_page(&mut page_streams, &mut cur, &mut page_footnotes);
    }

    let total_pages = page_streams.len();
    for (idx, stream) in page_streams.iter_mut().enumerate() {
        let pnum = doc.page.page_num_start.max(1) as usize + idx;
        if cols > 1 && doc.page.col_divider_line {
            for ci in 1..cols {
                let dx = ml + ci as f32 * col_w + (ci as f32 - 0.5) * col_gap;
                stream.push_str(&format!("q 0.72 0.75 0.80 RG 0.5 w {dx:.2} {mb:.2} m {dx:.2} {:.2} l S Q\n", page_h - mt));
            }
        }
        if doc.page.page_border {
            stream.push_str(&format!("q 0.3 0.35 0.45 RG 0.8 w 14 14 {:.2} {:.2} re S Q\n", page_w - 28.0, page_h - 28.0));
        }
        if !doc.page.header_text.is_empty() {
            stream.push_str(&format!("BT /F1 8.5 Tf 0.4 0.45 0.55 rg {ml:.2} {:.2} Td {} Tj ET\n", page_h - mt * 0.55, encode_utf16be_hex(&doc.page.header_text)));
        }
        if !doc.page.footer_text.is_empty() {
            stream.push_str(&format!("BT /F1 8.5 Tf 0.4 0.45 0.55 rg {ml:.2} {:.2} Td {} Tj ET\n", mb * 0.55, encode_utf16be_hex(&doc.page.footer_text)));
        }
        let pos = doc.page.page_number_pos.resolve_side(pnum);
        if pos != PageNumberPos::None {
            let lbl = doc.page.page_num_format.format_num(pnum, doc.page.page_num_dash);
            let px = match pos {
                PageNumberPos::TopLeft | PageNumberPos::BottomLeft => ml,
                PageNumberPos::TopRight | PageNumberPos::BottomRight => page_w - mr - 36.0,
                _ => page_w * 0.5 - 18.0,
            };
            let py = if pos.is_top() { page_h - mt * 0.55 } else { mb * 0.45 };
            let _ = total_pages;
            stream.push_str(&format!("BT /F1 8.5 Tf 0.35 0.4 0.5 rg {px:.2} {py:.2} Td {} Tj ET\n", encode_utf16be_hex(&lbl)));
        }
    }

    assemble_pdf_with_images(&page_streams, &images, page_w, page_h)
}
