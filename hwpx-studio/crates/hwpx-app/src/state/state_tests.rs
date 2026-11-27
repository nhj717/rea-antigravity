#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use eframe::egui;
    use hwpx_core::*;

    use crate::fonts::LoadedFonts;
    use super::super::*;

    use hwpx_core::{ShapeBlock, Table, TextBoxBlock};

    #[test]
    fn multi_block_align_cell_9way_and_sort() {
        let mut app = YachaeApp::new(LoadedFonts::default());
        let mut doc = Document::empty();
        doc.blocks = vec![
            Block::Paragraph(Paragraph::new_text("다람쥐")),
            Block::Paragraph(Paragraph::new_text("가방")),
            Block::Paragraph(Paragraph::new_text("나비")),
            Block::Table(Table::new(3, 2)),
            Block::TextBox(TextBoxBlock {
                title: "상자".into(),
                text: "내용".into(),
                border_color: "#2B7CD3".into(),
                fill_color: "#FFFFFF".into(),
                alignment: Alignment::Left,
                ..Default::default()
            }),
            Block::Shape(ShapeBlock::new(ShapeKind::Rectangle, "도형")),
        ];
        app.open_new_tab(doc, "test");

        app.current_mut().select_block(0, false);
        app.current_mut().select_block(2, true);
        assert_eq!(app.current().selected_block_range(), 0..=2);
        app.set_selected_alignment(Alignment::Distribute);
        for i in 0..=2 {
            let Block::Paragraph(p) = &app.current().doc.blocks[i] else { panic!() };
            assert_eq!(p.alignment, Alignment::Distribute);
        }

        app.sort_selected(true);
        let texts: Vec<String> = (0..=2)
            .map(|i| match &app.current().doc.blocks[i] {
                Block::Paragraph(p) => p.plain_text(),
                _ => String::new(),
            })
            .collect();
        assert_eq!(texts, vec!["가방", "나비", "다람쥐"]);

        app.current_mut().select_block(3, false);
        app.current_mut().selected_cell = Some((3, 1, 1));
        app.set_selected_cell_9way_align(Alignment::Right, VertAlign::Bottom);
        assert_eq!(app.active_alignment(), Alignment::Right);
        assert_eq!(app.active_cell_vert_align(), Some(VertAlign::Bottom));

        app.current_mut().select_block(4, false);
        app.set_selected_alignment(Alignment::Center);
        assert_eq!(app.active_alignment(), Alignment::Center);

        app.current_mut().select_block(5, false);
        app.set_selected_alignment(Alignment::Right);
        assert_eq!(app.active_alignment(), Alignment::Right);
    }

    #[test]
    fn format_painter_and_table_actions_and_rich_clipboard() {
        let mut app = YachaeApp::new(LoadedFonts::default());
        let mut doc = Document::empty();
        let mut p0 = Paragraph::new_text("가나다라마바사");
        p0.alignment = Alignment::Center;
        p0.line_spacing_pct = 200;
        p0.apply_style_to_char_range(0, 3, |s| {
            s.bold = true;
            s.text_color = "#112233".to_string();
        });
        let p1 = Paragraph::new_text("대상 문단");
        let tbl = Table::new(3, 3);
        doc.blocks = vec![Block::Paragraph(p0), Block::Paragraph(p1), Block::Table(tbl)];
        app.open_new_tab(doc, "phase3");

        // Format painter Both mode
        app.current_mut().select_block(0, false);
        app.current_mut().text_selection = Some((0, 0, 3));
        app.format_painter_mode = FormatPainterMode::Both;
        app.arm_format_painter();
        assert!(app.format_painter_armed);

        app.current_mut().select_block(1, false);
        app.current_mut().text_selection = None;
        app.trigger_format_painter();
        assert!(!app.format_painter_armed);
        let Block::Paragraph(p1_after) = &app.current().doc.blocks[1] else { panic!() };
        assert_eq!(p1_after.alignment, Alignment::Center);
        assert_eq!(p1_after.line_spacing_pct, 200);
        assert!(p1_after.primary_style().bold);
        assert_eq!(p1_after.primary_style().text_color, "#112233");

        // Rich cut & paste preserves runs
        app.current_mut().select_block(0, false);
        app.current_mut().text_selection = Some((0, 0, 3));
        app.action_cut();
        let Block::Paragraph(p0_cut) = &app.current().doc.blocks[0] else { panic!() };
        assert_eq!(p0_cut.plain_text(), "라마바사");
        app.current_mut().text_selection = Some((0, 4, 4));
        app.action_paste();
        let Block::Paragraph(p0_pasted) = &app.current().doc.blocks[0] else { panic!() };
        assert_eq!(p0_pasted.plain_text(), "라마바사가나다");
        assert!(p0_pasted.style_at_char(4).bold);

        // Table active-cell insert/delete/merge/split & swatch coloring
        app.current_mut().select_block(2, false);
        app.current_mut().selected_cell = Some((2, 1, 1));
        app.table_insert_row(true);
        app.table_insert_col(false);
        let Block::Table(t) = &app.current().doc.blocks[2] else { panic!() };
        assert_eq!(t.row_count(), 4);
        assert_eq!(t.col_count(), 4);

        app.current_mut().cell_selection = Some((2, 1, 1, 2, 2));
        app.table_set_cell_bg(Some("#DCEBFF"));
        app.table_set_cell_border(Some("#7DA7D9"));
        app.table_merge_selected();
        let Block::Table(t) = &app.current().doc.blocks[2] else { panic!() };
        assert_eq!(t.rows[1].cells[1].row_span, 2);
        assert_eq!(t.rows[1].cells[1].col_span, 2);
        assert_eq!(t.rows[1].cells[1].bg_color.as_deref(), Some("#DCEBFF"));
        assert_eq!(t.rows[1].cells[1].border_color.as_deref(), Some("#7DA7D9"));

        app.current_mut().selected_cell = Some((2, 1, 1));
        app.table_split_selected();
        let Block::Table(t) = &app.current().doc.blocks[2] else { panic!() };
        assert_eq!(t.rows[1].cells[1].row_span, 1);
        assert!(!t.rows[2].cells[2].hidden);
    }

    #[test]
    fn quick_fixes_append_preserves_runs_default_font_and_serif_bold() {
        let mut app = YachaeApp::new(LoadedFonts::default());
        app.default_font = "맑은 고딕".to_string();
        let fresh = app.new_default_document();
        let Block::Paragraph(fp) = &fresh.blocks[0] else { panic!() };
        assert_eq!(fp.primary_style().font_name, "맑은 고딕");

        let mut p = Paragraph::new_text("앞부분강조끝부분");
        p.apply_style_to_char_range(3, 5, |s| {
            s.bold = true;
            s.text_color = "#2B7CD3".to_string();
        });
        let mut doc = Document::empty();
        doc.blocks = vec![Block::Paragraph(p)];
        app.open_new_tab(doc, "append_test");
        app.current_mut().select_block(0, false);
        app.current_mut().text_selection = Some((0, 4, 4));
        app.append_text_to_selected_para("★");
        let Block::Paragraph(pa) = &app.current().doc.blocks[0] else { panic!() };
        assert_eq!(pa.plain_text(), "앞부분강★조끝부분");
        assert!(pa.style_at_char(4).bold);
        assert_eq!(pa.style_at_char(4).text_color, "#2B7CD3");
        assert!(!pa.style_at_char(0).bold);

        // Serif bold uses hcr_batang_bold (not gothic_bold!) when available
        let loaded = LoadedFonts {
            has_hcr_batang: true,
            has_hcr_batang_bold: true,
            has_gothic: true,
            has_gothic_bold: true,
            ..Default::default()
        };
        let fid = crate::fonts::font_id_for(
            &CharStyle {
                font_name: "함초롬바탕".to_string(),
                bold: true,
                ..Default::default()
            },
            14.0,
            &loaded,
        );
        assert_eq!(fid.family, egui::FontFamily::Name("hcr_batang_bold".into()));
    }

    #[test]
    fn p1_table_cell_rich_format_collapsed_caret_and_track_changes() {
        let mut app = YachaeApp::new(LoadedFonts::default());
        let mut doc = Document::empty();
        doc.blocks = vec![
            Block::Paragraph(Paragraph::new_text("가나다라")),
            Block::Table(Table::new(12, 2)),
            Block::ColumnBreak,
            Block::Paragraph(Paragraph::new_text("둘째 단")),
        ];
        app.open_new_tab(doc, "p1");

        // Collapsed-caret pending style sets pending_char_style without corrupting existing text
        app.current_mut().select_block(0, false);
        app.current_mut().text_selection = Some((0, 2, 2));
        app.apply_char_format("기울임", |s| s.italic = true);
        assert!(app.current().pending_char_style.as_ref().map(|(_, _, st)| st.italic).unwrap_or(false));
        assert!(!app.current().doc.blocks.first().and_then(|b| match b { Block::Paragraph(p) => Some(p.style_at_char(0).italic), _ => None }).unwrap_or(true));

        // Table cell rich formatting (font, size, italic, color, highlight)
        app.current_mut().select_block(1, false);
        app.current_mut().selected_cell = Some((1, 0, 1));
        app.apply_char_format("셀 서식", |s| {
            s.italic = true;
            s.underline = true;
            s.font_size_pt = 14.0;
            s.text_color = "#1D4ED8".to_string();
        });
        let st = app.active_para_style().expect("cell style");
        assert!(st.italic && st.underline && (st.font_size_pt - 14.0).abs() < 0.1);
        assert_eq!(st.text_color, "#1D4ED8");

        // Row-split pagination + ColumnBreak
        app.current_mut().doc.page.columns = 2;
        let pages = crate::pagination::paginate_document(&app.current().doc, &HashMap::new(), 520.0, 200.0, 12.0, 1.0);
        assert!(pages.iter().flat_map(|p| p.slice_cols.iter().flatten()).any(|s| matches!(s, crate::pagination::BlockSlice::TableRows { .. })));

        // Track changes accept / reject
        app.current_mut().select_block(0, false);
        app.current_mut().text_selection = None;
        app.current_mut().track_changes = true;
        app.apply_char_format("추적 테스트", |s| s.bold = true);
        assert!(!app.current().doc.revisions.is_empty());
        app.accept_all_revisions();
        assert!(app.current().doc.revisions.iter().all(|r| r.accepted == Some(true)));
    }
}
