use hwpx_core::{Block, Paragraph, Run};

use super::{RibbonTab, YachaeApp};

impl YachaeApp {
    pub fn insert_block_after_selected(&mut self, block: Block, note: &str) {
        if self.is_read_only() {
            self.status_message = "읽기 전용(보호) 문서입니다. [보안] 탭에서 잠금을 해제하세요.".to_string();
            return;
        }
        let tab = self.current_mut();
        tab.push_undo(note);
        let at = (tab.selected_block + 1).min(tab.doc.blocks.len());
        let is_table = matches!(block, Block::Table(_));
        tab.doc.blocks.insert(at, block);
        tab.selected_block = at;
        tab.block_selection = None;
        if is_table {
            self.ribbon_tab = RibbonTab::TableLayout;
        }
        self.status_message = note.to_string();
    }

    pub fn append_text_to_selected_para(&mut self, snippet: &str) {
        if self.is_read_only() {
            self.status_message = "읽기 전용 문서에서는 편집할 수 없습니다.".to_string();
            return;
        }
        let default_font = self.default_font.clone();
        let tab = self.current_mut();
        tab.push_undo(&format!("텍스트 삽입: {snippet}"));
        let sel = tab.selected_block;
        let cur_sel = tab.text_selection;
        match tab.doc.blocks.get_mut(sel) {
            Some(Block::Paragraph(p)) => {
                let insert_at = match cur_sel {
                    Some((b, a, z)) if b == sel => {
                        if a < z {
                            p.delete_char_range(a, z);
                        }
                        a.min(p.plain_text().chars().count())
                    }
                    _ => p.plain_text().chars().count(),
                };
                p.insert_plain_at(insert_at, snippet);
                let new_caret = insert_at + snippet.chars().count();
                tab.text_selection = Some((sel, new_caret, new_caret));
                tab.pending_para_focus = Some((sel, new_caret));
            }
            Some(Block::TextBox(tb)) => tb.text.push_str(snippet),
            _ => {
                let at = (sel + 1).min(tab.doc.blocks.len());
                let mut p = Paragraph::new_text(snippet);
                if !default_font.trim().is_empty() {
                    for r in &mut p.runs {
                        r.style.font_name = default_font.clone();
                    }
                }
                tab.doc.blocks.insert(at, Block::Paragraph(p));
                tab.selected_block = at;
            }
        }
    }

    pub fn cut_selected_block(&mut self) {
        if self.is_read_only() {
            return;
        }
        let sel = self.current().selected_block;
        if let Some(b) = self.current().doc.blocks.get(sel).cloned() {
            self.clipboard_block = Some(b);
            let tab = self.current_mut();
            tab.push_undo("블록 오려두기");
            if tab.doc.blocks.len() > 1 {
                tab.doc.blocks.remove(sel);
            } else {
                tab.doc.blocks[0] = Block::Paragraph(Paragraph::new_text(""));
            }
            tab.clamp_selection();
            self.status_message = "선택한 블록을 오려두었습니다.".to_string();
        }
    }

    pub fn copy_selected_block(&mut self) {
        let sel = self.current().selected_block;
        if let Some(b) = self.current().doc.blocks.get(sel).cloned() {
            self.clipboard_block = Some(b);
            self.status_message = "선택한 블록을 복사했습니다.".to_string();
        }
    }

    pub fn paste_clipboard_block(&mut self) {
        if let Some(b) = self.clipboard_block.clone() {
            self.insert_block_after_selected(b, "블록 붙여넣기");
        }
    }

    pub fn action_copy(&mut self) {
        let sel = self.current().selected_block;
        let char_sel = self.active_char_selection();
        let active_cell = match self.current().selected_cell {
            Some((b, r, c)) if b == sel => Some((r, c)),
            _ => None,
        };
        let cell_rect = match self.current().cell_selection {
            Some((b, r1, c1, r2, c2)) if b == sel => Some((r1, c1, r2, c2)),
            _ => None,
        };
        match self.current().doc.blocks.get(sel).cloned() {
            Some(Block::Paragraph(p)) => {
                if let Some((a, z)) = char_sel {
                    let runs = p.extract_runs_range(a, z);
                    self.rich_clipboard.copy_runs(&runs);
                    self.clipboard_block = None;
                    self.status_message = format!("선택 텍스트({}자)를 복사했습니다.", z - a);
                } else {
                    self.rich_clipboard.copy_runs(&p.runs);
                    self.clipboard_block = Some(Block::Paragraph(p));
                    self.status_message = "문단을 복사했습니다.".to_string();
                }
            }
            Some(Block::Table(t)) => {
                if let Some((r1, c1, r2, c2)) = cell_rect {
                    if r1 != r2 || c1 != c2 {
                        let (r0, r_hi, c0, c_hi) = (r1.min(r2), r1.max(r2), c1.min(c2), c1.max(c2));
                        let mut lines = Vec::new();
                        for r in r0..=r_hi.min(t.rows.len().saturating_sub(1)) {
                            let mut cols = Vec::new();
                            for c in c0..=c_hi.min(t.rows[r].cells.len().saturating_sub(1)) {
                                if !t.rows[r].cells[c].hidden {
                                    cols.push(t.rows[r].cells[c].text.as_str());
                                }
                            }
                            lines.push(cols.join("\t"));
                        }
                        self.rich_clipboard.copy_plain(&lines.join("\n"));
                        self.clipboard_block = None;
                        self.status_message = "선택한 표 셀 영역을 복사했습니다.".to_string();
                        return;
                    }
                }
                if let Some((r, c)) = active_cell {
                    if let Some(cell) = t.rows.get(r).and_then(|row| row.cells.get(c)) {
                        if !cell.text.is_empty() {
                            self.rich_clipboard.copy_plain(&cell.text);
                            self.clipboard_block = None;
                            self.status_message = "선택 셀 텍스트를 복사했습니다.".to_string();
                            return;
                        }
                    }
                }
                self.copy_selected_block();
            }
            Some(Block::TextBox(tb)) => {
                self.rich_clipboard.copy_plain(&tb.text);
                self.clipboard_block = Some(Block::TextBox(tb));
                self.status_message = "글상자 내용을 복사했습니다.".to_string();
            }
            Some(Block::Shape(sh)) => {
                self.rich_clipboard.copy_plain(&sh.text);
                self.clipboard_block = Some(Block::Shape(sh));
                self.status_message = "도형 내용을 복사했습니다.".to_string();
            }
            _ => self.copy_selected_block(),
        }
    }

    pub fn action_cut(&mut self) {
        if self.is_read_only() {
            return;
        }
        let sel = self.current().selected_block;
        let char_sel = self.active_char_selection();
        let active_cell = match self.current().selected_cell {
            Some((b, r, c)) if b == sel => Some((r, c)),
            _ => None,
        };
        match self.current().doc.blocks.get(sel) {
            Some(Block::Paragraph(_)) if char_sel.is_some() => {
                let (a, z) = char_sel.unwrap();
                let tab = self.current_mut();
                tab.push_undo("텍스트 오려두기");
                let removed = match tab.doc.blocks.get_mut(sel) {
                    Some(Block::Paragraph(p)) => p.delete_char_range(a, z),
                    _ => Vec::new(),
                };
                tab.text_selection = Some((sel, a, a));
                tab.pending_para_focus = Some((sel, a));
                self.rich_clipboard.copy_runs(&removed);
                self.clipboard_block = None;
                self.status_message = format!("선택 텍스트({}자)를 오려두었습니다.", z - a);
            }
            Some(Block::Paragraph(p)) => {
                let runs = p.runs.clone();
                self.rich_clipboard.copy_runs(&runs);
                self.cut_selected_block();
            }
            Some(Block::Table(t)) if active_cell.is_some() => {
                let (r, c) = active_cell.unwrap();
                let txt = t.rows.get(r).and_then(|row| row.cells.get(c)).map(|cell| cell.text.clone()).unwrap_or_default();
                if !txt.is_empty() {
                    self.rich_clipboard.copy_plain(&txt);
                    self.clipboard_block = None;
                    let tab = self.current_mut();
                    tab.push_undo("셀 내용 오려두기");
                    if let Some(Block::Table(tbl)) = tab.doc.blocks.get_mut(sel) {
                        if let Some(cell) = tbl.rows.get_mut(r).and_then(|row| row.cells.get_mut(c)) {
                            cell.text.clear();
                        }
                    }
                    self.status_message = "셀 텍스트를 오려두었습니다.".to_string();
                } else {
                    self.cut_selected_block();
                }
            }
            Some(Block::TextBox(tb)) if !tb.text.is_empty() => {
                let txt = tb.text.clone();
                self.cut_plain_text_field(&txt, "글상자 텍스트 오려두기", "글상자 텍스트를 오려두었습니다.", |b| {
                    if let Block::TextBox(tb) = b { tb.text.clear(); }
                });
            }
            Some(Block::Shape(sh)) if !sh.text.is_empty() => {
                let txt = sh.text.clone();
                self.cut_plain_text_field(&txt, "도형 텍스트 오려두기", "도형 텍스트를 오려두었습니다.", |b| {
                    if let Block::Shape(sh) = b { sh.text.clear(); }
                });
            }
            _ => self.cut_selected_block(),
        }
    }

    fn cut_plain_text_field(
        &mut self,
        txt: &str,
        undo_note: &str,
        status: &str,
        clear_fn: impl FnOnce(&mut Block),
    ) {
        let sel = self.current().selected_block;
        self.rich_clipboard.copy_plain(txt);
        self.clipboard_block = None;
        let tab = self.current_mut();
        tab.push_undo(undo_note);
        if let Some(b) = tab.doc.blocks.get_mut(sel) {
            clear_fn(b);
        }
        self.status_message = status.to_string();
    }

    pub fn action_paste(&mut self) {
        self.action_paste_with_fallback(None);
    }

    pub fn action_paste_with_fallback(&mut self, fallback_plain: Option<&str>) {
        if self.is_read_only() {
            return;
        }
        let non_text_block_clip = matches!(
            self.clipboard_block,
            Some(Block::Table(_) | Block::Image(_) | Block::HorizontalRule | Block::PageBreak)
        );
        if non_text_block_clip {
            self.paste_clipboard_block();
            return;
        }
        let sel = self.current().selected_block;
        let pasted = self.rich_clipboard.paste_runs().or_else(|| {
            fallback_plain
                .map(|s| s.replace("\r\n", "\n").replace('\r', "\n"))
                .filter(|s| !s.is_empty())
                .map(|s| (s, None))
        });
        match self.current().doc.blocks.get(sel) {
            Some(Block::Paragraph(_)) => {
                if let Some((plain, maybe_runs)) = pasted.filter(|(s, _)| !s.is_empty()) {
                    let cur_sel = self.current().text_selection;
                    let tab = self.current_mut();
                    tab.push_undo("텍스트 붙여넣기");
                    let mut new_caret = 0usize;
                    if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
                        let insert_at = match cur_sel {
                            Some((b, a, z)) if b == sel => {
                                if a < z {
                                    p.delete_char_range(a, z);
                                }
                                a.min(p.plain_text().chars().count())
                            }
                            _ => p.plain_text().chars().count(),
                        };
                        if let Some(runs) = &maybe_runs {
                            p.insert_runs_at(insert_at, runs);
                        } else {
                            p.insert_plain_at(insert_at, &plain);
                        }
                        new_caret = insert_at + plain.chars().count();
                    }
                    tab.text_selection = Some((sel, new_caret, new_caret));
                    tab.pending_para_focus = Some((sel, new_caret));
                    self.status_message = if maybe_runs.is_some() {
                        "서식 있는 텍스트를 붙여넣었습니다.".to_string()
                    } else {
                        "클립보드 텍스트를 붙여넣었습니다.".to_string()
                    };
                    return;
                }
            }
            Some(Block::Table(_)) => {
                let active_cell = match self.current().selected_cell {
                    Some((b, r, c)) if b == sel => Some((r, c)),
                    _ => None,
                };
                if let (Some((r, c)), Some((plain, _))) = (active_cell, pasted.filter(|(s, _)| !s.is_empty())) {
                    let tab = self.current_mut();
                    tab.push_undo("셀 붙여넣기");
                    if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                        if plain.contains('\t') {
                            for (dr, line) in plain.lines().enumerate() {
                                for (dc, val) in line.split('\t').enumerate() {
                                    if let Some(cell) = t.rows.get_mut(r + dr).and_then(|row| row.cells.get_mut(c + dc)) {
                                        if !cell.hidden {
                                            cell.text = val.to_string();
                                        }
                                    }
                                }
                            }
                        } else if let Some(cell) = t.rows.get_mut(r).and_then(|row| row.cells.get_mut(c)) {
                            if cell.text.is_empty() {
                                cell.text = plain;
                            } else {
                                cell.text.push_str(&plain);
                            }
                        }
                    }
                    self.status_message = "셀에 텍스트를 붙여넣었습니다.".to_string();
                    return;
                }
            }
            Some(Block::TextBox(_)) | Some(Block::Shape(_)) => {
                if let Some((plain, _)) = pasted.filter(|(s, _)| !s.is_empty()) {
                    let is_shape = matches!(self.current().doc.blocks.get(sel), Some(Block::Shape(_)));
                    let (note, msg) = if is_shape {
                        ("도형 붙여넣기", "도형에 텍스트를 붙여넣었습니다.")
                    } else {
                        ("글상자 붙여넣기", "글상자에 텍스트를 붙여넣었습니다.")
                    };
                    let tab = self.current_mut();
                    tab.push_undo(note);
                    match tab.doc.blocks.get_mut(sel) {
                        Some(Block::TextBox(tb)) => tb.text.push_str(&plain),
                        Some(Block::Shape(sh)) => sh.text.push_str(&plain),
                        _ => {}
                    }
                    self.status_message = msg.to_string();
                    return;
                }
            }
            _ => {}
        }

        if self.clipboard_block.is_some() {
            self.paste_clipboard_block();
        } else if let Some((plain, maybe_runs)) = self.rich_clipboard.paste_runs().filter(|(s, _)| !s.is_empty()) {
            let mut p = Paragraph::new_text("");
            if let Some(runs) = maybe_runs {
                p.runs = if runs.is_empty() { vec![Run::new(plain)] } else { runs };
                p.coalesce_runs();
            } else {
                p.set_single_text(plain);
            }
            self.insert_block_after_selected(Block::Paragraph(p), "텍스트 문단 붙여넣기");
        }
    }

}
