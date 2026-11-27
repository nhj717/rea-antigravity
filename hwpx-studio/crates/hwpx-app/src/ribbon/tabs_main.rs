use eframe::egui;
use hwpx_core::{apply_quick_autocorrect, check_proofreading, Block};

use crate::fonts::SkinTheme;
use crate::icons::{ribbon_group, ribbon_large_button, ribbon_small_button, IconKind};
use crate::state::YachaeApp;

use super::default_textbox;


pub(super) fn draw_tab_edit(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();

    ribbon_group(ui, "클립보드", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Cut, "오려두기", false, !ro, &pal).clicked() {
            app.action_cut();
        }
        if ribbon_large_button(ui, IconKind::Copy, "복사하기", false, true, &pal).clicked() {
            app.action_copy();
        }
        let can_paste = !ro && (app.rich_clipboard.has_content() || app.clipboard_block.is_some());
        if ribbon_large_button(ui, IconKind::Paste, "붙이기", false, can_paste, &pal).clicked() {
            app.action_paste();
        }
        if ribbon_large_button(ui, IconKind::StylePainter, "모양 복사", app.format_painter_armed, true, &pal)
            .on_hover_text("모양 복사 / 적용 (Alt+C)")
            .clicked()
        {
            app.trigger_format_painter();
        }
    });

    ribbon_group(ui, "서식", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::CharShape, "글자 모양", false, true, &pal)
            .on_hover_text("글자 모양 (Alt+L)")
            .clicked()
        {
            app.show_char_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::ParaShape, "문단 모양", false, true, &pal)
            .on_hover_text("문단 모양 (Alt+T)")
            .clicked()
        {
            app.show_para_dialog = true;
        }
    });

    ribbon_group(ui, "쪽", &pal, |ui| {
        let is_land = app.current().doc.page.landscape;
        if ribbon_large_button(ui, IconKind::PageSetup, "세로", !is_land, !ro, &pal).clicked() {
            let tab = app.current_mut();
            tab.push_undo("용지 세로 방향");
            tab.doc.page.landscape = false;
        }
        if ribbon_large_button(ui, IconKind::Orientation, "가로", is_land, !ro, &pal).clicked() {
            let tab = app.current_mut();
            tab.push_undo("용지 가로 방향");
            tab.doc.page.landscape = true;
        }
        if ribbon_large_button(ui, IconKind::PageSetup, "편집 용지", false, true, &pal)
            .on_hover_text("편집 용지 (F7)")
            .clicked()
        {
            app.show_page_setup_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::Columns, "다단", app.current().doc.page.columns > 1, !ro, &pal)
            .on_hover_text("1단 / 2단 / 3단 순환")
            .clicked()
        {
            let tab = app.current_mut();
            tab.push_undo("다단 전환");
            tab.doc.page.columns = (tab.doc.page.columns % 3) + 1;
        }
    });

    ribbon_group(ui, "개체", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Shape, "도형", false, !ro, &pal).clicked() {
            app.show_shape_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::Image, "그림", false, !ro, &pal).clicked() {
            app.action_insert_image();
        }
        if ribbon_large_button(ui, IconKind::Table, "표", false, !ro, &pal).clicked() {
            app.show_table_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::TextBox, "글상자", false, !ro, &pal).clicked() {
            app.insert_block_after_selected(
                Block::TextBox(default_textbox(
                    "글상자 제목",
                    "강조할 내용을 입력하세요.",
                    "#1B82D2",
                    "#F0F7FF",
                )),
                "글상자 삽입",
            );
        }
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::Equation, "수식", false, !ro, &pal).clicked() {
                app.show_equation_dialog = true;
            }
            if ribbon_small_button(ui, IconKind::CharMap, "문자표", false, !ro, &pal).clicked() {
                app.show_char_map = true;
            }
        });
    });

    ribbon_group(ui, "찾기 · 교정", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Find, "찾기", false, true, &pal)
            .on_hover_text("찾기 및 찾아 바꾸기 (Ctrl+F)")
            .clicked()
        {
            app.show_find_replace = true;
        }
        if ribbon_large_button(ui, IconKind::Replace, "바꾸기", false, !ro, &pal).clicked() {
            app.show_find_replace = true;
        }
        if ribbon_large_button(ui, IconKind::Sort, "정렬", false, !ro, &pal)
            .on_hover_text("가나다 오름차순 정렬")
            .clicked()
        {
            app.sort_selected(true);
        }
        if ribbon_large_button(ui, IconKind::Spellcheck, "맞춤법", false, true, &pal)
            .on_hover_text("맞춤법 검사 (F8)")
            .clicked()
        {
            app.proof_issues = check_proofreading(&app.current().doc);
            app.show_proof_dialog = true;
        }
    });
}

pub(super) fn draw_tab_view(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();

    ribbon_group(ui, "문서 표시", &pal, |ui| {
        ui.vertical(|ui| {
            ui.checkbox(&mut app.show_crop_marks, "쪽 윤곽 (여백 표시)");
            if ui.checkbox(&mut app.show_para_marks, "문단 부호").changed() {
                app.persist_settings();
            }
        });
        ui.vertical(|ui| {
            ui.checkbox(&mut app.show_format_codes, "조판 부호");
            ui.checkbox(&mut app.show_grid, "격자 보이기");
        });
    });

    ribbon_group(ui, "눈금자", &pal, |ui| {
        ui.vertical(|ui| {
            if ui.checkbox(&mut app.show_rulers, "가로 눈금자").changed() {
                app.persist_settings();
            }
            if ui.checkbox(&mut app.show_vertical_ruler, "세로 눈금자").changed() {
                app.persist_settings();
            }
        });
        ui.vertical(|ui| {
            ui.checkbox(&mut app.ruler_in_cm, "cm 단위 표시");
            ui.label(egui::RichText::new("눈금자 드래그로 여백 조절").size(10.0).color(pal.text_muted));
        });
    });

    ribbon_group(ui, "작업 창", &pal, |ui| {
        ui.vertical(|ui| {
            ui.checkbox(&mut app.show_left_panel, "문서 개요 창");
            ui.checkbox(&mut app.show_inspector, "HWPX XML 검사기");
        });
    });

    ribbon_group(ui, "화면 확대", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Zoom, "쪽 맞춤", (app.zoom - 0.85).abs() < 0.03, true, &pal).clicked() {
            app.zoom = 0.85;
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                if ui.small_button("100%").clicked() {
                    app.zoom = 1.0;
                }
                if ui.small_button("폭 맞춤").clicked() {
                    app.zoom = 1.25;
                }
            });
            ui.horizontal(|ui| {
                if ui.small_button("75%").clicked() {
                    app.zoom = 0.75;
                }
                if ui.small_button("150%").clicked() {
                    app.zoom = 1.5;
                }
            });
        });
    });

    ribbon_group(ui, "스킨 설정", &pal, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for sk in [SkinTheme::Default, SkinTheme::Pastel, SkinTheme::Dark] {
                    let short = match sk {
                        SkinTheme::Default => "기본",
                        SkinTheme::Pastel => "파스텔",
                        SkinTheme::Dark => "다크",
                    };
                    if ui.selectable_label(app.skin == sk, short).clicked() {
                        app.skin = sk;
                    }
                }
            });
            ui.label(egui::RichText::new("우클릭으로도 변경 가능").size(10.0).color(pal.text_muted));
        });
    });
}


pub(super) fn draw_tab_tools(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();

    ribbon_group(ui, "언어 · 상용구", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Hanja, "한자 변환", false, !ro, &pal)
            .on_hover_text("F9")
            .clicked()
        {
            app.show_hanja_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::Snippet, "상용구", false, !ro, &pal)
            .on_hover_text("Ctrl+F3")
            .clicked()
        {
            app.show_snippet_dialog = true;
        }
    });

    ribbon_group(ui, "빠른 교정 · 맞춤법 · 비교", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Spellcheck, "맞춤법", false, true, &pal)
            .on_hover_text("맞춤법 검사 (F8)")
            .clicked()
        {
            app.proof_issues = check_proofreading(&app.current().doc);
            app.show_proof_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::AutoCorrect, "빠른 교정", false, !ro, &pal).clicked() {
            app.current_mut().push_undo("빠른 교정");
            let n = apply_quick_autocorrect(&mut app.current_mut().doc);
            app.status_message = format!("빠른 교정 {n}건 적용됨");
        }
        if ribbon_large_button(ui, IconKind::Compare, "문서 비교", false, true, &pal).clicked() {
            app.action_compare_with_file();
        }
    });

    ribbon_group(ui, "문서 변환", &pal, |ui| {
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::Open, "Markdown 가져오기", false, true, &pal).clicked() {
                app.action_import_markdown();
            }
            if ribbon_small_button(ui, IconKind::ExportDoc, "Markdown 내보내기", false, true, &pal).clicked() {
                app.action_export_markdown();
            }
        });
        if ribbon_large_button(ui, IconKind::ExportDoc, "HTML 저장", false, true, &pal).clicked() {
            app.action_export_html();
        }
    });

    ribbon_group(ui, "개발 · 설정", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::XmlCode, "XML 검사기", app.show_inspector, true, &pal).clicked() {
            app.show_inspector = !app.show_inspector;
        }
        if ribbon_large_button(ui, IconKind::Settings, "환경 설정", false, true, &pal).clicked() {
            app.show_settings_dialog = true;
        }
    });
}

