use eframe::egui;
use hwpx_core::{
    check_proofreading, mask_sensitive_info_with_options, scan_sensitive_info_with_options,
    Block, PageNumberPos, PageSettings, PiiMaskStyle, RevisionViewMode,
};

use crate::config::presets::PAPER_TINT_SWATCHES;
use crate::icons::{ribbon_group, ribbon_large_button, IconKind};
use crate::state::YachaeApp;

fn apply_page_preset(app: &mut YachaeApp, undo_note: &str, preset: PageSettings, keep_chrome: bool) {
    app.current_mut().push_undo(undo_note);
    let mut p = preset;
    if keep_chrome {
        let cur = &app.current().doc.page;
        p.header_text = cur.header_text.clone();
        p.footer_text = cur.footer_text.clone();
        p.page_number_pos = cur.page_number_pos;
    }
    app.current_mut().doc.page = p;
}


pub(super) fn draw_tab_page(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();

    ribbon_group(ui, "편집 용지", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::PageSetup, "편집 용지", false, true, &pal)
            .on_hover_text("편집 용지 상세 설정 (F7)")
            .clicked()
        {
            app.show_page_setup_dialog = true;
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro, egui::Button::new("A4")).clicked() {
                    apply_page_preset(app, "용지 A4", PageSettings::a4(), true);
                }
                if ui.add_enabled(!ro, egui::Button::new("B5")).clicked() {
                    apply_page_preset(app, "용지 B5", PageSettings::b5(), false);
                }
                if ui.add_enabled(!ro, egui::Button::new("Letter")).clicked() {
                    apply_page_preset(app, "용지 Letter", PageSettings::letter(), false);
                }
            });
            ui.horizontal(|ui| {
                let ls = app.current().doc.page.landscape;
                if ui.add_enabled(!ro, egui::SelectableLabel::new(!ls, "세로")).clicked() {
                    app.current_mut().doc.page.landscape = false;
                    app.current_mut().dirty = true;
                }
                if ui.add_enabled(!ro, egui::SelectableLabel::new(ls, "가로")).clicked() {
                    app.current_mut().doc.page.landscape = true;
                    app.current_mut().dirty = true;
                }
            });
        });
    });

    ribbon_group(ui, "여백 · 다단", &pal, |ui| {
        let margin_btn = ribbon_large_button(ui, IconKind::PageSetup, "쪽 여백", false, !ro, &pal)
            .on_hover_text("한컴 표준 여백 프리셋 갤러리");
        let margin_pop_id = ui.make_persistent_id("page_margin_gallery_popup");
        if margin_btn.clicked() && !ro {
            ui.memory_mut(|m| m.toggle_popup(margin_pop_id));
        }
        egui::popup_below_widget(ui, margin_pop_id, &margin_btn, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(185.0);
            for (lbl, l, r, t, b, gut) in [
                ("표준 (좌우30 / 상20 하15)", 30.0_f32, 30.0_f32, 20.0_f32, 15.0_f32, 0.0_f32),
                ("좁게 (좌우15 / 상하15)", 15.0, 15.0, 15.0, 15.0, 0.0),
                ("넓게 (좌우35 / 상25 하25)", 35.0, 35.0, 25.0, 25.0, 0.0),
                ("책 제본 (제본 10mm)", 25.0, 25.0, 20.0, 15.0, 10.0),
            ] {
                if ui.button(lbl).clicked() {
                    let tab = app.current_mut();
                    tab.push_undo("쪽 여백 변경");
                    tab.doc.page.margin_left_mm = l;
                    tab.doc.page.margin_right_mm = r;
                    tab.doc.page.margin_top_mm = t;
                    tab.doc.page.margin_bottom_mm = b;
                    tab.doc.page.gutter_mm = gut;
                    app.status_message = format!("쪽 여백 적용: {lbl}");
                }
            }
            ui.separator();
            if ui.button("사용자 지정 여백 (F7)...").clicked() {
                app.show_page_setup_dialog = true;
            }
        });
        if ribbon_large_button(ui, IconKind::Columns, "단 설정...", false, true, &pal)
            .on_hover_text("다단 개수, 간격, 구분선 상세 설정")
            .clicked()
        {
            app.show_columns_dialog = true;
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro, egui::Button::new("A3")).clicked() {
                    apply_page_preset(app, "용지 A3", PageSettings::a3(), true);
                }
                if ui.add_enabled(!ro, egui::Button::new("Legal")).clicked() {
                    apply_page_preset(app, "용지 Legal", PageSettings::legal(), true);
                }
            });
            ui.horizontal(|ui| {
                let cur_cols = app.current().doc.page.columns;
                for c in [1u8, 2, 3] {
                    if ui
                        .add_enabled(!ro, egui::SelectableLabel::new(cur_cols == c, format!("{c}단")))
                        .clicked()
                    {
                        app.current_mut().doc.page.columns = c;
                        app.current_mut().dirty = true;
                    }
                }
            });
        });
    });

    ribbon_group(ui, "테두리 · 배경", &pal, |ui| {
        ui.vertical(|ui| {
            let mut pb = app.current().doc.page.page_border;
            if ui.add_enabled(!ro, egui::Checkbox::new(&mut pb, "쪽 테두리")).changed() {
                app.current_mut().doc.page.page_border = pb;
                app.current_mut().dirty = true;
            }
            ui.horizontal(|ui| {
                let cur = app.current().doc.page.paper_tint.clone();
                for &(hex, name) in PAPER_TINT_SWATCHES {
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(cur.eq_ignore_ascii_case(hex), name)).clicked() {
                        app.current_mut().doc.page.paper_tint = hex.to_string();
                        app.current_mut().dirty = true;
                    }
                }
            });
        });
    });

    ribbon_group(ui, "쪽 번호 · 머리말", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::HeaderFooter, "머리/꼬리말", false, true, &pal).clicked() {
            app.show_header_footer = true;
        }
        if ribbon_large_button(ui, IconKind::PageNum, "쪽 번호...", false, true, &pal)
            .on_hover_text("9방향 쪽 번호 위치 · 번호 모양 · 줄표 설정")
            .clicked()
        {
            app.show_page_number_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::PageBreak, "쪽 나누기", false, !ro, &pal).clicked() {
            app.insert_block_after_selected(Block::PageBreak, "쪽 나누기");
        }
        ui.vertical(|ui| {
            ui.label("쪽 번호 위치:");
            let mut pn = app.current().doc.page.page_number_pos;
            egui::ComboBox::from_id_salt("page_num_combo")
                .selected_text(pn.label())
                .width(105.0)
                .show_ui(ui, |ui| {
                    for opt in [
                        PageNumberPos::None,
                        PageNumberPos::TopLeft,
                        PageNumberPos::TopCenter,
                        PageNumberPos::TopRight,
                        PageNumberPos::InsideTop,
                        PageNumberPos::OutsideTop,
                        PageNumberPos::BottomLeft,
                        PageNumberPos::BottomCenter,
                        PageNumberPos::BottomRight,
                        PageNumberPos::InsideBottom,
                        PageNumberPos::OutsideBottom,
                    ] {
                        if ui.selectable_label(pn == opt, opt.label()).clicked() {
                            pn = opt;
                            app.current_mut().doc.page.page_number_pos = opt;
                            app.current_mut().dirty = true;
                        }
                    }
                });
        });
    });
}


pub(super) fn draw_tab_security(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let locked = app.current().doc.metadata.read_only;

    ribbon_group(ui, "문서 보호", &pal, |ui| {
        let lbl = if locked { "보호 해제" } else { "읽기 전용" };
        if ribbon_large_button(ui, IconKind::Lock, lbl, locked, true, &pal).clicked() {
            let tab = app.current_mut();
            tab.doc.metadata.read_only = !locked;
            tab.dirty = true;
            app.status_message = if !locked {
                "문서 보호(읽기 전용)가 설정되었습니다.".to_string()
            } else {
                "문서 보호가 해제되었습니다.".to_string()
            };
        }
        let has_pw = app.current().doc.metadata.password_hash.is_some();
        let pw_lbl = if !app.current().session_unlocked {
            "잠금 해제..."
        } else if has_pw {
            "암호 변경..."
        } else {
            "암호 설정..."
        };
        if ribbon_large_button(ui, IconKind::Lock, pw_lbl, has_pw, true, &pal).clicked() {
            app.password_input.clear();
            app.password_confirm.clear();
            app.unlock_attempt.clear();
            app.show_password_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::ExportDoc, "배포용 저장", false, true, &pal)
            .on_hover_text("읽기 전용(배포용) HWPX 파일로 저장")
            .clicked()
        {
            app.action_save_distribution();
        }
    });

    ribbon_group(ui, "개인정보 보호", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Shield, "민감정보 검사", false, true, &pal).clicked() {
            app.pii_findings = scan_sensitive_info_with_options(&app.current().doc, app.pii_options);
            app.show_pii_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::Mask, "즉시 가리기", false, !locked, &pal).clicked() {
            let opts = app.pii_options;
            let style = PiiMaskStyle::from_index(app.pii_mask_style);
            app.current_mut().push_undo("개인정보 가리기");
            let count = mask_sensitive_info_with_options(&mut app.current_mut().doc, opts, style);
            app.status_message = if count > 0 {
                format!("개인정보 {count}건을 '{}' 문자로 마스킹 처리했습니다.", style.ch())
            } else {
                "감지된 개인정보가 없습니다.".to_string()
            };
        }
        if ribbon_large_button(ui, IconKind::CleanMeta, "메타 정리", false, !locked, &pal).clicked() {
            let tab = app.current_mut();
            tab.push_undo("메타데이터 익명화");
            tab.doc.metadata.creator = "익명".to_string();
            tab.doc.metadata.subject.clear();
            tab.doc.metadata.keywords.clear();
            app.status_message = "작성자·주제·키워드 메타데이터를 정리했습니다.".to_string();
        }
    });
}


pub(super) fn draw_tab_review(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();

    ribbon_group(ui, "교정 · 통계", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Spellcheck, "맞춤법 검사", false, true, &pal).clicked() {
            app.proof_issues = check_proofreading(&app.current().doc);
            app.show_proof_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::WordCount, "글자 수/원고지", false, true, &pal).clicked() {
            app.show_word_count = true;
        }
    });

    ribbon_group(ui, "메모", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Memo, "메모 달기", false, !ro, &pal).clicked() {
            let sel = app.current().selected_block;
            app.memo_draft = match app.current().doc.blocks.get(sel) {
                Some(Block::Paragraph(p)) => p.memo.clone().unwrap_or_default(),
                _ => String::new(),
            };
            app.show_memo_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::Delete, "메모 지우기", false, !ro, &pal).clicked() {
            let sel = app.current().selected_block;
            let tab = app.current_mut();
            if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
                p.memo = None;
                tab.dirty = true;
                app.status_message = "선택 문단의 메모를 삭제했습니다.".to_string();
            }
        }
    });

    ribbon_group(ui, "변경 내용 추적", &pal, |ui| {
        let track = app.current().track_changes;
        if ribbon_large_button(ui, IconKind::TrackChanges, "변경 추적", track, true, &pal).clicked() {
            app.current_mut().track_changes = !track;
            app.status_message = if !track {
                "변경 내용 추적이 켜졌습니다.".to_string()
            } else {
                "변경 내용 추적이 꺼졌습니다.".to_string()
            };
        }
        let mut vm = app.current().revision_view_mode;
        let pending_cnt = app.current().doc.revisions.iter().filter(|r| r.accepted.is_none()).count();
        ui.vertical(|ui| {
            egui::ComboBox::from_id_salt("rev_view_mode_combo")
                .selected_text(vm.label())
                .width(116.0)
                .show_ui(ui, |ui| {
                    for opt in [
                        RevisionViewMode::AllMarkup,
                        RevisionViewMode::NoMarkup,
                        RevisionViewMode::Original,
                        RevisionViewMode::Final,
                    ] {
                        if ui.selectable_label(vm == opt, opt.label()).clicked() {
                            vm = opt;
                            app.current_mut().revision_view_mode = opt;
                        }
                    }
                });
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro && pending_cnt > 0, egui::Button::new("모두 적용").small()).clicked() {
                    app.accept_all_revisions();
                }
                if ui.add_enabled(!ro && pending_cnt > 0, egui::Button::new("모두 거절").small()).clicked() {
                    app.reject_all_revisions();
                }
                ui.label(egui::RichText::new(format!("{pending_cnt}건")).size(10.5).color(pal.text_muted));
            });
        });
    });
}

