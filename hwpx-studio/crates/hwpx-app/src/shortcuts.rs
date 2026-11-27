use eframe::egui;
use hwpx_core::Alignment;

use crate::state::YachaeApp;

#[derive(Default)]
struct ShortcutFlags {
    save: bool,
    save_as: bool,
    open: bool,
    new_doc: bool,
    close_doc: bool,
    exit_app: bool,
    undo: bool,
    redo: bool,
    find: bool,
    char_map: bool,
    toggle_ribbon: bool,
    open_page_f7: bool,
    open_spell_f8: bool,
    open_char_alt_l: bool,
    open_para_alt_t: bool,
    format_painter_alt_c: bool,
    toggle_cell_block_f5: bool,
    cell_block_merge: bool,
    cell_block_split: bool,
    open_hanja_f9: bool,
    open_styles_f6: bool,
    select_all_doc: bool,
    open_snippet: bool,
    open_doc_info: bool,
    do_print: bool,
    toggle_insert_mode: bool,
    toggle_bold: bool,
    toggle_italic: bool,
    toggle_underline: bool,
    set_align: Option<Alignment>,
    insert_page_break: bool,
    insert_col_break: bool,
    close_popups: bool,
    clip_copy: bool,
    clip_cut: bool,
    clip_paste: Option<String>,
    arm_ctrl_q: bool,
    clear_ctrl_q: bool,
}

pub fn handle_shortcuts(app: &mut YachaeApp, ctx: &egui::Context) {
    let mut f = ShortcutFlags::default();

    let can_intercept_clip = !app.any_modal_open() && !app.quick_find_focused && {
        let sel = app.current().selected_block;
        let is_para = matches!(app.current().doc.blocks.get(sel), Some(hwpx_core::Block::Paragraph(_)));
        let no_focus = ctx.memory(|m| m.focused()).is_none();
        is_para || no_focus || app.current().cell_block_mode
    };
    if can_intercept_clip {
        ctx.input_mut(|i| {
            i.events.retain(|ev| match ev {
                egui::Event::Copy => { f.clip_copy = true; false }
                egui::Event::Cut => { f.clip_cut = true; false }
                egui::Event::Paste(s) => { f.clip_paste = Some(s.clone()); false }
                _ => true,
            });
        });
    }

    let in_cell_block = app.current().cell_block_mode && !app.any_modal_open();
    let was_pending_ctrl_q = app.pending_ctrl_q;
    ctx.input(|i| collect_key_shortcuts(i, in_cell_block, was_pending_ctrl_q, &mut f));
    apply_shortcut_flags(app, ctx, f);
}

fn collect_key_shortcuts(
    i: &egui::InputState,
    in_cell_block: bool,
    was_pending_ctrl_q: bool,
    f: &mut ShortcutFlags,
) {
    if was_pending_ctrl_q {
        if i.key_pressed(egui::Key::I) {
            f.open_doc_info = true;
            f.clear_ctrl_q = true;
        } else if i.events.iter().any(|ev| matches!(ev, egui::Event::Key { pressed: true, .. })) {
            f.clear_ctrl_q = true;
        }
    }
    if i.key_pressed(egui::Key::Escape) {
        f.close_popups = true;
        f.clear_ctrl_q = true;
    }
    if !i.modifiers.any() {
        if i.key_pressed(egui::Key::Insert) {
            f.toggle_insert_mode = true;
        }
        if i.key_pressed(egui::Key::F5) {
            f.toggle_cell_block_f5 = true;
        }
        if i.key_pressed(egui::Key::F6) {
            f.open_styles_f6 = true;
        }
        if i.key_pressed(egui::Key::F7) {
            f.open_page_f7 = true;
        }
        if i.key_pressed(egui::Key::F8) {
            f.open_spell_f8 = true;
        }
        if i.key_pressed(egui::Key::F9) {
            f.open_hanja_f9 = true;
        }
        if in_cell_block && i.key_pressed(egui::Key::M) {
            f.cell_block_merge = true;
        }
        if in_cell_block && i.key_pressed(egui::Key::S) {
            f.cell_block_split = true;
        }
    }

    if i.modifiers.command && !i.modifiers.alt && !i.modifiers.shift && i.key_pressed(egui::Key::Q) {
        f.arm_ctrl_q = true;
    }
    if (i.modifiers.command || i.modifiers.alt) && !i.modifiers.shift {
        if i.key_pressed(egui::Key::P) {
            f.do_print = true;
        }
        if i.key_pressed(egui::Key::S) {
            f.save = true;
        }
        if i.key_pressed(egui::Key::O) {
            f.open = true;
        }
    }
    if i.modifiers.alt && !i.modifiers.command && !i.modifiers.shift {
        if i.key_pressed(egui::Key::V) { f.save_as = true; }
        if i.key_pressed(egui::Key::L) { f.open_char_alt_l = true; }
        if i.key_pressed(egui::Key::T) { f.open_para_alt_t = true; }
        if i.key_pressed(egui::Key::C) { f.format_painter_alt_c = true; }
        if i.key_pressed(egui::Key::X) { f.exit_app = true; }
    }
    if (i.modifiers.command && !i.modifiers.shift && (i.key_pressed(egui::Key::N) || i.key_pressed(egui::Key::T)))
        || (i.modifiers.alt && !i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::N))
    {
        f.new_doc = true;
    }

    if i.modifiers.command {
        if i.key_pressed(egui::Key::F1) { f.toggle_ribbon = true; }
        if i.key_pressed(egui::Key::F3) { f.open_snippet = true; }
        if i.key_pressed(egui::Key::F4) { f.close_doc = true; }
        if i.key_pressed(egui::Key::F10) { f.char_map = true; }
        if i.key_pressed(egui::Key::Enter) {
            if i.modifiers.shift { f.insert_col_break = true; } else { f.insert_page_break = true; }
        }
        if i.key_pressed(egui::Key::Z) {
            if i.modifiers.shift { f.redo = true; } else { f.undo = true; }
        }
        if i.key_pressed(egui::Key::Y) { f.redo = true; }
        if i.key_pressed(egui::Key::F) || i.key_pressed(egui::Key::H) { f.find = true; }
        if !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::A) { f.select_all_doc = true; }
        if !i.modifiers.shift {
            if i.key_pressed(egui::Key::B) { f.toggle_bold = true; }
            if i.key_pressed(egui::Key::I) { f.toggle_italic = true; }
            if i.key_pressed(egui::Key::U) { f.toggle_underline = true; }
        } else {
            if i.key_pressed(egui::Key::M) || i.key_pressed(egui::Key::J) { f.set_align = Some(Alignment::Justify); }
            if i.key_pressed(egui::Key::L) { f.set_align = Some(Alignment::Left); }
            if i.key_pressed(egui::Key::C) { f.set_align = Some(Alignment::Center); }
            if i.key_pressed(egui::Key::R) { f.set_align = Some(Alignment::Right); }
            if i.key_pressed(egui::Key::T) { f.set_align = Some(Alignment::Distribute); }
            if i.key_pressed(egui::Key::I) { f.set_align = Some(Alignment::Divide); }
        }
    }
}

fn apply_shortcut_flags(app: &mut YachaeApp, ctx: &egui::Context, f: ShortcutFlags) {
    if f.clear_ctrl_q {
        app.pending_ctrl_q = false;
    }
    if f.arm_ctrl_q {
        app.pending_ctrl_q = true;
        app.status_message = "단축키 입력 대기: Ctrl+Q, I (문서 정보)".to_string();
    }
    if f.clip_copy {
        app.action_copy();
    } else if f.clip_cut {
        app.action_cut();
    } else if let Some(pasted) = f.clip_paste {
        app.action_paste_with_fallback(Some(&pasted));
    }

    if f.close_popups {
        app.show_file_backstage = false;
        app.open_tab_dropdown = None;
        app.show_format_painter_dialog = false;
        app.format_painter_armed = false;
        if app.current().cell_block_mode {
            let tab = app.current_mut();
            tab.cell_block_mode = false;
            tab.cell_selection = None;
        }
    }
    if f.open_doc_info {
        app.show_doc_info = true;
    } else if f.toggle_insert_mode {
        app.insert_mode = !app.insert_mode;
        app.status_message = if app.insert_mode {
            "입력 모드: 삽입".to_string()
        } else {
            "입력 모드: 수정 (덮어쓰기)".to_string()
        };
    } else if f.open_page_f7 {
        app.show_page_setup_dialog = true;
    } else if f.open_spell_f8 {
        app.proof_issues = hwpx_core::check_proofreading(&app.current().doc);
        app.show_proof_dialog = true;
    } else if f.open_hanja_f9 {
        app.show_hanja_dialog = true;
    } else if f.open_styles_f6 {
        app.show_styles_dialog = true;
    } else if f.select_all_doc {
        let tab = app.current_mut();
        let n = tab.doc.blocks.len();
        let already_full_para = matches!(
            (tab.doc.blocks.get(tab.selected_block), tab.text_selection),
            (Some(hwpx_core::Block::Paragraph(p)), Some((b, 0, z)))
                if b == tab.selected_block && z >= p.plain_text().chars().count()
        );
        let not_in_para = !matches!(
            tab.doc.blocks.get(tab.selected_block),
            Some(hwpx_core::Block::Paragraph(_))
        );
        if n > 1 && (already_full_para || not_in_para) {
            tab.block_selection = Some((0, n - 1));
            app.status_message = format!("전체 문서 {n}개 블록 선택됨");
        }
    } else if f.open_snippet {
        app.show_snippet_dialog = true;
    } else if f.close_doc {
        let idx = app.active_tab;
        app.close_tab(idx);
    } else if f.do_print {
        app.action_print_preview();
    } else if f.open_char_alt_l {
        app.show_char_dialog = true;
    } else if f.open_para_alt_t {
        app.show_para_dialog = true;
    } else if f.format_painter_alt_c {
        app.trigger_format_painter();
    } else if f.toggle_cell_block_f5 {
        let sel = app.current().selected_block;
        if matches!(app.current().doc.blocks.get(sel), Some(hwpx_core::Block::Table(_))) {
            let tab = app.current_mut();
            tab.cell_block_mode = !tab.cell_block_mode;
            if tab.cell_block_mode {
                let (r, c) = match tab.selected_cell {
                    Some((b, r, c)) if b == sel => (r, c),
                    _ => (0, 0),
                };
                tab.selected_cell = Some((sel, r, c));
                tab.cell_selection = Some((sel, r, c, r, c));
                app.status_message =
                    "셀 블록 선택 모드 (방향키로 범위 지정, M 합치기, S 나누기, Esc 종료)"
                        .to_string();
            } else {
                app.status_message = "셀 블록 선택 모드를 종료했습니다.".to_string();
            }
        }
    } else if f.cell_block_merge {
        app.table_merge_selected();
    } else if f.cell_block_split {
        app.table_split_selected();
    } else if f.toggle_ribbon {
        app.ribbon_collapsed = !app.ribbon_collapsed;
    } else if let Some(align) = f.set_align {
        app.set_selected_alignment(align);
    } else if f.toggle_bold {
        let cur = app.active_para_style().map(|s| s.bold).unwrap_or(false);
        app.apply_char_format("진하게", move |s| s.bold = !cur);
    } else if f.toggle_italic {
        let cur = app.active_para_style().map(|s| s.italic).unwrap_or(false);
        app.apply_char_format("기울임", move |s| s.italic = !cur);
    } else if f.toggle_underline {
        let cur = app.active_para_style().map(|s| s.underline).unwrap_or(false);
        app.apply_char_format("밑줄", move |s| s.underline = !cur);
    } else if f.insert_col_break {
        app.insert_block_after_selected(hwpx_core::Block::ColumnBreak, "단 나누기 삽입");
    } else if f.insert_page_break {
        app.insert_block_after_selected(hwpx_core::Block::PageBreak, "쪽 나누기 삽입");
    } else if f.exit_app {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    } else if f.save_as {
        app.action_save_as();
    } else if f.save {
        app.action_save();
    } else if f.open {
        app.action_open();
    } else if f.new_doc {
        let empty = app.new_default_document();
        app.open_new_tab(empty, "새 문서 탭 열림");
    } else if f.undo {
        if app.current_mut().undo() {
            app.status_message = "되돌림".to_string();
        }
    } else if f.redo {
        if app.current_mut().redo() {
            app.status_message = "다시 실행됨".to_string();
        }
    } else if f.find {
        app.show_find_replace = true;
    } else if f.char_map {
        app.show_char_map = true;
    }
}
