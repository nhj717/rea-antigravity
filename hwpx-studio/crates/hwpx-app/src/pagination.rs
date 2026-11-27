use std::collections::HashMap;

use hwpx_core::{Block, Document, Paragraph, Table};

use crate::config::metrics::PX_PER_PT;
use crate::text_engine::is_hangul_or_cjk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockSlice {
    Full(usize),
    TableRows { block_idx: usize, row_start: usize, row_end: usize },
    ParaLines { block_idx: usize, line_start: usize, line_end: usize },
}

impl BlockSlice {
    pub fn block_idx(&self) -> usize {
        match *self { Self::Full(i) | Self::TableRows { block_idx: i, .. } | Self::ParaLines { block_idx: i, .. } => i }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageLayout {
    pub columns: Vec<Vec<usize>>,
    pub slice_cols: Vec<Vec<BlockSlice>>,
}

impl PageLayout {
    fn empty(cols: usize) -> Self {
        Self { columns: (0..cols.max(1)).map(|_| Vec::new()).collect(), slice_cols: (0..cols.max(1)).map(|_| Vec::new()).collect() }
    }
    pub fn contains_block(&self, block_idx: usize) -> bool { self.columns.iter().any(|col| col.contains(&block_idx)) }
    fn push_slice(&mut self, col_idx: usize, s: BlockSlice) {
        let bi = s.block_idx();
        if !self.columns[col_idx].contains(&bi) { self.columns[col_idx].push(bi); }
        self.slice_cols[col_idx].push(s);
    }
}

pub fn column_width(content_w: f32, cols: u8, col_gap: f32) -> f32 {
    let n = cols.clamp(1, 3) as usize;
    ((content_w - col_gap * n.saturating_sub(1) as f32) / n as f32).max(120.0)
}

#[cfg(test)]
pub fn paginate_document(
    doc: &Document, measured: &HashMap<usize, f32>, content_w: f32, page_body_h: f32, col_gap: f32, zoom: f32,
) -> Vec<PageLayout> {
    paginate_document_with_metrics(doc, measured, &HashMap::new(), content_w, page_body_h, col_gap, zoom)
}

/// Flows document blocks into pages and 1..=3 `NEWSPAPER` columns, supporting `ColumnBreak`
/// and splitting tall tables (row-by-row) and long paragraphs across column/page boundaries.
pub fn paginate_document_with_metrics(
    doc: &Document,
    measured: &HashMap<usize, f32>,
    para_metrics: &HashMap<usize, (usize, f32, f32)>,
    content_w: f32,
    page_body_h: f32,
    col_gap: f32,
    zoom: f32,
) -> Vec<PageLayout> {
    let cols = doc.page.columns.clamp(1, 3) as usize;
    let col_w = column_width(content_w, doc.page.columns, col_gap);
    let limit_h = page_body_h.max(120.0);

    let mut pages = vec![PageLayout::empty(cols)];
    let mut col_idx = 0usize;
    let mut cur_h = 0.0_f32;
    let advance_col = |pages: &mut Vec<PageLayout>, col_idx: &mut usize, cur_h: &mut f32| {
        if *col_idx + 1 < cols {
            *col_idx += 1;
        } else {
            pages.push(PageLayout::empty(cols));
            *col_idx = 0;
        }
        *cur_h = 0.0;
    };

    for (idx, block) in doc.blocks.iter().enumerate() {
        match block {
            Block::PageBreak => {
                pages.push(PageLayout::empty(cols));
                col_idx = 0;
                cur_h = 0.0;
            }
            Block::ColumnBreak => advance_col(&mut pages, &mut col_idx, &mut cur_h),
            Block::Table(t) if t.row_count() > 1 && !measured.contains_key(&idx) => {
                let row_hs = table_row_heights(t, col_w, zoom);
                let mut r0 = 0usize;
                while r0 < row_hs.len() {
                    let rem = limit_h - cur_h;
                    if !pages.last().unwrap().columns[col_idx].is_empty() && row_hs[r0] > rem {
                        advance_col(&mut pages, &mut col_idx, &mut cur_h);
                    }
                    let mut acc = 0.0_f32;
                    let mut r1 = r0;
                    while r1 < row_hs.len() {
                        let next_h = row_hs[r1];
                        if r1 > r0 && acc + next_h > (limit_h - cur_h) && can_break_table_at(t, r1) {
                            break;
                        }
                        acc += next_h;
                        r1 += 1;
                    }
                    let end = if r0 == 0 && r1 == row_hs.len() {
                        pages.last_mut().unwrap().push_slice(col_idx, BlockSlice::Full(idx));
                        row_hs.len()
                    } else {
                        pages.last_mut().unwrap().push_slice(col_idx, BlockSlice::TableRows { block_idx: idx, row_start: r0, row_end: r1 });
                        r1
                    };
                    cur_h += acc;
                    r0 = end;
                    if r0 < row_hs.len() { advance_col(&mut pages, &mut col_idx, &mut cur_h); }
                }
            }
            Block::Paragraph(p) => {
                let (total_l, lh, extra) = para_metrics
                    .get(&idx)
                    .copied()
                    .unwrap_or_else(|| estimate_para_lines(p, col_w, zoom));
                let total_h = total_l as f32 * lh + extra;
                let rem = limit_h - cur_h;
                if total_h <= rem || (pages.last().unwrap().columns[col_idx].is_empty() && total_h <= limit_h) {
                    pages.last_mut().unwrap().push_slice(col_idx, BlockSlice::Full(idx));
                    cur_h += total_h;
                } else if total_l <= 2 {
                    if !pages.last().unwrap().columns[col_idx].is_empty() {
                        advance_col(&mut pages, &mut col_idx, &mut cur_h);
                    }
                    pages.last_mut().unwrap().push_slice(col_idx, BlockSlice::Full(idx));
                    cur_h += total_h;
                } else {
                    if !pages.last().unwrap().columns[col_idx].is_empty() && lh + extra > rem {
                        advance_col(&mut pages, &mut col_idx, &mut cur_h);
                    }
                    let mut l0 = 0usize;
                    while l0 < total_l {
                        let avail_l = (((limit_h - cur_h - if l0 == 0 { extra } else { 0.0 }) / lh.max(10.0)).floor() as usize).max(1);
                        let l1 = (l0 + avail_l).min(total_l);
                        let slice = if l0 == 0 && l1 == total_l {
                            BlockSlice::Full(idx)
                        } else {
                            BlockSlice::ParaLines { block_idx: idx, line_start: l0, line_end: l1 }
                        };
                        pages.last_mut().unwrap().push_slice(col_idx, slice);
                        cur_h += (l1 - l0) as f32 * lh + if l0 == 0 { extra } else { 0.0 };
                        l0 = l1;
                        if l0 < total_l { advance_col(&mut pages, &mut col_idx, &mut cur_h); }
                    }
                }
            }
            _ => {
                let h = measured.get(&idx).copied().filter(|v| v.is_finite() && *v > 1.0)
                    .unwrap_or_else(|| estimate_block_height(block, col_w, zoom));
                if !pages.last().unwrap().columns[col_idx].is_empty() && cur_h + h > limit_h {
                    advance_col(&mut pages, &mut col_idx, &mut cur_h);
                }
                pages.last_mut().unwrap().push_slice(col_idx, BlockSlice::Full(idx));
                cur_h += h;
            }
        }
    }

    pages
}

/// Returns the 1-based page index containing `block_idx` (defaults to `1`).
pub fn page_of_block(pages: &[PageLayout], block_idx: usize) -> usize {
    pages
        .iter()
        .position(|p| p.contains_block(block_idx))
        .map(|i| i + 1)
        .unwrap_or(1)
}

pub fn estimate_block_height(block: &Block, col_w: f32, zoom: f32) -> f32 {
    let z = zoom.max(0.25);
    match block {
        Block::Paragraph(p) => estimate_para_height(p, col_w, z),
        Block::Table(t) => estimate_table_height(t, col_w, z),
        Block::Image(im) => {
            let px_per_mm = 3.55 * z;
            let w = (im.width_mm * px_per_mm).min(col_w - 8.0).max(40.0);
            w * 0.65 + 34.0 * z
        }
        Block::TextBox(tb) => {
            let inner_w = (col_w - 24.0).max(80.0);
            let title_h = 13.5 * z * 1.45;
            let body_lines = estimate_wrapped_lines(&tb.text, 12.5 * z, 1.0, inner_w);
            title_h + body_lines as f32 * (12.5 * z * 1.45) + 32.0 * z
        }
        Block::Shape(sh) => (sh.height_mm * 3.55 * z).clamp(42.0, 240.0) + 12.0 * z,
        Block::HorizontalRule => 16.0 * z,
        Block::PageBreak | Block::ColumnBreak => 0.0,
    }
}

fn estimate_para_lines(p: &Paragraph, col_w: f32, zoom: f32) -> (usize, f32, f32) {
    let primary = p.primary_style();
    let font_px = (primary.font_size_pt * PX_PER_PT * zoom).clamp(8.0, 64.0);
    let ratio = (primary.char_ratio as f32 / 100.0).clamp(0.5, 2.0);
    let line_h = (font_px * (p.line_spacing_pct.max(80) as f32 / 100.0)).max(font_px * 1.15);
    let indent_px = (p.effective_left_indent_pt() + p.right_indent_pt.max(0.0)) * PX_PER_PT * zoom;
    let avail_w = (col_w - indent_px).max(80.0);
    let lines = estimate_wrapped_lines(&p.plain_text(), font_px, ratio, avail_w);
    let spacing = (p.space_before_pt.max(0.0) + p.space_after_pt.max(0.0)) * PX_PER_PT * zoom;
    (lines, line_h, spacing)
}

fn estimate_para_height(p: &Paragraph, col_w: f32, zoom: f32) -> f32 {
    let (lines, line_h, spacing) = estimate_para_lines(p, col_w, zoom);
    lines as f32 * line_h + spacing
}

fn can_break_table_at(t: &Table, row_idx: usize) -> bool {
    if row_idx == 0 || row_idx >= t.rows.len() {
        return true;
    }
    !t.rows[..row_idx].iter().enumerate().any(|(r, row)| {
        row.cells.iter().any(|c| !c.hidden && r + c.row_span.max(1) as usize > row_idx)
    })
}

fn table_row_heights(t: &Table, col_w: f32, zoom: f32) -> Vec<f32> {
    let cols = t.col_count().max(1);
    let avg_cell_w = ((col_w - 4.0) / cols as f32 - 12.0).max(32.0);
    let min_row_h = 24.0 * zoom + 12.0;
    let line_h = 12.5 * zoom * 1.42;
    t.rows.iter().map(|row| {
        let mut rh = min_row_h;
        for cell in &row.cells {
            if cell.hidden || cell.row_span > 1 { continue; }
            let span_w = avg_cell_w * cell.col_span.max(1) as f32;
            let lines = estimate_wrapped_lines(&cell.text, 12.5 * zoom, 1.0, span_w);
            rh = rh.max(lines as f32 * line_h + 12.0);
        }
        rh
    }).collect()
}

fn estimate_table_height(t: &Table, col_w: f32, zoom: f32) -> f32 {
    let min_row_h = 24.0 * zoom + 12.0;
    let total: f32 = 10.0 * zoom + table_row_heights(t, col_w, zoom).into_iter().sum::<f32>();
    total.max(min_row_h + 8.0)
}

fn estimate_wrapped_lines(text: &str, font_px: f32, ratio: f32, avail_w: f32) -> usize {
    if text.is_empty() {
        return 1;
    }
    let mut total_lines = 0usize;
    for seg in text.split('\n') {
        let mut seg_w = 0.0_f32;
        for ch in seg.chars() {
            let advance = if is_hangul_or_cjk(ch) {
                font_px * 0.96
            } else {
                font_px * 0.54
            };
            seg_w += advance * ratio;
        }
        total_lines += ((seg_w / avail_w.max(32.0)).ceil() as usize).max(1);
    }
    total_lines.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hwpx_core::{Paragraph, Table};

    #[test]
    fn auto_multipage_overflow_without_page_break() {
        let mut doc = Document::empty();
        doc.blocks = (0..32).map(|i| Block::Paragraph(Paragraph::new_text(format!("자동 페이지 넘김 문단 {i}")))).collect();
        let measured: HashMap<usize, f32> = (0..32).map(|i| (i, 40.0)).collect();
        let pm: HashMap<usize, (usize, f32, f32)> = (0..32).map(|i| (i, (1, 40.0, 0.0))).collect();
        let pages = paginate_document_with_metrics(&doc, &measured, &pm, 520.0, 200.0, 0.0, 1.0);
        assert_eq!(pages.len(), 7);
        assert_eq!(pages[0].columns[0], vec![0, 1, 2, 3, 4]);
        assert_eq!(pages[6].columns[0], vec![30, 31]);
        assert_eq!((page_of_block(&pages, 0), page_of_block(&pages, 5), page_of_block(&pages, 31)), (1, 2, 7));
    }

    #[test]
    fn explicit_page_break_starts_new_page() {
        let mut doc = Document::empty();
        doc.blocks = vec![Block::Paragraph(Paragraph::new_text("첫 번째 쪽")), Block::PageBreak, Block::Paragraph(Paragraph::new_text("두 번째 쪽"))];
        let pages = paginate_document(&doc, &HashMap::new(), 520.0, 700.0, 0.0, 1.0);
        assert_eq!(pages.len(), 2);
        assert_eq!((pages[0].columns[0].as_slice(), pages[1].columns[0].as_slice()), ([0].as_slice(), [2].as_slice()));
        assert_eq!((page_of_block(&pages, 0), page_of_block(&pages, 2)), (1, 2));
    }

    #[test]
    fn newspaper_2col_and_3col_distribution_and_tall_block_safety() {
        let mut doc2 = Document::empty();
        doc2.page.columns = 2;
        doc2.blocks = (0..7).map(|i| Block::Paragraph(Paragraph::new_text(format!("2단 문단 {i}")))).collect();
        let m2: HashMap<usize, f32> = (0..7).map(|i| (i, 60.0)).collect();
        let pm2: HashMap<usize, (usize, f32, f32)> = (0..7).map(|i| (i, (1, 60.0, 0.0))).collect();
        let pages2 = paginate_document_with_metrics(&doc2, &m2, &pm2, 540.0, 150.0, 18.0, 1.0);
        assert_eq!((pages2.len(), pages2[0].columns.len()), (2, 2));
        assert_eq!(pages2[0].columns[0], vec![0, 1]);
        assert_eq!(pages2[0].columns[1], vec![2, 3]);
        assert_eq!(pages2[1].columns[0], vec![4, 5]);
        assert_eq!(pages2[1].columns[1], vec![6]);

        let mut doc3 = Document::empty();
        doc3.page.columns = 3;
        doc3.blocks = vec![Block::Paragraph(Paragraph::new_text("A")), Block::Paragraph(Paragraph::new_text("B")), Block::Table(Table::new(4, 2)), Block::Paragraph(Paragraph::new_text("C"))];
        let mut m3 = HashMap::from([(0, 100.0), (1, 100.0), (2, 999.0), (3, 100.0)]);
        let pm3 = HashMap::from([(0, (1, 100.0, 0.0)), (1, (1, 100.0, 0.0)), (3, (1, 100.0, 0.0))]);
        let _ = &mut m3;
        let pages3 = paginate_document_with_metrics(&doc3, &m3, &pm3, 600.0, 150.0, 16.0, 1.0);
        assert_eq!((pages3.len(), pages3[0].columns.len()), (2, 3));
        assert_eq!((pages3[0].columns[0].as_slice(), pages3[0].columns[1].as_slice(), pages3[0].columns[2].as_slice(), pages3[1].columns[0].as_slice()), ([0].as_slice(), [1].as_slice(), [2].as_slice(), [3].as_slice()));
    }
}
