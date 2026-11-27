use hwpx_core::{Alignment, Block, BlockAlign, CharStyle, Document, Paragraph, VertAlign};

use super::YachaeApp;

impl YachaeApp {
    pub fn new_default_paragraph(&self, text: impl Into<String>) -> Paragraph {
        let mut p = Paragraph::new_text(text);
        if !self.default_font.trim().is_empty() {
            for r in &mut p.runs {
                r.style.font_name = self.default_font.clone();
            }
        }
        p
    }

    pub fn new_default_document(&self) -> Document {
        let mut doc = Document::empty();
        if let Some(Block::Paragraph(p)) = doc.blocks.first_mut() {
            if !self.default_font.trim().is_empty() {
                for r in &mut p.runs {
                    r.style.font_name = self.default_font.clone();
                }
            }
        }
        doc
    }

    /// Returns the active non-empty character selection `(min, max)` on the currently selected paragraph, if any.
    pub fn active_char_selection(&self) -> Option<(usize, usize)> {
        let sel = self.current().selected_block;
        match self.current().text_selection {
            Some((b, a, z)) if b == sel && a < z => Some((a, z)),
            _ => None,
        }
    }

    /// Returns the effective `CharStyle` for toolbar display (at pending caret, selection start, cell, shape, or textbox).
    pub fn active_para_style(&self) -> Option<CharStyle> {
        let tab = self.current();
        let sel = tab.selected_block;
        match tab.doc.blocks.get(sel) {
            Some(Block::Paragraph(p)) => {
                if let Some((b, a, z)) = tab.text_selection {
                    if b == sel {
                        if a == z {
                            if let Some((pb, pa, ref pst)) = tab.pending_char_style {
                                if pb == sel && pa == a {
                                    return Some(pst.clone());
                                }
                            }
                        }
                        return Some(p.style_at_char(a));
                    }
                }
                Some(p.primary_style())
            }
            Some(Block::Table(t)) => {
                let (r, c) = match tab.selected_cell {
                    Some((b, r, c)) if b == sel => (r, c),
                    _ => (0, 0),
                };
                t.rows
                    .get(r)
                    .and_then(|row| row.cells.get(c))
                    .map(|cell| cell.to_char_style())
                    .or_else(|| Some(CharStyle::default()))
            }
            Some(Block::TextBox(tb)) => Some(tb.text_style.clone()),
            Some(Block::Shape(sh)) => Some(sh.text_style.clone()),
            _ => None,
        }
    }

    pub fn active_alignment(&self) -> Alignment {
        let tab = self.current();
        let sel = tab.selected_block;
        match tab.doc.blocks.get(sel) {
            Some(Block::Paragraph(p)) => p.alignment,
            Some(Block::Table(t)) => {
                let (r, c) = match tab.selected_cell {
                    Some((b, r, c)) if b == sel => (r, c),
                    _ => (0, 0),
                };
                t.rows
                    .get(r)
                    .and_then(|row| row.cells.get(c))
                    .map(|cell| cell.alignment)
                    .unwrap_or(Alignment::Left)
            }
            Some(Block::TextBox(tb)) => tb.alignment,
            Some(Block::Shape(sh)) => sh.text_alignment,
            Some(Block::Image(im)) => im.alignment.to_alignment(),
            _ => Alignment::Justify,
        }
    }

    pub fn active_cell_vert_align(&self) -> Option<VertAlign> {
        let tab = self.current();
        let sel = tab.selected_block;
        if let Some(Block::Table(t)) = tab.doc.blocks.get(sel) {
            let (r, c) = match tab.selected_cell {
                Some((b, r, c)) if b == sel => (r, c),
                _ => (0, 0),
            };
            return t.rows.get(r).and_then(|row| row.cells.get(c)).map(|cell| cell.vert_align);
        }
        None
    }

    /// Applies a character style mutation to selected range, collapsed-caret pending style,
    /// multi-selected blocks, active table cell(s), textbox, or shape.
    pub fn apply_char_format(&mut self, note: &str, mutator: impl Fn(&mut CharStyle)) {
        if self.is_read_only() {
            return;
        }
        let sel = self.current().selected_block;
        let text_sel = self.current().text_selection;
        let block_range = self.current().selected_block_range();
        let tab = self.current_mut();
        if *block_range.start() < *block_range.end() {
            tab.push_undo(note);
            for b in &mut tab.doc.blocks[block_range] {
                if let Block::Paragraph(p) = b {
                    for r in &mut p.runs {
                        mutator(&mut r.style);
                    }
                    p.coalesce_runs();
                }
            }
            return;
        }
        if let Some((b, a, z)) = text_sel {
            if b == sel && a == z {
                if let Some(Block::Paragraph(p)) = tab.doc.blocks.get(sel) {
                    let mut st = match tab.pending_char_style {
                        Some((pb, pa, ref prev)) if pb == sel && pa == a => prev.clone(),
                        _ => p.style_at_char(a),
                    };
                    mutator(&mut st);
                    tab.pending_char_style = Some((sel, a, st));
                    return;
                }
            }
        }
        tab.push_undo(note);
        match tab.doc.blocks.get_mut(sel) {
            Some(Block::Paragraph(p)) => {
                if let Some((b, a, z)) = text_sel {
                    if b == sel && a < z {
                        p.apply_style_to_char_range(a, z, mutator);
                        return;
                    }
                }
                for r in &mut p.runs {
                    mutator(&mut r.style);
                }
                p.coalesce_runs();
            }
            Some(Block::Table(t)) => {
                let (r0, r1, c0, c1) = match tab.cell_selection {
                    Some((b, ar, ac, br, bc)) if b == sel => (ar.min(br), ar.max(br), ac.min(bc), ac.max(bc)),
                    _ => {
                        let (r, c) = match tab.selected_cell {
                            Some((b, r, c)) if b == sel => (r, c),
                            _ => (0, 0),
                        };
                        (r, r, c, c)
                    }
                };
                for rr in r0..=r1.min(t.rows.len().saturating_sub(1)) {
                    for cc in c0..=c1.min(t.rows[rr].cells.len().saturating_sub(1)) {
                        let cell = &mut t.rows[rr].cells[cc];
                        let mut st = cell.to_char_style();
                        mutator(&mut st);
                        cell.apply_char_style(&st);
                    }
                }
            }
            Some(Block::TextBox(tb)) => mutator(&mut tb.text_style),
            Some(Block::Shape(sh)) => mutator(&mut sh.text_style),
            _ => {}
        }
    }

    pub fn set_selected_alignment(&mut self, align: Alignment) {
        if self.is_read_only() {
            return;
        }
        let sel = self.current().selected_block;
        let block_range = self.current().selected_block_range();
        let tab = self.current_mut();
        if *block_range.start() < *block_range.end() {
            tab.push_undo(&format!("다중 문단 정렬 ({})", align.label()));
            for b in &mut tab.doc.blocks[block_range] {
                if let Block::Paragraph(p) = b {
                    p.alignment = align;
                }
            }
            self.status_message = format!("선택 범위 정렬: {}", align.label());
            return;
        }
        match tab.doc.blocks.get(sel) {
            Some(Block::Paragraph(_)) => {
                tab.push_undo(&format!("문단 정렬 ({})", align.label()));
                if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
                    p.alignment = align;
                }
                self.status_message = format!("문단 정렬: {}", align.label());
            }
            Some(Block::Table(_)) => {
                let (r, c) = match tab.selected_cell {
                    Some((b, r, c)) if b == sel => (r, c),
                    _ => (0, 0),
                };
                tab.push_undo(&format!("셀 가로 정렬 ({})", align.label()));
                if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                    if let Some(cell) = t.rows.get_mut(r).and_then(|row| row.cells.get_mut(c)) {
                        cell.alignment = align;
                    }
                }
                self.status_message = format!("표 셀 가로 정렬: {}", align.label());
            }
            Some(Block::TextBox(_)) => {
                tab.push_undo(&format!("글상자 정렬 ({})", align.label()));
                if let Some(Block::TextBox(tb)) = tab.doc.blocks.get_mut(sel) {
                    tb.alignment = align;
                }
                self.status_message = format!("글상자 정렬: {}", align.label());
            }
            Some(Block::Shape(_)) => {
                tab.push_undo(&format!("도형 정렬 ({})", align.label()));
                if let Some(Block::Shape(sh)) = tab.doc.blocks.get_mut(sel) {
                    sh.text_alignment = align;
                    if matches!(align, Alignment::Left | Alignment::Center | Alignment::Right) {
                        sh.alignment = BlockAlign::from_alignment(align);
                    }
                }
                self.status_message = format!("도형 정렬: {}", align.label());
            }
            Some(Block::Image(_)) => {
                let ba = BlockAlign::from_alignment(align);
                tab.push_undo(&format!("그림 정렬 ({})", ba.label()));
                if let Some(Block::Image(im)) = tab.doc.blocks.get_mut(sel) {
                    im.alignment = ba;
                }
                self.status_message = format!("그림 정렬: {}", ba.label());
            }
            _ => {}
        }
    }

    fn apply_active_cell_align(
        &mut self,
        undo_note: &str,
        status: String,
        edit: impl FnOnce(&mut hwpx_core::TableCell),
    ) {
        if self.is_read_only() {
            return;
        }
        let sel = self.current().selected_block;
        if !matches!(self.current().doc.blocks.get(sel), Some(Block::Table(_))) {
            return;
        }
        let tab = self.current_mut();
        let (r, c) = match tab.selected_cell {
            Some((b, r, c)) if b == sel => (r, c),
            _ => (0, 0),
        };
        tab.push_undo(undo_note);
        if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
            if let Some(cell) = t.rows.get_mut(r).and_then(|row| row.cells.get_mut(c)) {
                edit(cell);
            }
        }
        self.status_message = status;
    }

    pub fn set_selected_cell_vert_align(&mut self, va: VertAlign) {
        self.apply_active_cell_align(
            &format!("셀 세로 정렬 ({})", va.label()),
            format!("표 셀 세로 정렬: {}", va.label()),
            |cell| cell.vert_align = va,
        );
    }

    pub fn set_selected_cell_9way_align(&mut self, ha: Alignment, va: VertAlign) {
        self.apply_active_cell_align(
            &format!("셀 정렬 ({} · {})", ha.label(), va.label()),
            format!("표 셀 정렬: {} · {}", ha.label(), va.label()),
            |cell| {
                cell.alignment = ha;
                cell.vert_align = va;
            },
        );
    }

    pub fn sort_selected(&mut self, ascending: bool) {
        if self.is_read_only() {
            return;
        }
        let dir_lbl = if ascending { "가나다↑ 오름차순" } else { "가나다↓ 내림차순" };
        let sel = self.current().selected_block;
        if matches!(self.current().doc.blocks.get(sel), Some(Block::Table(_))) {
            let col = match self.current().selected_cell {
                Some((b, _, c)) if b == sel => c,
                _ => 0,
            };
            let tab = self.current_mut();
            tab.push_undo(&format!("표 열 정렬 ({dir_lbl})"));
            let cnt = if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                t.sort_rows_by_col(col, ascending)
            } else {
                0
            };
            self.status_message = format!("표 {}열 기준 {dir_lbl} 정렬 완료 ({cnt}행)", col + 1);
            return;
        }

        let range = self.current().selected_block_range();
        let (lo, hi) = if *range.start() < *range.end() {
            (*range.start(), *range.end())
        } else {
            let blocks = &self.current().doc.blocks;
            if !matches!(blocks.get(sel), Some(Block::Paragraph(_))) {
                self.status_message = "정렬할 문단이나 표를 선택하세요.".to_string();
                return;
            }
            let mut l = sel;
            while l > 0 && matches!(blocks.get(l - 1), Some(Block::Paragraph(_))) {
                l -= 1;
            }
            let mut h = sel;
            while h + 1 < blocks.len() && matches!(blocks.get(h + 1), Some(Block::Paragraph(_))) {
                h += 1;
            }
            (l, h)
        };
        if lo >= hi {
            self.status_message = "정렬하려면 2개 이상의 문단이 필요합니다.".to_string();
            return;
        }
        let tab = self.current_mut();
        tab.push_undo(&format!("문단 정렬 ({dir_lbl})"));
        let cnt = tab.doc.sort_blocks_range(lo, hi, ascending);
        self.status_message = format!("{dir_lbl} 정렬 완료 ({cnt}개 블록)");
    }

}
