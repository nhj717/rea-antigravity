use std::collections::HashMap;
use std::path::PathBuf;

use hwpx_core::{Block, Document, Paragraph, RevisionEntry, RevisionKind, RevisionViewMode};

use super::DocumentTab;

impl DocumentTab {
    pub fn new(doc: Document, file_path: Option<PathBuf>) -> Self {
        let unlocked = doc.metadata.password_hash.is_none();
        Self {
            doc,
            source_path: file_path.clone(),
            file_path,
            dirty: false,
            selected_block: 0,
            block_selection: None,
            text_selection: None,
            pending_para_focus: None,
            selected_cell: None,
            pending_cell_focus: None,
            cell_selection: None,
            cell_block_mode: false,
            block_heights: HashMap::new(),
            para_metrics: HashMap::new(),
            cached_layout_key: (0, 0),
            cached_page_count: 1,
            cached_cur_page: 1,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_typing_undo_time: None,
            last_typing_undo_block: None,
            track_changes: false,
            revision_log: Vec::new(),
            pending_char_style: None,
            revision_view_mode: RevisionViewMode::AllMarkup,
            session_unlocked: unlocked,
        }
    }

    pub fn display_name(&self, fallback_idx: usize) -> String {
        if let Some(path) = self.file_path.as_ref().or(self.source_path.as_ref()) {
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                return name.to_string();
            }
        }
        if !self.doc.metadata.title.trim().is_empty() {
            self.doc.metadata.title.clone()
        } else {
            format!("빈 문서 {}", fallback_idx + 1)
        }
    }

    pub fn push_undo(&mut self, action_note: &str) {
        self.last_typing_undo_time = None;
        self.last_typing_undo_block = None;
        if self.undo_stack.len() >= 60 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.doc.clone());
        self.redo_stack.clear();
        self.dirty = true;
        self.doc.touch_modified();
        if self.track_changes {
            let ts = chrono::Local::now().format("%H:%M:%S").to_string();
            self.revision_log.push(format!("[{ts}] {action_note}"));
            let before = self
                .undo_stack
                .last()
                .and_then(|prev| prev.blocks.get(self.selected_block))
                .map(|b| match b {
                    Block::Paragraph(p) => p.plain_text(),
                    _ => String::new(),
                })
                .unwrap_or_default();
            let id = self.doc.revisions.len() as u64 + 1;
            self.doc.revisions.push(RevisionEntry {
                id,
                kind: RevisionKind::Format,
                block_idx: self.selected_block,
                before,
                after: action_note.to_string(),
                author: self.doc.metadata.creator.clone(),
                timestamp: ts,
                accepted: None,
            });
        }
    }

    /// Coalesces rapid paragraph typing into grouped undo snapshots (~700ms window).
    pub fn record_typing_undo(&mut self, block_idx: usize, prev_plain: &str) {
        let now = std::time::Instant::now();
        let should_push = self.last_typing_undo_block != Some(block_idx)
            || self
                .last_typing_undo_time
                .map(|t| now.duration_since(t) >= std::time::Duration::from_millis(700))
                .unwrap_or(true);
        if should_push {
            let mut prev_doc = self.doc.clone();
            if let Some(Block::Paragraph(p)) = prev_doc.blocks.get_mut(block_idx) {
                p.update_text_preserving_runs(prev_plain);
            }
            if self.undo_stack.len() >= 60 {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(prev_doc);
            self.redo_stack.clear();
        }
        self.last_typing_undo_time = Some(now);
        self.last_typing_undo_block = Some(block_idx);
        self.dirty = true;
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.doc.clone());
            self.doc = prev;
            self.block_heights.clear();
            self.para_metrics.clear();
            self.clamp_selection();
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.doc.clone());
            self.doc = next;
            self.block_heights.clear();
            self.para_metrics.clear();
            self.clamp_selection();
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn clamp_selection(&mut self) {
        if self.doc.blocks.is_empty() {
            self.doc.blocks.push(Block::Paragraph(Paragraph::new_text("")));
        }
        let max_b = self.doc.blocks.len() - 1;
        if self.selected_block > max_b {
            self.selected_block = max_b;
        }
        if let Some((a, b)) = self.block_selection {
            let (ca, cb) = (a.min(max_b), b.min(max_b));
            self.block_selection = if ca == cb { None } else { Some((ca, cb)) };
        }
        if let Some((b, _, _, _, _)) = self.cell_selection {
            if b > max_b || !matches!(self.doc.blocks.get(b), Some(Block::Table(_))) {
                self.cell_selection = None;
                self.cell_block_mode = false;
            }
        }
    }

    pub fn selected_block_range(&self) -> std::ops::RangeInclusive<usize> {
        let max_b = self.doc.blocks.len().saturating_sub(1);
        if let Some((a, b)) = self.block_selection {
            a.min(b).min(max_b)..=a.max(b).min(max_b)
        } else {
            let s = self.selected_block.min(max_b);
            s..=s
        }
    }

    pub fn select_block(&mut self, idx: usize, extend: bool) {
        if extend {
            let anchor = self.block_selection.map_or(self.selected_block, |(a, _)| a);
            self.selected_block = idx;
            self.block_selection = if anchor == idx { None } else { Some((anchor, idx)) };
        } else {
            self.selected_block = idx;
            self.block_selection = None;
        }
    }
}

