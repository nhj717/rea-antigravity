use eframe::egui;
use hwpx_core::Document;

use crate::config::metrics::MENU_ROW_BACKSTAGE_PAD_X;
use crate::fonts::{HANCOM_BLUE, YACHAE_GREEN};
use crate::state::YachaeApp;
use crate::ui_helpers::menu_row;

fn file_menu_row(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    menu_row(ui, label, shortcut, true, MENU_ROW_BACKSTAGE_PAD_X)
}

/// Authentic Hangul 2018 Classic `[파일]` Cascading Menu anchored directly below `[파일]`.
pub(super) fn draw_file_backstage(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_file_backstage {
        return;
    }
    let pal = app.skin.palette();
    let area_resp = egui::Area::new(egui::Id::new("hangul_classic_file_menu"))
        .fixed_pos(egui::pos2(2.0, 29.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(if pal.is_dark { egui::Color32::from_rgb(38, 42, 50) } else { egui::Color32::WHITE })
                .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                .shadow(egui::epaint::Shadow {
                    offset: [2, 4],
                    blur: 10,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(45),
                })
                .inner_margin(egui::Margin::symmetric(4, 6))
                .show(ui, |ui| {
                    ui.set_width(288.0);
                    if file_menu_row(ui, "새 문서(N)", "Alt+N") {
                        let empty = app.new_default_document();
                        app.open_new_tab(empty, "새 빈 문서를 열었습니다.");
                        app.show_file_backstage = false;
                    }
                    let tmpl_mb = ui
                        .with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                            ui.menu_button("  문서마당(T)...", |ui| {
                                if ui.button("야채한글 소개 예제").clicked() {
                                    app.open_new_tab(Document::new_sample(), "소개 예제를 열었습니다.");
                                    app.show_file_backstage = false;
                                    ui.close_menu();
                                }
                                if ui.button("업무 보고서 서식").clicked() {
                                    app.open_new_tab(Document::template_report(), "업무 보고서 서식을 열었습니다.");
                                    app.show_file_backstage = false;
                                    ui.close_menu();
                                }
                                if ui.button("공문서 기안 서식").clicked() {
                                    app.open_new_tab(Document::template_official(), "공문서 서식을 열었습니다.");
                                    app.show_file_backstage = false;
                                    ui.close_menu();
                                }
                                if ui.button("회의록 서식").clicked() {
                                    app.open_new_tab(Document::template_minutes(), "회의록 서식을 열었습니다.");
                                    app.show_file_backstage = false;
                                    ui.close_menu();
                                }
                            })
                        })
                        .inner;
                    ui.painter().text(
                        egui::pos2(tmpl_mb.response.rect.max.x - MENU_ROW_BACKSTAGE_PAD_X, tmpl_mb.response.rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        "Ctrl+Alt+N",
                        egui::FontId::proportional(11.0),
                        egui::Color32::from_rgb(110, 120, 136),
                    );
                    if file_menu_row(ui, "불러오기(O)...", "Alt+O") {
                        app.action_open();
                        app.show_file_backstage = false;
                    }
                    ui.separator();
                    if file_menu_row(ui, "저장하기(S)", "Alt+S") {
                        app.action_save();
                        app.show_file_backstage = false;
                    }
                    if file_menu_row(ui, "다른 이름으로 저장하기(A)...", "Alt+V") {
                        app.action_save_as();
                        app.show_file_backstage = false;
                    }
                    if file_menu_row(ui, "PDF로 저장하기(F)...", "") {
                        app.action_export_pdf();
                        app.show_file_backstage = false;
                    }
                    ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                        ui.menu_button("  보내기(E)...", |ui| {
                            if ui.button("HTML로 저장하기(H)...").clicked() {
                                app.action_export_html();
                                app.show_file_backstage = false;
                                ui.close_menu();
                            }
                            if ui.button("Markdown 내보내기 (.md)").clicked() {
                                app.action_export_markdown();
                                app.show_file_backstage = false;
                                ui.close_menu();
                            }
                            if ui.button("Markdown 가져오기 (.md)").clicked() {
                                app.action_import_markdown();
                                app.show_file_backstage = false;
                                ui.close_menu();
                            }
                        });
                    });
                    ui.separator();
                    if file_menu_row(ui, "문서 정보(I)...", "Ctrl+Q,I") {
                        app.show_doc_info = true;
                        app.show_file_backstage = false;
                    }
                    ui.separator();
                    if file_menu_row(ui, "편집 용지(J)...", "F7") {
                        app.show_page_setup_dialog = true;
                        app.show_file_backstage = false;
                    }
                    if file_menu_row(ui, "미리 보기(V)", "") {
                        app.action_print_preview();
                        app.show_file_backstage = false;
                    }
                    if file_menu_row(ui, "인쇄(P)...", "Alt+P") {
                        app.action_print_preview();
                        app.show_file_backstage = false;
                    }
                    if !app.recent_files.is_empty() {
                        ui.separator();
                        ui.label(egui::RichText::new("  최근 작업 문서").size(10.5).strong().color(HANCOM_BLUE));
                        let recents: Vec<String> = app.recent_files.iter().take(9).cloned().collect();
                        for (ri, rpath) in recents.into_iter().enumerate() {
                            let short = std::path::Path::new(&rpath)
                                .file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or(&rpath)
                                .to_string();
                            let cc: Vec<char> = short.chars().collect();
                            let truncated = if cc.len() > 24 {
                                let head: String = cc[..14].iter().collect();
                                let tail: String = cc[cc.len() - 8..].iter().collect();
                                format!("{head}...{tail}")
                            } else {
                                short.clone()
                            };
                            let lbl = format!("{}  {truncated}", ri + 1);
                            if file_menu_row(ui, &lbl, "") {
                                let pb = std::path::PathBuf::from(&rpath);
                                if let Ok(doc) = hwpx_core::read_document_file(&pb) {
                                    let is_hwp = pb.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("hwp")).unwrap_or(false);
                                    app.open_new_tab(doc, &format!("열림: {short}"));
                                    let tab = app.current_mut();
                                    tab.source_path = Some(pb.clone());
                                    if !is_hwp { tab.file_path = Some(pb); }
                                }
                                app.show_file_backstage = false;
                            }
                        }
                    }
                    ui.separator();
                    if file_menu_row(ui, "문서 닫기(C)", "Ctrl+F4") {
                        let idx = app.active_tab;
                        app.close_tab(idx);
                        app.show_file_backstage = false;
                    }
                    if file_menu_row(ui, "끝(X)", "Alt+X") {
                        app.show_file_backstage = false;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    let _ = YACHAE_GREEN;
                });
        });

    if app.show_file_backstage
        && ctx.input(|i| i.pointer.any_pressed())
        && ctx
            .input(|i| i.pointer.interact_pos())
            .map(|p| !area_resp.response.rect.contains(p) && p.y > 30.0)
            .unwrap_or(false)
    {
        app.show_file_backstage = false;
    }
}


