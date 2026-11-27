use eframe::egui;
use hwpx_core::{
    apply_proofreading_fix, mask_sensitive_info_with_options, scan_sensitive_info_with_options,
    Block, DiffLine, PiiMaskStyle,
};

use crate::fonts::{HANCOM_BLUE, YACHAE_GREEN};
use crate::state::YachaeApp;


pub(super) fn draw_word_count_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_word_count {
        return;
    }
    let mut open = app.show_word_count;
    let stats = app.current().doc.stats();
    egui::Window::new("문서 통계 / 글자 수 세기")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            egui::Grid::new("stats_grid").striped(true).num_columns(2).show(ui, |ui| {
                ui.label("글자 (공백 포함)");
                ui.label(egui::RichText::new(format!("{} 자", stats.chars)).strong());
                ui.end_row();
                ui.label("글자 (공백 제외)");
                ui.label(egui::RichText::new(format!("{} 자", stats.chars_no_spaces)).strong());
                ui.end_row();
                ui.label("낱말 (단어)");
                ui.label(format!("{} 개", stats.words));
                ui.end_row();
                ui.label("줄 수");
                ui.label(format!("{} 줄", stats.lines));
                ui.end_row();
                ui.label("문단 수");
                ui.label(format!("{} 문단", stats.paragraphs));
                ui.end_row();
                ui.label("표 / 그림");
                ui.label(format!("표 {}개 · 그림 {}개", stats.tables, stats.images));
                ui.end_row();
                ui.label("원고지 (200자 기준)");
                ui.label(
                    egui::RichText::new(format!("{:.1} 매", stats.manuscript_pages_200))
                        .strong()
                        .color(HANCOM_BLUE),
                );
                ui.end_row();
            });
        });
    app.show_word_count = open;
}

pub(super) fn draw_doc_info_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_doc_info {
        app.meta_draft = None;
        return;
    }
    if app.meta_draft.is_none() {
        app.meta_draft = Some(app.current().doc.metadata.clone());
    }
    let mut open = app.show_doc_info;
    let ro = app.is_read_only();
    let stats = app.current().doc.stats();
    let pages = app.current().cached_page_count.max(1);
    let path_str = app.current().file_path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "(저장되지 않은 새 문서)".to_string());
    let mut used_fonts: Vec<String> = Vec::new();
    for b in &app.current().doc.blocks {
        if let Block::Paragraph(p) = b {
            for r in &p.runs {
                if !used_fonts.contains(&r.style.font_name) {
                    used_fonts.push(r.style.font_name.clone());
                }
            }
        }
    }
    let mut commit_meta = None;
    let mut cancel_now = false;

    egui::Window::new("문서 정보 (Ctrl+Q, I)")
        .open(&mut open)
        .collapsible(false)
        .default_width(430.0)
        .show(ctx, |ui| {
            let Some(ref mut meta) = app.meta_draft else { return; };
            ui.horizontal(|ui| {
                ui.selectable_value(&mut app.doc_info_tab, 0, "일반");
                ui.selectable_value(&mut app.doc_info_tab, 1, "문서 요약");
                ui.selectable_value(&mut app.doc_info_tab, 2, "문서 통계");
                ui.selectable_value(&mut app.doc_info_tab, 3, "글꼴 정보");
                ui.selectable_value(&mut app.doc_info_tab, 4, "보안");
            });
            ui.separator();
            match app.doc_info_tab {
                0 => {
                    egui::Grid::new("doc_info_gen").num_columns(2).show(ui, |ui| {
                        ui.label("파일 위치:"); ui.label(&path_str); ui.end_row();
                        ui.label("파일 형식:"); ui.label("KS X 6101 (OWPML 1.4 / .hwpx)"); ui.end_row();
                        ui.label("만든 날짜:"); ui.label(&meta.created_date); ui.end_row();
                        ui.label("수정한 날짜:"); ui.label(&meta.modified_date); ui.end_row();
                    });
                }
                1 => {
                    egui::Grid::new("doc_info_grid").num_columns(2).show(ui, |ui| {
                        ui.label("제목"); ui.add(egui::TextEdit::singleline(&mut meta.title).interactive(!ro)); ui.end_row();
                        ui.label("지은이"); ui.add(egui::TextEdit::singleline(&mut meta.creator).interactive(!ro)); ui.end_row();
                        ui.label("주제"); ui.add(egui::TextEdit::singleline(&mut meta.subject).interactive(!ro)); ui.end_row();
                        ui.label("키워드"); ui.add(egui::TextEdit::singleline(&mut meta.keywords).interactive(!ro)); ui.end_row();
                        ui.label("설명"); ui.add(egui::TextEdit::multiline(&mut meta.description).desired_rows(2).interactive(!ro)); ui.end_row();
                    });
                }
                2 => {
                    egui::Grid::new("doc_info_stats").num_columns(2).show(ui, |ui| {
                        ui.label("쪽 수:"); ui.label(format!("{pages}쪽")); ui.end_row();
                        ui.label("문단 / 표 / 그림:"); ui.label(format!("{} / {} / {}", stats.paragraphs, stats.tables, stats.images)); ui.end_row();
                        ui.label("글자 (공백 포함 / 제외):"); ui.label(format!("{} / {}", stats.chars, stats.chars_no_spaces)); ui.end_row();
                        ui.label("낱말 / 원고지:"); ui.label(format!("{}개 / {:.1}매", stats.words, stats.manuscript_pages_200)); ui.end_row();
                    });
                }
                3 => {
                    ui.label("문서에서 사용 중인 글꼴:");
                    for f in &used_fonts {
                        ui.label(format!("• {f}"));
                    }
                }
                _ => {
                    ui.label(format!("읽기 전용(배포 보호): {}", if meta.read_only { "사용 중" } else { "해제됨" }));
                    ui.label(format!("문서 암호 보호: {}", if meta.password_hash.is_some() { "설정됨" } else { "미설정" }));
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro, egui::Button::new("확인").min_size(egui::vec2(70.0, 24.0))).clicked() {
                    commit_meta = Some(meta.clone());
                }
                if ui.button("취소").clicked() {
                    cancel_now = true;
                }
            });
        });

    if let Some(m) = commit_meta {
        let tab = app.current_mut();
        tab.push_undo("문서 정보 수정");
        tab.doc.metadata = m;
        app.show_doc_info = false;
        app.meta_draft = None;
    } else if cancel_now || !open {
        app.show_doc_info = false;
        app.meta_draft = None;
    }
}


pub(super) fn draw_pii_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_pii_dialog {
        return;
    }
    let mut open = app.show_pii_dialog;
    egui::Window::new("개인 정보 보호하기")
        .open(&mut open)
        .collapsible(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.label(egui::RichText::new("개인 정보 선택 사항").strong().color(HANCOM_BLUE));
            let mut opts_changed = false;
            egui::Grid::new("pii_cat_grid").num_columns(2).spacing([24.0, 4.0]).show(ui, |ui| {
                opts_changed |= ui.checkbox(&mut app.pii_options.phone, "전화번호 (010-XXXX-XXXX)").changed();
                opts_changed |= ui.checkbox(&mut app.pii_options.rrn, "주민등록번호 (6-7자리)").changed();
                ui.end_row();
                opts_changed |= ui.checkbox(&mut app.pii_options.email, "전자 우편 (이메일)").changed();
                opts_changed |= ui.checkbox(&mut app.pii_options.card_or_account, "계좌/신용카드 번호").changed();
                ui.end_row();
            });
            if opts_changed {
                app.pii_findings = scan_sensitive_info_with_options(&app.current().doc, app.pii_options);
            }
            ui.separator();
            ui.label(egui::RichText::new("보호 문자 선택").strong().color(HANCOM_BLUE));
            ui.horizontal(|ui| {
                ui.radio_value(&mut app.pii_mask_style, 0, "******");
                ui.radio_value(&mut app.pii_mask_style, 1, "~~~~~~");
                ui.radio_value(&mut app.pii_mask_style, 2, "XXXXXX");
            });
            ui.separator();
            if app.pii_findings.is_empty() {
                ui.label(egui::RichText::new("감지된 민감한 개인정보가 없습니다.").color(YACHAE_GREEN));
            } else {
                ui.label(format!("감지된 항목: {}건", app.pii_findings.len()));
                egui::ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                    for f in &app.pii_findings {
                        ui.label(format!("[블록 {}] {} : {}", f.block_index + 1, f.kind, f.matched));
                    }
                });
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("다시 찾기 (F)").clicked() {
                    app.pii_findings = scan_sensitive_info_with_options(&app.current().doc, app.pii_options);
                }
                if ui
                    .add_enabled(!app.is_read_only(), egui::Button::new("모두 보호 (A)"))
                    .clicked()
                {
                    let opts = app.pii_options;
                    let style = PiiMaskStyle::from_index(app.pii_mask_style);
                    app.current_mut().push_undo("개인정보 보호 마스킹");
                    let n = mask_sensitive_info_with_options(&mut app.current_mut().doc, opts, style);
                    app.pii_findings = scan_sensitive_info_with_options(&app.current().doc, opts);
                    app.status_message = format!("개인정보 {n}건을 '{}' 문자로 보호 처리했습니다.", style.ch());
                }
            });
        });
    app.show_pii_dialog = open;
}

pub(super) fn draw_proof_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_proof_dialog {
        return;
    }
    let mut open = app.show_proof_dialog;
    let ro = app.is_read_only();
    egui::Window::new("맞춤법 / 띄어쓰기 기초 검사 (F8)")
        .open(&mut open)
        .collapsible(false)
        .default_width(470.0)
        .show(ctx, |ui| {
            if app.proof_issues.is_empty() {
                ui.label(egui::RichText::new("발견된 오류가 없습니다.").color(YACHAE_GREEN));
            } else {
                ui.horizontal(|ui| {
                    ui.label(format!("검토 권장 항목: {}건", app.proof_issues.len()));
                    if ui.add_enabled(!ro, egui::Button::new("모두 자동 고치기")).clicked() {
                        let list = app.proof_issues.clone();
                        app.current_mut().push_undo("맞춤법 일괄 교정");
                        for iss in &list {
                            apply_proofreading_fix(&mut app.current_mut().doc, iss);
                        }
                        app.proof_issues = hwpx_core::check_proofreading(&app.current().doc);
                        app.status_message = "맞춤법/띄어쓰기 일괄 교정을 완료했습니다.".to_string();
                    }
                });
                let mut jump: Option<usize> = None;
                let mut fix_one: Option<hwpx_core::ProofIssue> = None;
                egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                    for issue in &app.proof_issues {
                        ui.horizontal(|ui| {
                            if ui.selectable_label(false, format!("[블록 {}] {} ({})", issue.block_index + 1, issue.message, issue.suggestion)).clicked() {
                                jump = Some(issue.block_index);
                            }
                            if issue.fix_find.is_some() && ui.add_enabled(!ro, egui::Button::new("고치기").small()).clicked() {
                                fix_one = Some(issue.clone());
                            }
                        });
                    }
                });
                if let Some(iss) = fix_one {
                    app.current_mut().push_undo("맞춤법 교정");
                    if apply_proofreading_fix(&mut app.current_mut().doc, &iss) {
                        app.proof_issues = hwpx_core::check_proofreading(&app.current().doc);
                    }
                }
                if let Some(i) = jump {
                    app.current_mut().selected_block = i;
                }
            }
        });
    app.show_proof_dialog = open;
}

pub(super) fn draw_compare_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_compare_dialog {
        return;
    }
    let mut open = app.show_compare_dialog;
    egui::Window::new(format!("문서 비교 — {}", app.compare_title))
        .open(&mut open)
        .collapsible(false)
        .default_size(egui::vec2(560.0, 380.0))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for line in &app.compare_diff {
                    match line {
                        DiffLine::Same(s) => {
                            ui.label(egui::RichText::new(format!("  {s}")).color(egui::Color32::GRAY));
                        }
                        DiffLine::Removed(s) => {
                            ui.label(
                                egui::RichText::new(format!("- {s}"))
                                    .color(egui::Color32::from_rgb(185, 28, 28))
                                    .background_color(egui::Color32::from_rgb(254, 226, 226)),
                            );
                        }
                        DiffLine::Added(s) => {
                            ui.label(
                                egui::RichText::new(format!("+ {s}"))
                                    .color(egui::Color32::from_rgb(21, 128, 61))
                                    .background_color(egui::Color32::from_rgb(220, 252, 231)),
                            );
                        }
                    }
                }
            });
        });
    app.show_compare_dialog = open;
}

