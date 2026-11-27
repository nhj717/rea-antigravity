use hwpx_core::{find_in_document_with_options, Block, RevisionKind};

use super::{FormatPainterMode, YachaeApp};

impl YachaeApp {
    pub fn trigger_format_painter(&mut self) {
        if self.format_painter_armed {
            self.apply_format_painter_to_selected();
        } else {
            self.show_format_painter_dialog = true;
        }
    }

    pub fn arm_format_painter(&mut self) {
        let sel = self.current().selected_block;
        let style = self.active_para_style();
        let para_shape = match self.current().doc.blocks.get(sel) {
            Some(Block::Paragraph(p)) => Some(p.para_shape()),
            _ => None,
        };
        if let (Some(st), Some(ps)) = (style, para_shape) {
            self.copied_style = Some(st);
            self.copied_para_shape = Some(ps);
            self.format_painter_armed = true;
            self.show_format_painter_dialog = false;
            self.status_message = format!(
                "모양 복사 준비 완료 ({}) — 적용할 문단을 클릭하거나 Alt+C를 누르세요.",
                self.format_painter_mode.label()
            );
        } else {
            self.show_format_painter_dialog = false;
            self.status_message = "모양 복사는 문단을 선택한 상태에서 사용할 수 있습니다.".to_string();
        }
    }

    pub fn apply_format_painter_to_selected(&mut self) {
        if self.is_read_only() {
            self.format_painter_armed = false;
            return;
        }
        let apply_char = matches!(self.format_painter_mode, FormatPainterMode::CharOnly | FormatPainterMode::Both);
        let apply_para = matches!(self.format_painter_mode, FormatPainterMode::ParaOnly | FormatPainterMode::Both);
        let st_opt = self.copied_style.clone();
        let ps_opt = self.copied_para_shape.clone();
        if (apply_char && st_opt.is_none()) && (apply_para && ps_opt.is_none()) {
            self.format_painter_armed = false;
            return;
        }
        let sel = self.current().selected_block;
        let char_range = self.active_char_selection();
        let block_range = self.current().selected_block_range();
        let tab = self.current_mut();
        tab.push_undo("모양 복사 적용");
        if *block_range.start() < *block_range.end() {
            for b in &mut tab.doc.blocks[block_range] {
                if let Block::Paragraph(p) = b {
                    if apply_char {
                        if let Some(st) = &st_opt {
                            p.set_style_all(st.clone());
                        }
                    }
                    if apply_para {
                        if let Some(ps) = &ps_opt {
                            p.apply_para_shape(ps);
                        }
                    }
                }
            }
        } else if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
            if apply_char {
                if let Some(st) = &st_opt {
                    if let Some((a, z)) = char_range {
                        p.apply_style_to_char_range(a, z, |s| *s = st.clone());
                    } else {
                        p.set_style_all(st.clone());
                    }
                }
            }
            if apply_para {
                if let Some(ps) = &ps_opt {
                    p.apply_para_shape(ps);
                }
            }
        }
        self.format_painter_armed = false;
        self.status_message = format!("복사한 모양({})을 적용했습니다.", self.format_painter_mode.label());
    }


    pub fn accept_all_revisions(&mut self) {
        if self.is_read_only() {
            return;
        }
        let tab = self.current_mut();
        tab.push_undo("변경 내용 모두 적용");
        for rev in &mut tab.doc.revisions {
            if rev.accepted.is_none() {
                rev.accepted = Some(true);
            }
        }
        self.status_message = "모든 변경 내용을 적용했습니다.".to_string();
    }

    pub fn reject_all_revisions(&mut self) {
        if self.is_read_only() {
            return;
        }
        let tab = self.current_mut();
        tab.push_undo("변경 내용 모두 거절");
        let entries = tab.doc.revisions.clone();
        for rev in entries.into_iter().rev() {
            if rev.accepted.is_none() {
                if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(rev.block_idx) {
                    if !rev.before.is_empty() || rev.kind != RevisionKind::Format {
                        p.update_text_preserving_runs(&rev.before);
                    }
                }
            }
        }
        for rev in &mut tab.doc.revisions {
            if rev.accepted.is_none() {
                rev.accepted = Some(false);
            }
        }
        self.status_message = "미승인 변경 내용을 원본으로 되돌렸습니다.".to_string();
    }


    pub fn run_search_with_options(&mut self) {
        if self.find_query.trim().is_empty() {
            self.search_hits.clear();
            self.cur_search_hit = None;
            return;
        }
        self.search_hits = find_in_document_with_options(&self.current().doc, &self.find_query, self.find_opts);
        self.cur_search_hit = if self.search_hits.is_empty() { None } else { Some(0) };
    }

}
