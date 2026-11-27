use crate::model::{Alignment, CharStyle, Table, TableCell, TableRow, TableStylePreset};

use super::doc_info::HwpDocInfo;
use super::records::{
    u16_le, u32_le, HwpRecord, HWPTAG_LIST_HEADER, HWPTAG_PARA_CHAR_SHAPE, HWPTAG_PARA_HEADER,
    HWPTAG_PARA_TEXT, HWPTAG_TABLE,
};
use super::section::decode_para_text;

#[derive(Default)]
struct HwpCellParsed {
    coord: Option<(usize, usize, usize, usize, u32, usize)>,
    lines: Vec<String>,
    align: Option<Alignment>,
    char_style: Option<CharStyle>,
}

pub(super) fn parse_table_subtree(
    records: &[HwpRecord<'_>],
    start: usize,
    ctrl_level: u16,
    doc_info: &HwpDocInfo,
) -> (Option<Table>, usize) {
    let mut rows_cnt = 0usize;
    let mut cols_cnt = 0usize;
    let mut parsed_cells: Vec<HwpCellParsed> = Vec::new();
    let mut cur_cell: Option<HwpCellParsed> = None;

    let mut j = start;
    while j < records.len() && records[j].level > ctrl_level {
        let rec = &records[j];
        match rec.tag_id {
            HWPTAG_TABLE if rows_cnt == 0 && rec.data.len() >= 8 => {
                rows_cnt = u16_le(rec.data, 4).unwrap_or(0) as usize;
                cols_cnt = u16_le(rec.data, 6).unwrap_or(0) as usize;
            }
            HWPTAG_LIST_HEADER if rec.level == ctrl_level + 1 => {
                if let Some(prev) = cur_cell.take() {
                    parsed_cells.push(prev);
                }
                let coord = if rec.data.len() >= 16 {
                    let col = u16_le(rec.data, 8).unwrap_or(0) as usize;
                    let row = u16_le(rec.data, 10).unwrap_or(0) as usize;
                    let col_span = u16_le(rec.data, 12).unwrap_or(1).max(1) as usize;
                    let row_span = u16_le(rec.data, 14).unwrap_or(1).max(1) as usize;
                    let width_hu = u32_le(rec.data, 16).unwrap_or(0);
                    let bf_id = u16_le(rec.data, 32).unwrap_or(0) as usize;
                    Some((row, col, col_span, row_span, width_hu, bf_id))
                } else {
                    None
                };
                cur_cell = Some(HwpCellParsed {
                    coord,
                    ..Default::default()
                });
            }
            HWPTAG_PARA_HEADER => {
                if let Some(ref mut c) = cur_cell {
                    if c.align.is_none() {
                        let pid = u16_le(rec.data, 8).unwrap_or(0) as usize;
                        if let Some(ps) = doc_info.para_shapes.get(pid) {
                            c.align = Some(ps.alignment);
                        }
                    }
                }
            }
            HWPTAG_PARA_CHAR_SHAPE => {
                if let Some(ref mut c) = cur_cell {
                    if c.char_style.is_none() && rec.data.len() >= 8 {
                        let cid = u32_le(rec.data, 4).unwrap_or(0) as usize;
                        if let Some(st) = doc_info.char_shapes.get(cid) {
                            c.char_style = Some(st.clone());
                        }
                    }
                }
            }
            HWPTAG_PARA_TEXT => {
                if let Some(ref mut c) = cur_cell {
                    let (txt, _) = decode_para_text(rec.data);
                    let trimmed = txt.trim_end_matches('\r').to_string();
                    if !trimmed.is_empty() || c.lines.is_empty() {
                        c.lines.push(trimmed);
                    }
                }
            }
            _ => {}
        }
        j += 1;
    }

    if let Some(prev) = cur_cell.take() {
        parsed_cells.push(prev);
    }

    if rows_cnt == 0 || cols_cnt == 0 {
        return (None, j);
    }

    let mut table_rows: Vec<TableRow> = (0..rows_cnt)
        .map(|r| TableRow {
            cells: (0..cols_cnt)
                .map(|_| {
                    if r == 0 {
                        TableCell::header("")
                    } else {
                        TableCell::text("")
                    }
                })
                .collect(),
        })
        .collect();
    let mut col_widths_hu = vec![0.0f32; cols_cnt];

    for (seq_idx, cell_parsed) in parsed_cells.into_iter().enumerate() {
        let (r, c, col_span, row_span, width_hu, bf_id) = match cell_parsed.coord {
            Some((rr, cc, cs, rs, w, bf)) if rr < rows_cnt && cc < cols_cnt => (rr, cc, cs, rs, w, bf),
            _ => (seq_idx / cols_cnt, seq_idx % cols_cnt, 1, 1, 0, 0),
        };
        if r < rows_cnt && c < cols_cnt {
            let cspan = col_span.min(cols_cnt - c).max(1);
            let rspan = row_span.min(rows_cnt - r).max(1);
            if width_hu > 0 {
                let per = width_hu as f32 / cspan as f32;
                for dc in 0..cspan {
                    if col_widths_hu[c + dc] == 0.0 {
                        col_widths_hu[c + dc] = per;
                    }
                }
            }
            let cell = &mut table_rows[r].cells[c];
            cell.text = cell_parsed.lines.join("\n");
            cell.col_span = cspan as u32;
            cell.row_span = rspan as u32;
            if let Some(al) = cell_parsed.align {
                cell.alignment = al;
            }
            if let Some(st) = cell_parsed.char_style {
                cell.apply_char_style(&st);
                if cell.is_header {
                    cell.bold = true;
                }
            }
            if let Some(bf) = bf_id.checked_sub(1).and_then(|idx| doc_info.border_fills.get(idx)) {
                cell.bg_color = bf.bg_color.clone();
                cell.border_color = bf.border_color.clone();
            }
            for dr in 0..rspan {
                for dc in 0..cspan {
                    if dr != 0 || dc != 0 {
                        table_rows[r + dr].cells[c + dc].hidden = true;
                    }
                }
            }
        }
    }

    let width_sum: f32 = col_widths_hu.iter().sum();
    let col_weights = if width_sum > 0.0 && col_widths_hu.iter().all(|&w| w > 0.0) {
        col_widths_hu
            .into_iter()
            .map(|w| (w / width_sum * cols_cnt as f32).clamp(0.15, cols_cnt as f32))
            .collect()
    } else {
        vec![1.0 / cols_cnt as f32; cols_cnt]
    };
    let tbl = Table {
        rows: table_rows,
        style: TableStylePreset::HancomBlue,
        col_weights,
    };
    (Some(tbl), j)
}
