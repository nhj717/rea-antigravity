use hwpx_core::Block;

use super::YachaeApp;

impl YachaeApp {
    pub fn active_table_cell(&self) -> Option<(usize, usize, usize)> {
        let sel = self.current().selected_block;
        if !matches!(self.current().doc.blocks.get(sel), Some(Block::Table(_))) {
            return None;
        }
        let (r, c) = match self.current().selected_cell {
            Some((b, r, c)) if b == sel => (r, c),
            _ => (0, 0),
        };
        Some((sel, r, c))
    }

    pub fn table_insert_row(&mut self, above: bool) {
        if self.is_read_only() {
            return;
        }
        let Some((sel, r, c)) = self.active_table_cell() else { return; };
        let tab = self.current_mut();
        tab.push_undo(if above { "위에 줄 추가" } else { "아래에 줄 추가" });
        let ok = match tab.doc.blocks.get_mut(sel) {
            Some(Block::Table(t)) => {
                if above { t.insert_row_above(r) } else { t.insert_row_below(r) }
            }
            _ => false,
        };
        if ok {
            let nr = if above { r } else { r + 1 };
            tab.selected_cell = Some((sel, nr, c));
            tab.cell_selection = None;
            self.status_message = if above { "위에 줄을 추가했습니다." } else { "아래에 줄을 추가했습니다." }.to_string();
        }
    }

    pub fn table_delete_row(&mut self) {
        if self.is_read_only() {
            return;
        }
        let Some((sel, r, c)) = self.active_table_cell() else { return; };
        let tab = self.current_mut();
        tab.push_undo("줄 지우기");
        let (ok, max_r) = match tab.doc.blocks.get_mut(sel) {
            Some(Block::Table(t)) => (t.delete_row_at(r), t.row_count().saturating_sub(1)),
            _ => (false, 0),
        };
        if ok {
            tab.selected_cell = Some((sel, r.min(max_r), c));
            tab.cell_selection = None;
            self.status_message = "선택한 줄을 삭제했습니다.".to_string();
        } else {
            tab.undo_stack.pop();
            self.status_message = "마지막 남은 줄은 삭제할 수 없습니다.".to_string();
        }
    }

    pub fn table_insert_col(&mut self, left: bool) {
        if self.is_read_only() {
            return;
        }
        let Some((sel, r, c)) = self.active_table_cell() else { return; };
        let tab = self.current_mut();
        tab.push_undo(if left { "왼쪽에 칸 추가" } else { "오른쪽에 칸 추가" });
        let ok = match tab.doc.blocks.get_mut(sel) {
            Some(Block::Table(t)) => {
                if left { t.insert_col_left(c) } else { t.insert_col_right(c) }
            }
            _ => false,
        };
        if ok {
            let nc = if left { c } else { c + 1 };
            tab.selected_cell = Some((sel, r, nc));
            tab.cell_selection = None;
            self.status_message = if left { "왼쪽에 칸을 추가했습니다." } else { "오른쪽에 칸을 추가했습니다." }.to_string();
        }
    }

    pub fn table_delete_col(&mut self) {
        if self.is_read_only() {
            return;
        }
        let Some((sel, r, c)) = self.active_table_cell() else { return; };
        let tab = self.current_mut();
        tab.push_undo("칸 지우기");
        let (ok, max_c) = match tab.doc.blocks.get_mut(sel) {
            Some(Block::Table(t)) => (t.delete_col_at(c), t.col_count().saturating_sub(1)),
            _ => (false, 0),
        };
        if ok {
            tab.selected_cell = Some((sel, r, c.min(max_c)));
            tab.cell_selection = None;
            self.status_message = "선택한 칸을 삭제했습니다.".to_string();
        } else {
            tab.undo_stack.pop();
            self.status_message = "마지막 남은 칸은 삭제할 수 없습니다.".to_string();
        }
    }

    pub fn table_merge_selected(&mut self) {
        if self.is_read_only() {
            return;
        }
        let Some((sel, r, c)) = self.active_table_cell() else { return; };
        let rect = match self.current().cell_selection {
            Some((b, r1, c1, r2, c2)) if b == sel && (r1 != r2 || c1 != c2) => Some((r1, c1, r2, c2)),
            _ => None,
        };
        let tab = self.current_mut();
        tab.push_undo("셀 합치기");
        let ok = match tab.doc.blocks.get_mut(sel) {
            Some(Block::Table(t)) => {
                if let Some((r1, c1, r2, c2)) = rect {
                    t.merge_rect(r1, c1, r2, c2)
                } else {
                    t.merge_right(r, c)
                }
            }
            _ => false,
        };
        if ok {
            if let Some((r1, c1, r2, c2)) = rect {
                tab.selected_cell = Some((sel, r1.min(r2), c1.min(c2)));
            }
            tab.cell_selection = None;
            tab.cell_block_mode = false;
            self.status_message = "선택한 셀을 합쳤습니다.".to_string();
        } else {
            tab.undo_stack.pop();
            self.status_message = "합칠 수 있는 인접 셀이 없습니다.".to_string();
        }
    }

    pub fn table_merge_down(&mut self) {
        if self.is_read_only() {
            return;
        }
        let Some((sel, r, c)) = self.active_table_cell() else { return; };
        let tab = self.current_mut();
        tab.push_undo("아래 셀 합치기");
        let ok = match tab.doc.blocks.get_mut(sel) {
            Some(Block::Table(t)) => t.merge_down(r, c),
            _ => false,
        };
        if ok {
            tab.cell_selection = None;
            tab.cell_block_mode = false;
            self.status_message = "아래 셀과 합쳤습니다.".to_string();
        } else {
            tab.undo_stack.pop();
            self.status_message = "아래에 합칠 수 있는 셀이 없습니다.".to_string();
        }
    }

    pub fn table_split_selected(&mut self) {
        if self.is_read_only() {
            return;
        }
        let Some((sel, r, c)) = self.active_table_cell() else { return; };
        let is_merged = matches!(
            self.current().doc.blocks.get(sel),
            Some(Block::Table(t))
                if t.rows.get(r).and_then(|row| row.cells.get(c)).map(|cell| cell.row_span > 1 || cell.col_span > 1).unwrap_or(false)
        );
        if !is_merged {
            self.show_cell_split_dialog = true;
            return;
        }
        let tab = self.current_mut();
        tab.push_undo("셀 나누기");
        let ok = match tab.doc.blocks.get_mut(sel) {
            Some(Block::Table(t)) => t.split_cell(r, c),
            _ => false,
        };
        if ok {
            tab.cell_selection = None;
            tab.cell_block_mode = false;
            self.status_message = "병합된 셀을 나누었습니다.".to_string();
        } else {
            tab.undo_stack.pop();
            self.show_cell_split_dialog = true;
        }
    }


    fn mutate_selected_cells(
        &mut self,
        undo_note: &str,
        status: String,
        mut apply: impl FnMut(&mut hwpx_core::TableCell),
    ) {
        if self.is_read_only() {
            return;
        }
        let Some((sel, r, c)) = self.active_table_cell() else { return; };
        let (r0, r1, c0, c1) = match self.current().cell_selection {
            Some((b, a_r, a_c, b_r, b_c)) if b == sel => (a_r.min(b_r), a_r.max(b_r), a_c.min(b_c), a_c.max(b_c)),
            _ => (r, r, c, c),
        };
        let tab = self.current_mut();
        tab.push_undo(undo_note);
        if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
            for rr in r0..=r1.min(t.rows.len().saturating_sub(1)) {
                for cc in c0..=c1.min(t.rows[rr].cells.len().saturating_sub(1)) {
                    if !t.rows[rr].cells[cc].hidden {
                        apply(&mut t.rows[rr].cells[cc]);
                    }
                }
            }
        }
        self.status_message = status;
    }

    pub fn table_set_cell_bg(&mut self, color: Option<&str>) {
        let msg = match color {
            Some(hex) => format!("셀 배경색 적용: {hex}"),
            None => "셀 배경색을 기본값으로 초기화했습니다.".to_string(),
        };
        self.mutate_selected_cells("셀 배경색 변경", msg, |cell| {
            cell.bg_color = color.map(|s| s.to_string());
        });
    }

    pub fn table_set_cell_border(&mut self, color: Option<&str>) {
        let msg = match color {
            Some(hex) => format!("셀 테두리색 적용: {hex}"),
            None => "셀 테두리색을 기본값으로 초기화했습니다.".to_string(),
        };
        self.mutate_selected_cells("셀 테두리색 변경", msg, |cell| {
            cell.border_color = color.map(|s| s.to_string());
        });
    }
}
