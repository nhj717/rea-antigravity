use quick_xml::events::BytesStart;

use crate::model::{
    hwpunit_to_mm, Alignment, PageNumberFormat, PageNumberPos, PageSettings, Table, TableCell,
    TableRow, TableStylePreset,
};

use super::xml_utils::{get_attr, parse_attr, ParsedHeader};

pub(super) type RawCell = (Option<(usize, usize)>, Option<u32>, TableCell);

pub(super) fn build_table_grid(
    declared_rows: usize,
    declared_cols: usize,
    style: TableStylePreset,
    raw_rows: Vec<Vec<RawCell>>,
) -> Table {
    let mut num_rows = declared_rows.max(raw_rows.len());
    let mut num_cols = declared_cols;
    for (r_idx, row) in raw_rows.iter().enumerate() {
        let mut fallback_span_sum = 0usize;
        for (addr, _, cell) in row {
            let rs = cell.row_span.max(1) as usize;
            let cs = cell.col_span.max(1) as usize;
            if let Some((ra, ca)) = *addr {
                num_rows = num_rows.max(ra + rs);
                num_cols = num_cols.max(ca + cs);
            } else {
                num_rows = num_rows.max(r_idx + rs);
                fallback_span_sum += cs;
            }
        }
        num_cols = num_cols.max(fallback_span_sum);
    }
    if num_rows == 0 || num_cols == 0 {
        return Table {
            style,
            col_weights: Vec::new(),
            rows: Vec::new(),
        };
    }

    let mut grid: Vec<Vec<TableCell>> = (0..num_rows)
        .map(|_| (0..num_cols).map(|_| TableCell::text("")).collect())
        .collect();
    let mut occupied: Vec<Vec<bool>> = vec![vec![false; num_cols]; num_rows];
    let mut is_anchor: Vec<Vec<bool>> = vec![vec![false; num_cols]; num_rows];
    let mut col_w_samples: Vec<Option<u32>> = vec![None; num_cols];

    for (r_fallback, row) in raw_rows.into_iter().enumerate() {
        for (addr, cell_w_hu, mut cell) in row {
            let (r, c) = match addr {
                Some((ra, ca)) => (ra, ca),
                None => {
                    let next_c = occupied
                        .get(r_fallback)
                        .and_then(|occ| occ.iter().position(|&used| !used))
                        .unwrap_or(num_cols);
                    (r_fallback, next_c)
                }
            };
            let rs = cell.row_span.max(1) as usize;
            let cs = cell.col_span.max(1) as usize;
            let need_rows = r + rs;
            let need_cols = c + cs;
            if need_cols > num_cols {
                let extra = need_cols - num_cols;
                for row_cells in &mut grid {
                    row_cells.extend((0..extra).map(|_| TableCell::text("")));
                }
                for occ_row in &mut occupied {
                    occ_row.resize(need_cols, false);
                }
                for anc_row in &mut is_anchor {
                    anc_row.resize(need_cols, false);
                }
                col_w_samples.resize(need_cols, None);
                num_cols = need_cols;
            }
            if need_rows > num_rows {
                let extra = need_rows - num_rows;
                grid.extend((0..extra).map(|_| (0..num_cols).map(|_| TableCell::text("")).collect()));
                occupied.extend((0..extra).map(|_| vec![false; num_cols]));
                is_anchor.extend((0..extra).map(|_| vec![false; num_cols]));
                num_rows = need_rows;
            }
            if cs == 1 {
                if let Some(w) = cell_w_hu.filter(|&w| w > 0) {
                    col_w_samples[c].get_or_insert(w);
                }
            }
            cell.row_span = rs as u32;
            cell.col_span = cs as u32;
            cell.hidden = false;
            grid[r][c] = cell;
            occupied[r][c] = true;
            is_anchor[r][c] = true;
            for rr in r..(r + rs) {
                for cc in c..(c + cs) {
                    if rr == r && cc == c {
                        continue;
                    }
                    if !is_anchor[rr][cc] {
                        let mut hidden_cell = TableCell::text("");
                        hidden_cell.hidden = true;
                        grid[rr][cc] = hidden_cell;
                        occupied[rr][cc] = true;
                    }
                }
            }
        }
    }

    let known: Vec<u32> = col_w_samples.iter().flatten().copied().collect();
    let col_weights = if !known.is_empty() {
        let avg = (known.iter().map(|&w| w as f32).sum::<f32>() / known.len() as f32).max(1.0);
        let raw: Vec<f32> = col_w_samples
            .iter()
            .map(|o| o.map(|w| w as f32).unwrap_or(avg))
            .collect();
        let sum: f32 = raw.iter().sum::<f32>().max(1.0);
        raw.into_iter().map(|w| (w / sum) * num_cols as f32).collect()
    } else {
        vec![1.0; num_cols]
    };

    Table {
        style,
        col_weights,
        rows: grid.into_iter().map(|cells| TableRow { cells }).collect(),
    }
}

pub(super) fn apply_page_num_attrs(e: &BytesStart<'_>, p: &mut PageSettings) {
    if let Some(pos) = get_attr(e, b"pos") {
        p.page_number_pos = PageNumberPos::from_hwpx(&pos);
    }
    if let Some(ft) = get_attr(e, b"formatType") {
        p.page_num_format = PageNumberFormat::from_hwpx(&ft);
    }
    if let Some(sc) = get_attr(e, b"sideChar") {
        p.page_num_dash = sc.contains('-');
    }
}

pub(super) fn apply_page_border_fill_attrs(
    e: &BytesStart<'_>,
    header: &ParsedHeader,
    p: &mut PageSettings,
) {
    if let Some(id) = parse_attr::<usize>(e, b"borderFillIDRef") {
        if id == 2 {
            p.page_border = true;
        } else if id >= 7 {
            if let Some((border, fill)) = header.border_fills.get(&id) {
                p.page_border = border.is_some();
                if let Some(bg) = fill {
                    p.paper_tint = bg.clone();
                }
            }
        }
    }
}

pub(super) fn apply_margin_attrs(e: &BytesStart<'_>, p: &mut PageSettings) {
    if let Some(v) = parse_attr(e, b"left") {
        p.margin_left_mm = hwpunit_to_mm(v);
    }
    if let Some(v) = parse_attr(e, b"right") {
        p.margin_right_mm = hwpunit_to_mm(v);
    }
    if let Some(v) = parse_attr(e, b"top") {
        p.margin_top_mm = hwpunit_to_mm(v);
    }
    if let Some(v) = parse_attr(e, b"bottom") {
        p.margin_bottom_mm = hwpunit_to_mm(v);
    }
    if let Some(v) = parse_attr(e, b"header") {
        p.header_mm = hwpunit_to_mm(v);
    }
    if let Some(v) = parse_attr(e, b"footer") {
        p.footer_mm = hwpunit_to_mm(v);
    }
    if let Some(v) = parse_attr(e, b"gutter") {
        p.gutter_mm = hwpunit_to_mm(v);
    }
}

pub(super) fn new_cell_with_header(
    is_header: bool,
    bg_color: Option<String>,
    border_color: Option<String>,
) -> TableCell {
    TableCell {
        is_header,
        bold: is_header,
        alignment: if is_header {
            Alignment::Center
        } else {
            Alignment::Left
        },
        bg_color,
        border_color,
        ..TableCell::text("")
    }
}
