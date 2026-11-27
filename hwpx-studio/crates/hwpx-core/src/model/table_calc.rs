use super::table::Table;
use super::table_cell::TableCell;

fn aggregate_numeric_cells<'a>(cells: impl Iterator<Item = &'a TableCell>) -> (f64, usize) {
    let mut sum = 0.0;
    let mut count = 0usize;
    for cell in cells {
        if !cell.hidden && !cell.is_header {
            if let Some(v) = parse_korean_number(&cell.text) {
                sum += v;
                count += 1;
            }
        }
    }
    (sum, count)
}

impl Table {
    /// Evaluates simple spreadsheet-style cell-range formulas (`SUM(A1:A5)`, `AVG`, `MIN`, `MAX`, `PROD`).
    pub fn eval_formula(&self, expr: &str) -> Option<f64> {
        let s = expr.trim().trim_start_matches('=').trim();
        let open = s.find('(')?;
        let close = s.rfind(')')?;
        let func = s[..open].trim().to_ascii_uppercase();
        let arg = s[open + 1..close].trim();
        let (a_str, b_str) = arg.split_once(':')?;
        let (r1, c1) = parse_cell_ref(a_str.trim())?;
        let (r2, c2) = parse_cell_ref(b_str.trim())?;
        let (r_lo, r_hi) = (r1.min(r2), r1.max(r2));
        let (c_lo, c_hi) = (c1.min(c2), c1.max(c2));
        let mut vals = Vec::new();
        for r in r_lo..=r_hi {
            for c in c_lo..=c_hi {
                if let Some(cell) = self.rows.get(r).and_then(|row| row.cells.get(c)) {
                    if !cell.hidden {
                        if let Some(v) = parse_korean_number(&cell.text) {
                            vals.push(v);
                        }
                    }
                }
            }
        }
        if vals.is_empty() {
            return None;
        }
        match func.as_str() {
            "SUM" => Some(vals.iter().sum()),
            "AVG" | "AVERAGE" => Some(vals.iter().sum::<f64>() / vals.len() as f64),
            "MIN" => vals.into_iter().reduce(f64::min),
            "MAX" => vals.into_iter().reduce(f64::max),
            "PROD" | "PRODUCT" => Some(vals.iter().product()),
            _ => None,
        }
    }

    /// Parses numeric values in column `col` (skipping header & target row) and returns `(sum, count)`.
    pub fn column_numbers(&self, col: usize, exclude_row: Option<usize>) -> (f64, usize) {
        aggregate_numeric_cells(
            self.rows
                .iter()
                .enumerate()
                .filter(|&(r_idx, _)| exclude_row != Some(r_idx))
                .filter_map(|(_, row)| row.cells.get(col)),
        )
    }

    /// Parses numeric values in row `row_idx` (skipping header & target col) and returns `(sum, count)`.
    pub fn row_numbers(&self, row_idx: usize, exclude_col: Option<usize>) -> (f64, usize) {
        let Some(row) = self.rows.get(row_idx) else {
            return (0.0, 0);
        };
        aggregate_numeric_cells(
            row.cells
                .iter()
                .enumerate()
                .filter(|&(c_idx, _)| exclude_col != Some(c_idx))
                .map(|(_, cell)| cell),
        )
    }
}

pub fn parse_korean_number(s: &str) -> Option<f64> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut cleaned = String::with_capacity(trimmed.len());
    for ch in trimmed.chars() {
        if ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+' {
            cleaned.push(ch);
        } else if matches!(ch, ',' | ' ' | '₩' | '$' | '원' | '%' | '￦') {
            continue;
        } else {
            return None;
        }
    }
    if cleaned.is_empty() || cleaned == "-" || cleaned == "+" || cleaned == "." {
        return None;
    }
    cleaned.parse::<f64>().ok()
}

pub fn format_korean_number(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        let n = v.round() as i64;
        let neg = n < 0;
        let digits = n.abs().to_string();
        let mut out = String::new();
        for (i, ch) in digits.chars().rev().enumerate() {
            if i > 0 && i % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        let formatted: String = out.chars().rev().collect();
        if neg {
            format!("-{formatted}")
        } else {
            formatted
        }
    } else {
        format!("{v:.2}")
    }
}

/// Parses a spreadsheet-style cell coordinate like `"A1"` or `"C4"` into 0-based `(row, col)`.
fn parse_cell_ref(s: &str) -> Option<(usize, usize)> {
    let mut col: usize = 0;
    let mut split = 0usize;
    for (i, ch) in s.char_indices() {
        if ch.is_ascii_alphabetic() {
            col = col * 26 + (ch.to_ascii_uppercase() as u8 - b'A' + 1) as usize;
            split = i + ch.len_utf8();
        } else {
            break;
        }
    }
    if col == 0 || split >= s.len() {
        return None;
    }
    let row: usize = s[split..].parse().ok()?;
    if row == 0 {
        return None;
    }
    Some((row - 1, col - 1))
}
