#[cfg(test)]
mod tests {
    use eframe::egui;
    use hwpx_core::{
        hash_doc_password, verify_doc_password, Block, Document, GutterSide, PageSettings,
        ParaShape, Paragraph, ScriptScope, TabAlign, TabLeader, TabStop, Table,
    };

    use super::super::char_shape::draw_char_shape_dialog;
    use super::super::page::draw_page_setup_dialog;
    use super::super::para_shape::draw_para_shape_dialog;
    use super::super::draw_all_dialogs;
    use crate::fonts::LoadedFonts;
    use crate::state::YachaeApp;

    #[test]
    fn p2_dialogs_drafts_split_cell_grid_password_and_headless_ui() {
        let mut app = YachaeApp::new(LoadedFonts::default());
        let mut doc = Document::empty();
        doc.blocks = vec![
            Block::Paragraph(Paragraph::new_text("대화상자 테스트 문단")),
            Block::Table(Table::new(2, 2)),
        ];
        app.open_new_tab(doc, "p2_dialogs");
        app.current_mut().select_block(0, false);

        // 1. CharStyle transactional draft cancel leaves doc untouched; commit updates script + 10-effects
        let ctx = egui::Context::default();
        app.show_char_dialog = true;
        let _ = ctx.run(egui::RawInput::default(), |ctx| draw_char_shape_dialog(&mut app, ctx));
        assert!(app.char_draft.is_some());
        if let Some(ref mut d) = app.char_draft {
            d.outline = true;
            d.emboss = true;
            d.superscript = true;
            d.set_font_for_script(ScriptScope::Latin, "Calibri");
        }
        // Cancel discards draft
        app.show_char_dialog = false;
        let _ = ctx.run(egui::RawInput::default(), |ctx| draw_char_shape_dialog(&mut app, ctx));
        assert!(app.char_draft.is_none());
        let Block::Paragraph(p0) = &app.current().doc.blocks[0] else { panic!() };
        assert!(!p0.primary_style().outline);

        // Commit modified CharStyle through apply_char_format
        app.show_char_dialog = true;
        let _ = ctx.run(egui::RawInput::default(), |ctx| draw_char_shape_dialog(&mut app, ctx));
        let mut committed = app.char_draft.take().unwrap();
        committed.outline = true;
        committed.emboss = true;
        committed.set_font_for_script(ScriptScope::Latin, "Calibri");
        app.apply_char_format("글자 모양 변경", move |s| *s = committed.clone());
        let Block::Paragraph(p0) = &app.current().doc.blocks[0] else { panic!() };
        assert!(p0.primary_style().outline && p0.primary_style().emboss);
        assert_eq!(p0.primary_style().font_for_script(ScriptScope::Latin), "Calibri");
        app.show_char_dialog = false;

        // 2. ParaShape transactional draft (tab stops, line grid, borders)
        app.show_para_dialog = true;
        let _ = ctx.run(egui::RawInput::default(), |ctx| draw_para_shape_dialog(&mut app, ctx));
        let mut ps: ParaShape = app.para_draft.take().unwrap();
        ps.tab_stops.push(TabStop {
            pos_pt: 120.0,
            align: TabAlign::Right,
            leader: TabLeader::Dot,
        });
        ps.border_color = Some("#2B7CD3".to_string());
        ps.use_line_grid = true;
        if let Some(Block::Paragraph(p)) = app.current_mut().doc.blocks.get_mut(0) {
            p.apply_para_shape(&ps);
        }
        let Block::Paragraph(p0_after) = &app.current().doc.blocks[0] else { panic!() };
        let round_ps = p0_after.para_shape();
        assert_eq!(round_ps.tab_stops.len(), 1);
        assert_eq!(round_ps.tab_stops[0].leader, TabLeader::Dot);
        assert_eq!(round_ps.border_color.as_deref(), Some("#2B7CD3"));
        assert!(round_ps.use_line_grid);
        app.show_para_dialog = false;

        // 3. PageSettings::a3 + GutterSide::BothSides + line_grid
        app.show_page_setup_dialog = true;
        let _ = ctx.run(egui::RawInput::default(), |ctx| draw_page_setup_dialog(&mut app, ctx));
        let mut pg = PageSettings::a3();
        pg.gutter_mm = 12.0;
        pg.gutter_side = GutterSide::BothSides;
        pg.line_grid = 28;
        app.current_mut().doc.page = pg;
        assert!((app.current().doc.page.width_mm - 297.0).abs() < 0.1);
        assert_eq!(app.current().doc.page.gutter_side, GutterSide::BothSides);
        assert_eq!(app.current().doc.page.line_grid, 28);
        app.show_page_setup_dialog = false;

        // 4. Table::split_cell_grid splits 1 cell into 2x2 grid
        let Block::Table(t) = &mut app.current_mut().doc.blocks[1] else { panic!() };
        assert!(t.split_cell_grid(0, 0, 2, 2));
        assert_eq!(t.row_count(), 3);
        assert_eq!(t.col_count(), 3);

        // 5. Password hash lock & unlock state
        let h = hash_doc_password("yachae-secret");
        assert!(verify_doc_password("yachae-secret", &h));
        assert!(!verify_doc_password("wrong", &h));
        app.current_mut().doc.metadata.password_hash = Some(h);
        app.current_mut().session_unlocked = false;
        assert!(app.is_read_only());
        app.current_mut().session_unlocked = true;
        assert!(!app.is_read_only());

        // 6. Headless egui smoke render of P2 & extra HWP dialogs (zero panics)
        app.show_find_replace = true;
        app.show_doc_info = true;
        app.show_hanja_dialog = true;
        app.show_snippet_dialog = true;
        app.show_proof_dialog = true;
        app.show_cell_split_dialog = true;
        app.show_columns_dialog = true;
        app.show_page_number_dialog = true;
        app.show_styles_dialog = true;
        app.show_password_dialog = true;
        app.show_print_dialog = true;
        let _ = ctx.run(egui::RawInput::default(), |ctx| draw_all_dialogs(&mut app, ctx));
    }
}
