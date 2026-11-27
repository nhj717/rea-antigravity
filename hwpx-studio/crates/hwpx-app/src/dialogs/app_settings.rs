use eframe::egui;
use hwpx_core::{hash_doc_password, verify_doc_password, Block, CustomStyleDef};

use crate::config::presets::DEFAULT_FONT_CHOICES;
use crate::fonts::{SkinTheme, HANCOM_BLUE, YACHAE_GREEN};
use crate::platform::open_local_file;
use crate::state::{FormatPainterMode, YachaeApp};


pub(super) fn draw_settings_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_settings_dialog {
        return;
    }
    let mut open = app.show_settings_dialog;
    egui::Window::new("환경 설정 (야채한글)")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.checkbox(&mut app.ruler_in_cm, "눈금자 단위를 cm로 표시 (해제 시 mm)");
            ui.checkbox(&mut app.auto_correct_enabled, "빠른 교정 도우미 사용");
            ui.horizontal(|ui| {
                ui.label("화면 스킨:");
                for sk in [SkinTheme::Default, SkinTheme::Pastel, SkinTheme::Dark] {
                    ui.selectable_value(&mut app.skin, sk, sk.label());
                }
            });
            ui.horizontal(|ui| {
                ui.label("기본 글꼴:");
                egui::ComboBox::from_id_salt("default_font_setting")
                    .selected_text(&app.default_font)
                    .show_ui(ui, |ui| {
                        for &f in DEFAULT_FONT_CHOICES {
                            ui.selectable_value(&mut app.default_font, f.to_string(), f);
                        }
                    });
            });
            ui.separator();
            if ui.button("설정 저장").clicked() {
                app.persist_settings();
                app.status_message = "환경 설정이 저장되었습니다.".to_string();
            }
        });
    if app.show_settings_dialog && !open {
        app.persist_settings();
    }
    app.show_settings_dialog = open;
}

/// Classic Hangul 2018 `모양 복사 (Alt+C)` compact dialog
pub(super) fn draw_format_painter_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_format_painter_dialog {
        return;
    }
    let mut open = app.show_format_painter_dialog;
    let mut do_copy = false;
    let mut do_cancel = false;

    egui::Window::new("모양 복사 (Alt+C)")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(290.0)
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new("복사할 서식 범위를 선택하세요:")
                    .strong()
                    .color(HANCOM_BLUE),
            );
            ui.add_space(4.0);
            ui.radio_value(&mut app.format_painter_mode, FormatPainterMode::CharOnly, "글자 모양");
            ui.radio_value(&mut app.format_painter_mode, FormatPainterMode::ParaOnly, "문단 모양");
            ui.radio_value(
                &mut app.format_painter_mode,
                FormatPainterMode::Both,
                "글자 모양과 문단 모양 둘 다 복사",
            );
            ui.add_space(8.0);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("복사(C)").clicked() {
                    do_copy = true;
                }
                if ui.button("취소").clicked() {
                    do_cancel = true;
                }
            });
        });

    if do_copy {
        app.arm_format_painter();
    } else if do_cancel {
        app.show_format_painter_dialog = false;
    } else {
        app.show_format_painter_dialog = open;
    }
}


pub(super) fn draw_cell_split_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_cell_split_dialog {
        return;
    }
    let mut open = app.show_cell_split_dialog;
    let mut close_now = false;
    let ro = app.is_read_only();
    egui::Window::new("셀 나누기 (S)")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(290.0)
        .show(ctx, |ui| {
            let active = app.active_table_cell();
            ui.label(egui::RichText::new("줄 / 칸으로 셀 나누기").strong().color(HANCOM_BLUE));
            egui::Grid::new("cell_split_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label("줄 수 (행):");
                ui.add_enabled(!ro, egui::DragValue::new(&mut app.split_rows).range(1..=8));
                ui.end_row();
                ui.label("칸 수 (열):");
                ui.add_enabled(!ro, egui::DragValue::new(&mut app.split_cols).range(1..=8));
                ui.end_row();
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro && active.is_some(), egui::Button::new("나누기(D)")).clicked() {
                    if let Some((sel, r, c)) = active {
                        let (sr, sc) = (app.split_rows.max(1), app.split_cols.max(1));
                        let tab = app.current_mut();
                        tab.push_undo("셀 R×C 나누기");
                        let ok = match tab.doc.blocks.get_mut(sel) {
                            Some(Block::Table(t)) => t.split_cell_grid(r, c, sr, sc),
                            _ => false,
                        };
                        if ok {
                            tab.cell_selection = None;
                            tab.cell_block_mode = false;
                            app.status_message = format!("선택 셀을 {sr}줄 × {sc}칸으로 나누었습니다.");
                            close_now = true;
                        } else {
                            tab.undo_stack.pop();
                            app.status_message = "셀 나누기에 실패했습니다.".to_string();
                        }
                    }
                }
                if ui.button("합친 셀 되돌리기").clicked() && !ro {
                    if let Some((sel, r, c)) = active {
                        let tab = app.current_mut();
                        tab.push_undo("병합 셀 나누기");
                        if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                            t.split_cell(r, c);
                        }
                        close_now = true;
                    }
                }
                if ui.button("취소").clicked() {
                    close_now = true;
                }
            });
        });
    app.show_cell_split_dialog = open && !close_now;
}


pub(super) fn draw_styles_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_styles_dialog {
        return;
    }
    let mut open = app.show_styles_dialog;
    let mut close_now = false;
    let ro = app.is_read_only();
    egui::Window::new("스타일 (F6)")
        .open(&mut open)
        .collapsible(false)
        .default_width(390.0)
        .show(ctx, |ui| {
            let styles = app.current().doc.styles.clone();
            if app.selected_style_idx >= styles.len() && !styles.is_empty() {
                app.selected_style_idx = 0;
            }
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for (i, st) in styles.iter().enumerate() {
                    let lbl = format!("{} ({} {:.1}pt)", st.name, st.char_style.font_name, st.char_style.font_size_pt);
                    if ui.selectable_label(app.selected_style_idx == i, lbl).clicked() {
                        app.selected_style_idx = i;
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro && !styles.is_empty(), egui::Button::new("선택 스타일 적용")).clicked() {
                    if let Some(sdef) = styles.get(app.selected_style_idx).cloned() {
                        let range = app.current().selected_block_range();
                        let tab = app.current_mut();
                        tab.push_undo(&format!("스타일 적용: {}", sdef.name));
                        for b in &mut tab.doc.blocks[range] {
                            if let Block::Paragraph(p) = b {
                                p.heading = sdef.heading;
                                p.apply_para_shape(&sdef.para_shape);
                                p.set_style_all(sdef.char_style.clone());
                            }
                        }
                        app.status_message = format!("스타일 적용: {}", sdef.name);
                        close_now = true;
                    }
                }
                if ui.add_enabled(!ro, egui::Button::new("현재 서식을 새 스타일로 추가")).clicked() {
                    let sel = app.current().selected_block;
                    if let Some(Block::Paragraph(p)) = app.current().doc.blocks.get(sel).cloned() {
                        let idx = app.current().doc.styles.len() + 1;
                        let new_def = CustomStyleDef {
                            name: format!("사용자 스타일 {idx}"),
                            heading: p.heading,
                            char_style: p.primary_style(),
                            para_shape: p.para_shape(),
                        };
                        let tab = app.current_mut();
                        tab.push_undo("새 스타일 추가");
                        tab.doc.styles.push(new_def);
                        app.selected_style_idx = tab.doc.styles.len() - 1;
                    }
                }
                if ui.add_enabled(!ro && styles.len() > 5 && app.selected_style_idx >= 5, egui::Button::new("삭제")).clicked() {
                    let idx = app.selected_style_idx;
                    let tab = app.current_mut();
                    tab.push_undo("스타일 삭제");
                    tab.doc.styles.remove(idx);
                    app.selected_style_idx = idx.saturating_sub(1);
                }
            });
        });
    app.show_styles_dialog = open && !close_now;
}

pub(super) fn draw_password_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_password_dialog {
        return;
    }
    let mut open = app.show_password_dialog;
    let mut close_now = false;
    let has_pw = app.current().doc.metadata.password_hash.is_some();
    let unlocked = app.current().session_unlocked;
    egui::Window::new("문서 암호 설정 / 잠금")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(340.0)
        .show(ctx, |ui| {
            if has_pw && !unlocked {
                ui.label(egui::RichText::new("이 문서는 암호로 보호되어 있습니다.").strong().color(egui::Color32::from_rgb(185, 28, 28)));
                ui.add(egui::TextEdit::singleline(&mut app.unlock_attempt).password(true).hint_text("현재 문서 암호 입력"));
                if ui.button("잠금 해제").clicked() {
                    let ok = app.current().doc.metadata.password_hash.as_deref()
                        .map(|h| verify_doc_password(&app.unlock_attempt, h))
                        .unwrap_or(false);
                    if ok {
                        app.current_mut().session_unlocked = true;
                        app.status_message = "문서 암호 잠금이 해제되었습니다.".to_string();
                        close_now = true;
                    } else {
                        app.status_message = "문서 암호가 일치하지 않습니다.".to_string();
                    }
                }
            } else {
                ui.label(if has_pw { "현재 문서 암호가 설정되어 있습니다." } else { "문서를 보호할 새 암호를 입력하세요." });
                ui.add(egui::TextEdit::singleline(&mut app.password_input).password(true).hint_text("새 암호"));
                ui.add(egui::TextEdit::singleline(&mut app.password_confirm).password(true).hint_text("새 암호 확인"));
                ui.horizontal(|ui| {
                    if ui.button("암호 설정(S)").clicked() {
                        if !app.password_input.is_empty() && app.password_input == app.password_confirm {
                            let h = hash_doc_password(&app.password_input);
                            let tab = app.current_mut();
                            tab.push_undo("문서 암호 설정");
                            tab.doc.metadata.password_hash = Some(h);
                            tab.session_unlocked = true;
                            app.status_message = "문서 암호가 설정되었습니다.".to_string();
                            close_now = true;
                        } else {
                            app.status_message = "암호가 비어 있거나 일치하지 않습니다.".to_string();
                        }
                    }
                    if has_pw && ui.button("암호 해제").clicked() {
                        let tab = app.current_mut();
                        tab.push_undo("문서 암호 제거");
                        tab.doc.metadata.password_hash = None;
                        tab.session_unlocked = true;
                        app.status_message = "문서 암호를 해제했습니다.".to_string();
                        close_now = true;
                    }
                    if ui.button("취소").clicked() {
                        close_now = true;
                    }
                });
            }
        });
    app.show_password_dialog = open && !close_now;
}

pub(super) fn draw_print_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_print_dialog {
        return;
    }
    let mut open = app.show_print_dialog;
    let mut close_now = false;
    egui::Window::new("인쇄 및 미리 보기 (Ctrl+P)")
        .open(&mut open)
        .collapsible(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            let doc = &app.current().doc;
            let pages = app.current().cached_page_count.max(1);
            ui.label(egui::RichText::new(format!("문서: {}", doc.metadata.title)).strong());
            ui.label(format!("예상 인쇄 매수: {pages}쪽 · 용지 {:.0}×{:.0} mm · {}단", doc.page.width_mm, doc.page.height_mm, doc.page.columns));
            ui.label(egui::RichText::new("내장 순수 Rust PDF 엔진 또는 브라우저 인쇄 대화상자로 출력합니다.").size(10.5).color(YACHAE_GREEN));
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("인쇄용 PDF 열기 (벡터 출력)").clicked() {
                    app.action_print_pdf();
                    close_now = true;
                }
                if ui.button("HTML 인쇄 미리보기").clicked() {
                    let tmp = std::env::temp_dir().join("yachae_hangul_print_preview.html");
                    let html = hwpx_core::to_html(&app.current().doc);
                    if std::fs::write(&tmp, html).is_ok() {
                        open_local_file(&tmp);
                        app.status_message = "인쇄 미리보기를 열었습니다 (Ctrl+P로 인쇄).".to_string();
                    }
                    close_now = true;
                }
                if ui.button("닫기").clicked() {
                    close_now = true;
                }
            });
        });
    app.show_print_dialog = open && !close_now;
}
