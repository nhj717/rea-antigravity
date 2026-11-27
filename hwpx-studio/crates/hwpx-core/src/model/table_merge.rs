use super::table::Table;
use super::table_cell::{TableCell, TableRow};

impl Table {
    /// Merges the rectangular cell region `[r1..=r2, c1..=c2]` into `(r_lo, c_lo)`.
    /// Rejects single-cell, out-of-bounds, or partially-overlapping external spans.
    pub fn merge_rect(&mut self, r1: usize, c1: usize, r2: usize, c2: usize) -> bool {
        let r_lo = r1.min(r2);
        let r_hi = r1.max(r2);
        let c_lo = c1.min(c2);
        let c_hi = c1.max(c2);
        if r_lo == r_hi && c_lo == c_hi {
            return false;
        }
        if r_hi >= self.rows.len() {
            return false;
        }
        for r in r_lo..=r_hi {
            if c_hi >= self.rows[r].cells.len() {
                return false;
            }
        }
        if self.rows[r_lo].cells[c_lo].hidden {
            return false;
        }

        // Verify strict rectangular closure: every anchor intersecting the rect must lie wholly within it.
        for (ar, row) in self.rows.iter().enumerate() {
            for (ac, cell) in row.cells.iter().enumerate() {
                if cell.hidden {
                    continue;
                }
                let ar_end = ar + cell.row_span.max(1) as usize - 1;
                let ac_end = ac + cell.col_span.max(1) as usize - 1;
                let intersects = ar <= r_hi && ar_end >= r_lo && ac <= c_hi && ac_end >= c_lo;
                if intersects {
                    let contained = ar >= r_lo && ar_end <= r_hi && ac >= c_lo && ac_end <= c_hi;
                    if !contained {
                        return false;
                    }
                }
            }
        }

        let mut visible_count = 0usize;
        let mut texts: Vec<String> = Vec::new();
        for r in r_lo..=r_hi {
            for c in c_lo..=c_hi {
                let cell = &self.rows[r].cells[c];
                if !cell.hidden {
                    visible_count += 1;
                    let trimmed = cell.text.trim();
                    if !trimmed.is_empty() {
                        texts.push(trimmed.to_string());
                    }
                }
            }
        }
        if visible_count < 2 {
            return false;
        }

        let joined = texts.join("\n");
        let new_rs = (r_hi - r_lo + 1) as u32;
        let new_cs = (c_hi - c_lo + 1) as u32;
        for r in r_lo..=r_hi {
            for c in c_lo..=c_hi {
                let cell = &mut self.rows[r].cells[c];
                if r == r_lo && c == c_lo {
                    cell.text = joined.clone();
                    cell.row_span = new_rs;
                    cell.col_span = new_cs;
                    cell.hidden = false;
                } else {
                    cell.hidden = true;
                    cell.row_span = 1;
                    cell.col_span = 1;
                    cell.text.clear();
                }
            }
        }
        true
    }

    /// Merges cell `(r, c)` with the visible cell directly below it when `col_span` matches.
    pub fn merge_down(&mut self, r: usize, c: usize) -> bool {
        let Some(cell) = self.rows.get(r).and_then(|row| row.cells.get(c)) else {
            return false;
        };
        if cell.hidden {
            return false;
        }
        let rs = cell.row_span.max(1) as usize;
        let cs = cell.col_span.max(1) as usize;
        let next_r = r + rs;
        let Some(next_cell) = self.rows.get(next_r).and_then(|row| row.cells.get(c)) else {
            return false;
        };
        if next_cell.hidden || next_cell.col_span.max(1) as usize != cs {
            return false;
        }
        let next_rs = next_cell.row_span.max(1) as usize;
        self.merge_rect(r, c, next_r + next_rs - 1, c + cs - 1)
    }

    /// Merges cell `(r, c)` with the next visible cell to its right (`M` key / 셀 합치기).
    pub fn merge_right(&mut self, r: usize, c: usize) -> bool {
        let Some(row) = self.rows.get(r) else {
            return false;
        };
        if c >= row.cells.len() || row.cells[c].hidden {
            return false;
        }
        let span = row.cells[c].col_span.max(1) as usize;
        let rs = row.cells[c].row_span.max(1) as usize;
        let next_c = c + span;
        if next_c >= row.cells.len() || row.cells[next_c].hidden {
            return false;
        }
        let next_rs = row.cells[next_c].row_span.max(1) as usize;
        if rs != next_rs {
            return false;
        }
        let next_span = row.cells[next_c].col_span.max(1) as usize;
        if rs > 1 {
            return self.merge_rect(r, c, r + rs - 1, next_c + next_span - 1);
        }
        let row = &mut self.rows[r];
        let next_text = row.cells[next_c].text.trim().to_string();
        row.cells[next_c].hidden = true;
        row.cells[next_c].col_span = 1;
        row.cells[next_c].row_span = 1;
        row.cells[next_c].text.clear();

        row.cells[c].col_span = (span + next_span) as u32;
        if !next_text.is_empty() {
            if !row.cells[c].text.trim().is_empty() {
                row.cells[c].text.push(' ');
            }
            row.cells[c].text.push_str(&next_text);
        }
        true
    }

    /// Splits a previously merged cell `(r, c)` back into individual 1x1 cells (`S` key / 셀 나누기).
    pub fn split_cell(&mut self, r: usize, c: usize) -> bool {
        let Some(cell) = self.rows.get(r).and_then(|row| row.cells.get(c)) else {
            return false;
        };
        if cell.hidden {
            return false;
        }
        let cs = cell.col_span.max(1) as usize;
        let rs = cell.row_span.max(1) as usize;
        if cs <= 1 && rs <= 1 {
            return false;
        }
        let r_end = (r + rs).min(self.rows.len());
        for rr in r..r_end {
            let c_end = (c + cs).min(self.rows[rr].cells.len());
            for cc in c..c_end {
                self.rows[rr].cells[cc].hidden = false;
                self.rows[rr].cells[cc].col_span = 1;
                self.rows[rr].cells[cc].row_span = 1;
            }
        }
        true
    }

    /// Splits cell `(r, c)` into `sub_rows` x `sub_cols` cells while preserving rectangular grid invariants!
    pub fn split_cell_grid(&mut self, r: usize, c: usize, sub_rows: usize, sub_cols: usize) -> bool {
        let sr = sub_rows.clamp(1, 10);
        let sc = sub_cols.clamp(1, 10);
        if sr == 1 && sc == 1 {
            return self.split_cell(r, c);
        }
        let Some(anchor) = self.rows.get(r).and_then(|row| row.cells.get(c)).cloned() else {
            return false;
        };
        if anchor.hidden {
            return false;
        }
        let _ = self.split_cell(r, c);
        let cur_rs = anchor.row_span.max(1) as usize;
        let cur_cs = anchor.col_span.max(1) as usize;
        if cur_rs > 1 && sr == cur_rs && sc == 1 {
            return true;
        }
        if cur_cs > 1 && sc == cur_cs && sr == 1 {
            return true;
        }

        // Insert additional columns for the target cell, splitting col_weights cleanly
        if sc > 1 {
            self.ensure_col_weights();
            let orig_w = self.col_weights.get(c).copied().unwrap_or(1.0);
            let sub_w = (orig_w / sc as f32).max(0.2);
            self.col_weights[c] = sub_w;
            for add_i in 1..sc {
                self.col_weights.insert(c + add_i, sub_w);
            }
            let r_cnt = self.rows.len();
            for rr in 0..r_cnt {
                let is_target_row = rr == r;
                // Expand any horizontal span crossing `c` cleanly
                if !is_target_row {
                    for ac in 0..=c.min(self.rows[rr].cells.len().saturating_sub(1)) {
                        let c_cell = &mut self.rows[rr].cells[ac];
                        if !c_cell.hidden && ac + c_cell.col_span.max(1) as usize > c {
                            c_cell.col_span += (sc - 1) as u32;
                            break;
                        }
                    }
                }
                for add_i in 1..sc {
                    let mut nc = TableCell::text("");
                    nc.hidden = !is_target_row;
                    nc.is_header = is_target_row && anchor.is_header;
                    nc.bold = is_target_row && anchor.bold;
                    self.rows[rr].cells.insert(c + add_i, nc);
                }
            }
        }

        // Insert additional rows for the target cell(s), extending sibling row_spans cleanly
        if sr > 1 {
            let cols = self.col_count().max(1);
            let span_end_c = (c + sc).min(cols);
            for _add_r in 1..sr {
                let mut new_cells: Vec<TableCell> = (0..cols).map(|_| TableCell::text("")).collect();
                for ac in 0..cols {
                    if ac >= c && ac < span_end_c {
                        continue;
                    }
                    // Find anchor in or above row `r` covering column `ac`
                    for ar in (0..=r).rev() {
                        if ac < self.rows[ar].cells.len() && !self.rows[ar].cells[ac].hidden {
                            let ars = self.rows[ar].cells[ac].row_span.max(1) as usize;
                            if ar + ars > r {
                                self.rows[ar].cells[ac].row_span = (ars + 1) as u32;
                                new_cells[ac].hidden = true;
                            }
                            break;
                        }
                    }
                }
                for tc in c..span_end_c {
                    new_cells[tc].hidden = false;
                    new_cells[tc].is_header = anchor.is_header;
                    new_cells[tc].bold = anchor.bold;
                }
                self.rows.insert(r + 1, TableRow { cells: new_cells });
            }
        }
        true
    }

}
