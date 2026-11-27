use serde::{Deserialize, Serialize};

use super::block_enums::{Alignment, TableStylePreset};
use super::document::cmp_korean_text;
use super::table_cell::{TableCell, TableRow};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub style: TableStylePreset,
    #[serde(default)]
    pub col_weights: Vec<f32>,
    pub rows: Vec<TableRow>,
}

impl Table {
    pub fn new(row_count: usize, col_count: usize) -> Self {
        let cols = col_count.max(1);
        let rows = (0..row_count.max(1))
            .map(|r| TableRow {
                cells: (0..cols)
                    .map(|c| {
                        if r == 0 {
                            TableCell::header(format!("열 {}", c + 1))
                        } else {
                            TableCell::text("")
                        }
                    })
                    .collect(),
            })
            .collect();
        Self {
            style: TableStylePreset::HancomBlue,
            col_weights: vec![1.0; cols],
            rows,
        }
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn col_count(&self) -> usize {
        self.rows.iter().map(|r| r.cells.len()).max().unwrap_or(0)
    }

    pub fn normalized_col_weights(&self) -> Vec<f32> {
        let cols = self.col_count().max(1);
        let mut w = if self.col_weights.len() == cols {
            self.col_weights.clone()
        } else {
            vec![1.0; cols]
        };
        for v in &mut w {
            *v = v.max(0.2);
        }
        let sum: f32 = w.iter().sum::<f32>().max(0.001);
        for v in &mut w {
            *v /= sum;
        }
        w
    }

    pub fn ensure_col_weights(&mut self) {
        let cols = self.col_count().max(1);
        if self.col_weights.len() != cols {
            self.col_weights = vec![1.0; cols];
        }
    }

    pub fn equalize_col_widths(&mut self) {
        let cols = self.col_count().max(1);
        self.col_weights = vec![1.0; cols];
    }

    /// Transposes rows and columns (`표 뒤집기`), normalizing merged spans to 1×1.
    pub fn transpose(&mut self) {
        let r_cnt = self.row_count();
        let c_cnt = self.col_count();
        if r_cnt == 0 || c_cnt == 0 {
            return;
        }
        let mut new_rows = Vec::with_capacity(c_cnt);
        for c in 0..c_cnt {
            let mut cells = Vec::with_capacity(r_cnt);
            for r in 0..r_cnt {
                let mut cell = self
                    .rows
                    .get(r)
                    .and_then(|row| row.cells.get(c))
                    .cloned()
                    .unwrap_or_else(|| TableCell::text(""));
                cell.col_span = 1;
                cell.row_span = 1;
                cell.hidden = false;
                cells.push(cell);
            }
            new_rows.push(TableRow { cells });
        }
        self.rows = new_rows;
        self.col_weights = vec![1.0; r_cnt];
    }


    pub fn add_row(&mut self) {
        let cols = self.col_count().max(1);
        self.rows.push(TableRow {
            cells: (0..cols).map(|_| TableCell::text("")).collect(),
        });
    }

    pub fn insert_row_at(&mut self, index: usize) {
        let cols = self.col_count().max(1);
        let at = index.min(self.rows.len());
        self.rows.insert(
            at,
            TableRow {
                cells: (0..cols).map(|_| TableCell::text("")).collect(),
            },
        );
    }

    pub fn remove_last_row(&mut self) {
        if self.rows.len() > 1 {
            self.rows.pop();
        }
    }

    pub fn add_col(&mut self) {
        let next_idx = self.col_count() + 1;
        for (r, row) in self.rows.iter_mut().enumerate() {
            if r == 0 {
                row.cells.push(TableCell::header(format!("열 {next_idx}")));
            } else {
                row.cells.push(TableCell::text(""));
            }
        }
        self.ensure_col_weights();
    }

    pub fn remove_last_col(&mut self) {
        if self.col_count() > 1 {
            for row in &mut self.rows {
                if row.cells.len() > 1 {
                    row.cells.pop();
                }
            }
            self.ensure_col_weights();
        }
    }

    pub fn toggle_header_row(&mut self) {
        if let Some(first) = self.rows.first_mut() {
            let currently = first.cells.first().map(|c| c.is_header).unwrap_or(false);
            for cell in &mut first.cells {
                cell.is_header = !currently;
                cell.bold = !currently;
                cell.alignment = if !currently {
                    Alignment::Center
                } else {
                    Alignment::Left
                };
            }
        }
    }

    /// Sorts table data rows by `col` in Korean lexicographical (`가나다`) order, preserving header row 0.
    pub fn sort_rows_by_col(&mut self, col: usize, ascending: bool) -> usize {
        if self.rows.is_empty() || col >= self.col_count() {
            return 0;
        }
        let start_row = if self.rows[0].cells.iter().any(|c| c.is_header) {
            1
        } else {
            0
        };
        if start_row >= self.rows.len() {
            return 0;
        }
        let slice = &mut self.rows[start_row..];
        if slice.len() < 2 {
            return 0;
        }
        slice.sort_by(|ra, rb| {
            let ta = ra.cells.get(col).map(|c| c.text.as_str()).unwrap_or("");
            let tb = rb.cells.get(col).map(|c| c.text.as_str()).unwrap_or("");
            let ord = cmp_korean_text(ta, tb);
            if ascending {
                ord
            } else {
                ord.reverse()
            }
        });
        slice.len()
    }

}
