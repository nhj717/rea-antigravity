use super::table::Table;
use super::table_cell::{TableCell, TableRow};

impl Table {
    /// Inserts a row immediately above row `r`, preserving crossing vertical `row_span`s.
    pub fn insert_row_above(&mut self, r: usize) -> bool {
        if self.rows.is_empty() || r >= self.rows.len() {
            return false;
        }
        self.insert_row_preserving_spans(r)
    }

    /// Inserts a row immediately below row `r`, preserving crossing vertical `row_span`s.
    pub fn insert_row_below(&mut self, r: usize) -> bool {
        if self.rows.is_empty() || r >= self.rows.len() {
            return false;
        }
        self.insert_row_preserving_spans(r + 1)
    }

    fn insert_row_preserving_spans(&mut self, insert_at: usize) -> bool {
        let cols = self.col_count().max(1);
        let mut new_cells: Vec<TableCell> = (0..cols).map(|_| TableCell::text("")).collect();

        if insert_at > 0 && insert_at < self.rows.len() {
            for ar in 0..insert_at {
                let row_len = self.rows[ar].cells.len();
                for ac in 0..row_len {
                    if self.rows[ar].cells[ac].hidden {
                        continue;
                    }
                    let rs = self.rows[ar].cells[ac].row_span.max(1) as usize;
                    if ar + rs > insert_at {
                        let cs = self.rows[ar].cells[ac].col_span.max(1) as usize;
                        self.rows[ar].cells[ac].row_span = (rs + 1) as u32;
                        for cc in ac..(ac + cs).min(cols) {
                            new_cells[cc].hidden = true;
                        }
                    }
                }
            }
        }

        self.rows.insert(insert_at, TableRow { cells: new_cells });
        true
    }

    /// Deletes row `r`, relocating any `row_span > 1` anchors on row `r` down to `r + 1`
    /// and shrinking any `row_span` crossing `r` from above so zero orphaned hidden cells remain.
    pub fn delete_row_at(&mut self, r: usize) -> bool {
        if self.rows.len() <= 1 || r >= self.rows.len() {
            return false;
        }

        // Shrink any vertical spans starting above `r` that cross into `r`.
        for ar in 0..r {
            for cell in &mut self.rows[ar].cells {
                if cell.hidden {
                    continue;
                }
                let rs = cell.row_span.max(1) as usize;
                if ar + rs > r {
                    cell.row_span = (rs - 1).max(1) as u32;
                }
            }
        }

        // Relocate any vertical span anchor starting on row `r` to row `r + 1` with `row_span - 1`.
        if r + 1 < self.rows.len() {
            let row_len = self.rows[r].cells.len();
            for c in 0..row_len {
                let cell = &self.rows[r].cells[c];
                if cell.hidden {
                    continue;
                }
                let rs = cell.row_span.max(1);
                if rs > 1 && c < self.rows[r + 1].cells.len() {
                    let mut relocated = cell.clone();
                    relocated.row_span = rs - 1;
                    relocated.hidden = false;
                    self.rows[r + 1].cells[c] = relocated;
                }
            }
        }

        self.rows.remove(r);
        true
    }

    /// Inserts a column immediately to the left of column `c`, preserving crossing `col_span`s.
    pub fn insert_col_left(&mut self, c: usize) -> bool {
        let cols = self.col_count();
        if self.rows.is_empty() || cols == 0 || c >= cols {
            return false;
        }
        self.insert_col_preserving_spans(c)
    }

    /// Inserts a column immediately to the right of column `c`, preserving crossing `col_span`s.
    pub fn insert_col_right(&mut self, c: usize) -> bool {
        let cols = self.col_count();
        if self.rows.is_empty() || cols == 0 || c >= cols {
            return false;
        }
        self.insert_col_preserving_spans(c + 1)
    }

    fn insert_col_preserving_spans(&mut self, insert_at: usize) -> bool {
        self.ensure_col_weights();
        let avg_weight = if self.col_weights.is_empty() {
            1.0
        } else {
            (self.col_weights.iter().sum::<f32>() / self.col_weights.len() as f32).max(0.2)
        };
        let weight_pos = insert_at.min(self.col_weights.len());
        self.col_weights.insert(weight_pos, avg_weight);

        let row0_is_header = self
            .rows
            .first()
            .map(|row| row.cells.iter().any(|cell| cell.is_header))
            .unwrap_or(false);

        let row_cnt = self.rows.len();
        let mut hidden_rows = vec![false; row_cnt];
        for ar in 0..row_cnt {
            let row_len = self.rows[ar].cells.len();
            for ac in 0..row_len {
                if self.rows[ar].cells[ac].hidden {
                    continue;
                }
                let cs = self.rows[ar].cells[ac].col_span.max(1) as usize;
                if ac < insert_at && ac + cs > insert_at {
                    let rs = self.rows[ar].cells[ac].row_span.max(1) as usize;
                    self.rows[ar].cells[ac].col_span = (cs + 1) as u32;
                    for rr in ar..(ar + rs).min(row_cnt) {
                        hidden_rows[rr] = true;
                    }
                }
            }
        }

        for (r, row) in self.rows.iter_mut().enumerate() {
            let cell = if hidden_rows[r] {
                let mut h = TableCell::text("");
                h.hidden = true;
                h
            } else if r == 0 && row0_is_header {
                TableCell::header("")
            } else {
                TableCell::text("")
            };
            let pos = insert_at.min(row.cells.len());
            row.cells.insert(pos, cell);
        }
        true
    }

    /// Deletes column `c`, relocating any `col_span > 1` anchors at `(r, c)` right to `(r, c + 1)`
    /// and shrinking any `col_span` crossing `c` from the left.
    pub fn delete_col_at(&mut self, c: usize) -> bool {
        let cols = self.col_count();
        if cols <= 1 || c >= cols {
            return false;
        }
        self.ensure_col_weights();
        if c < self.col_weights.len() {
            self.col_weights.remove(c);
        }

        for row in &mut self.rows {
            // Shrink any horizontal spans starting left of `c` that cross `c`.
            for ac in 0..c.min(row.cells.len()) {
                if row.cells[ac].hidden {
                    continue;
                }
                let cs = row.cells[ac].col_span.max(1) as usize;
                if ac + cs > c {
                    row.cells[ac].col_span = (cs - 1).max(1) as u32;
                }
            }
            // Relocate any horizontal span anchor at column `c` right to `c + 1`.
            if c < row.cells.len() && !row.cells[c].hidden {
                let cs = row.cells[c].col_span.max(1);
                if cs > 1 && c + 1 < row.cells.len() {
                    let mut relocated = row.cells[c].clone();
                    relocated.col_span = cs - 1;
                    relocated.hidden = false;
                    row.cells[c + 1] = relocated;
                }
            }
            if c < row.cells.len() {
                row.cells.remove(c);
            }
        }
        true
    }
}
