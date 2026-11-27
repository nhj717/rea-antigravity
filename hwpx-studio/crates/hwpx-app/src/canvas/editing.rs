use eframe::egui;
use hwpx_core::config::rules::AUTOCORRECT_RULES;
use hwpx_core::{Block, LineSpacingKind};

use crate::canvas_objects::open_external_url;
use crate::config::metrics::PX_PER_PT;
use crate::fonts::{make_text_format as fonts_make_text_format, parse_hex_color, SkinTheme};
use crate::state::{RibbonTab, YachaeApp};

#[derive(Clone, Copy)]
pub(super) struct CanvasInputFlags {
    pub shift_held: bool,
    pub enter_no_shift: bool,
    pub backspace_pressed: bool,
    pub tab_pressed: bool,
    pub shift_tab_pressed: bool,
    pub ctrl_up: bool,
    pub ctrl_down: bool,
    pub arrow_up: bool,
    pub arrow_down: bool,
}

impl CanvasInputFlags {
    pub fn capture(ui: &egui::Ui) -> Self {
        ui.input(|i| Self {
            shift_held: i.modifiers.shift,
            enter_no_shift: i.key_pressed(egui::Key::Enter) && !i.modifiers.shift && !i.modifiers.command,
            backspace_pressed: i.key_pressed(egui::Key::Backspace),
            tab_pressed: i.key_pressed(egui::Key::Tab) && !i.modifiers.shift,
            shift_tab_pressed: i.key_pressed(egui::Key::Tab) && i.modifiers.shift,
            ctrl_up: i.modifiers.command && i.key_pressed(egui::Key::ArrowUp),
            ctrl_down: i.modifiers.command && i.key_pressed(egui::Key::ArrowDown),
            arrow_up: !i.modifiers.shift && !i.modifiers.command && i.key_pressed(egui::Key::ArrowUp),
            arrow_down: !i.modifiers.shift && !i.modifiers.command && i.key_pressed(egui::Key::ArrowDown),
        })
    }
}

#[derive(Default)]
pub(super) struct CanvasDeferredActions {
    pub move_up: Option<usize>,
    pub move_down: Option<usize>,
    pub duplicate_idx: Option<usize>,
    pub delete_idx: Option<usize>,
    pub split_para: Option<(usize, usize)>,
    pub typing_undo_before: Option<(usize, String)>,
    pub merge_with_prev: Option<usize>,
    pub nav_para: Option<(usize, usize)>,
    pub open_url_target: Option<String>,
    pub select_table: bool,
    pub apply_format_painter: bool,
    pub open_char_dlg: bool,
    pub open_para_dlg: bool,
    pub open_page_dlg: bool,
    pub ctx_cut: bool,
    pub ctx_copy: bool,
    pub ctx_paste: bool,
    pub change_skin: Option<SkinTheme>,
    pub delta_t_mm: f32,
    pub delta_b_mm: f32,
    pub para_metrics: Vec<(usize, (usize, f32, f32))>,
}

impl CanvasDeferredActions {
    pub fn apply(self, app: &mut YachaeApp) {
        if self.delta_t_mm.abs() > 0.01 {
            let tab = app.current_mut();
            tab.doc.page.margin_top_mm = (tab.doc.page.margin_top_mm + self.delta_t_mm).clamp(10.0, 60.0);
            tab.dirty = true;
        }
        if self.delta_b_mm.abs() > 0.01 {
            let tab = app.current_mut();
            tab.doc.page.margin_bottom_mm = (tab.doc.page.margin_bottom_mm + self.delta_b_mm).clamp(10.0, 60.0);
            tab.dirty = true;
        }
        if let Some((b_idx, prev)) = self.typing_undo_before {
            app.current_mut().record_typing_undo(b_idx, &prev);
        }
        if self.select_table {
            app.ribbon_tab = RibbonTab::TableLayout;
        }
        if self.apply_format_painter {
            app.apply_format_painter_to_selected();
        }
        if self.open_char_dlg {
            app.show_char_dialog = true;
        }
        if self.open_para_dlg {
            app.show_para_dialog = true;
        }
        if self.open_page_dlg {
            app.show_page_setup_dialog = true;
        }
        if self.ctx_cut {
            app.action_cut();
        }
        if self.ctx_copy {
            app.action_copy();
        }
        if self.ctx_paste {
            app.action_paste();
        }
        if let Some(sk) = self.change_skin {
            app.skin = sk;
        }
        if let Some((i, split_pos)) = self.split_para {
            let tab = app.current_mut();
            if let Some(Block::Paragraph(p)) = tab.doc.blocks.get(i).cloned() {
                tab.push_undo("문단 나누기");
                let (left, right) = p.split_at_char(split_pos);
                tab.doc.blocks[i] = Block::Paragraph(left);
                tab.doc.blocks.insert(i + 1, Block::Paragraph(right));
                tab.selected_block = i + 1;
                tab.pending_para_focus = Some((i + 1, 0));
            }
        } else if let Some(i) = self.merge_with_prev {
            let tab = app.current_mut();
            if i > 0 {
                if let (Some(Block::Paragraph(_)), Some(Block::Paragraph(cur_p))) =
                    (tab.doc.blocks.get(i - 1), tab.doc.blocks.get(i).cloned())
                {
                    tab.push_undo("문단 합치기");
                    let join_pos = match &mut tab.doc.blocks[i - 1] {
                        Block::Paragraph(prev_p) => {
                            let pos = prev_p.plain_text().chars().count();
                            prev_p.append_paragraph(cur_p);
                            pos
                        }
                        _ => 0,
                    };
                    tab.doc.blocks.remove(i);
                    tab.selected_block = i - 1;
                    tab.pending_para_focus = Some((i - 1, join_pos));
                }
            }
        }
        if let Some(url) = self.open_url_target {
            open_external_url(&url);
            app.status_message = format!("브라우저에서 여는 중: {url}");
        }
        if let Some((target_i, desired_col)) = self.nav_para {
            let tab = app.current_mut();
            tab.selected_block = target_i;
            if let Some(Block::Paragraph(p)) = tab.doc.blocks.get(target_i) {
                let max_c = p.plain_text().chars().count();
                tab.pending_para_focus = Some((target_i, desired_col.min(max_c)));
            }
        } else if let Some(i) = self.move_up {
            let tab = app.current_mut();
            tab.push_undo("블록 위로 이동");
            tab.doc.blocks.swap(i, i - 1);
            tab.selected_block = i - 1;
        } else if let Some(i) = self.move_down {
            let tab = app.current_mut();
            tab.push_undo("블록 아래로 이동");
            tab.doc.blocks.swap(i, i + 1);
            tab.selected_block = i + 1;
        } else if let Some(i) = self.duplicate_idx {
            if let Some(b) = app.current().doc.blocks.get(i).cloned() {
                app.insert_block_after_selected(b, "블록 복제");
            }
        } else if let Some(i) = self.delete_idx {
            let tab = app.current_mut();
            tab.push_undo("블록 삭제");
            tab.doc.blocks.remove(i);
            tab.clamp_selection();
        }
    }
}

pub(super) fn set_block_sel(
    selected_block: &mut usize,
    block_selection: &mut Option<(usize, usize)>,
    idx: usize,
    extend: bool,
) {
    if extend {
        let anchor = block_selection.map_or(*selected_block, |(a, _)| a);
        *selected_block = idx;
        *block_selection = if anchor == idx { None } else { Some((anchor, idx)) };
    } else {
        *selected_block = idx;
        *block_selection = None;
    }
}

/// Implements Overtype (`수정`) mode when `!insert_mode`: newly inserted chars overwrite
/// the same number of characters immediately following the caret (stopping at `\n`).
pub(super) fn apply_overtype_edit(prev: &str, current: &mut String, caret: Option<usize>) -> bool {
    let Some(c_pos) = caret else { return false };
    let old_chars: Vec<char> = prev.chars().collect();
    let new_chars: Vec<char> = current.chars().collect();
    if new_chars.len() <= old_chars.len() || c_pos == 0 || c_pos > new_chars.len() {
        return false;
    }
    let delta = new_chars.len() - old_chars.len();
    if delta > c_pos || new_chars[c_pos - delta..c_pos].contains(&'\n') {
        return false;
    }
    let mut del_end = c_pos;
    let mut removed = 0usize;
    while del_end < new_chars.len() && removed < delta && new_chars[del_end] != '\n' {
        del_end += 1;
        removed += 1;
    }
    if removed == 0 {
        return false;
    }
    let mut rebuilt = String::with_capacity(current.len());
    for &ch in &new_chars[..c_pos] {
        rebuilt.push(ch);
    }
    for &ch in &new_chars[del_end..] {
        rebuilt.push(ch);
    }
    *current = rebuilt;
    true
}

/// Live Hangul quick-autocorrect immediately before the caret when typing shorthand sequences.
pub(super) fn apply_live_autocorrect(text: &mut String, caret: &mut Option<usize>) -> bool {
    let Some(c_pos) = *caret else { return false };
    let chars: Vec<char> = text.chars().collect();
    if c_pos == 0 || c_pos > chars.len() {
        return false;
    }
    let before: String = chars[..c_pos].iter().collect();
    for (pat, rep) in AUTOCORRECT_RULES.iter().copied().filter(|(pat, _)| *pat != "  ") {
        if before.ends_with(pat) {
            let pat_len = pat.chars().count();
            let rep_len = rep.chars().count();
            let start = c_pos - pat_len;
            let mut rebuilt = String::with_capacity(text.len());
            for &ch in &chars[..start] {
                rebuilt.push(ch);
            }
            rebuilt.push_str(rep);
            for &ch in &chars[c_pos..] {
                rebuilt.push(ch);
            }
            *text = rebuilt;
            *caret = Some(start + rep_len);
            return true;
        }
    }
    false
}

pub(super) fn make_text_format(
    st: &hwpx_core::CharStyle,
    line_spacing_pct: u16,
    line_spacing_kind: LineSpacingKind,
    zoom: f32,
    loaded: &crate::fonts::LoadedFonts,
) -> egui::TextFormat {
    let font_px = (st.font_size_pt * PX_PER_PT * zoom).clamp(8.0, 72.0);
    let mut fmt = fonts_make_text_format(st, font_px, loaded, parse_hex_color(&st.text_color));
    let line_h = match line_spacing_kind {
        LineSpacingKind::FixedPt | LineSpacingKind::AtLeastPt => {
            (line_spacing_pct as f32 * PX_PER_PT * zoom).max(font_px * 1.1)
        }
        LineSpacingKind::Percent => (font_px * (line_spacing_pct as f32 / 100.0)).max(font_px * 1.15),
    };
    fmt.line_height = Some(line_h);
    fmt
}

pub(super) fn ensure_image_textures(app: &mut YachaeApp, ctx: &egui::Context) {
    let missing: Vec<(String, Vec<u8>)> = app
        .current()
        .doc
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Image(im) if !app.image_textures.contains_key(&im.id) => {
                Some((im.id.clone(), im.bytes.clone()))
            }
            _ => None,
        })
        .collect();

    for (id, bytes) in missing {
        if let Ok(dyn_img) = image::load_from_memory(&bytes) {
            let rgba = dyn_img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            let tex = ctx.load_texture(format!("hwpx_img_{id}"), color_image, egui::TextureOptions::LINEAR);
            app.image_textures.insert(id, tex);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overtype_and_live_autocorrect_helpers() {
        let mut s = "aXbcd".to_string();
        assert!(apply_overtype_edit("abcd", &mut s, Some(2)));
        assert_eq!(s, "aXcd");

        let mut s2 = "aX\ncd".to_string();
        assert!(!apply_overtype_edit("a\ncd", &mut s2, Some(2)));
        assert_eq!(s2, "aX\ncd");

        let mut ac = "권리(c) 테스트".to_string();
        let mut caret = Some(5);
        assert!(apply_live_autocorrect(&mut ac, &mut caret));
        assert_eq!(ac, "권리© 테스트");
        assert_eq!(caret, Some(3));

        let mut ac2 = "방향->".to_string();
        let mut caret2 = Some(4);
        assert!(apply_live_autocorrect(&mut ac2, &mut caret2));
        assert_eq!(ac2, "방향→");
        assert_eq!(caret2, Some(3));
    }
}
