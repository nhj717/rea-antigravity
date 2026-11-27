use eframe::egui;
use hwpx_core::{Alignment, Block, CharStyle, HeadingLevel, ListKind};

use crate::config::metrics::MENU_ROW_DROPDOWN_PAD_X;
use crate::state::{RibbonTab, YachaeApp};
use crate::status_bar::ViewMode;
use crate::ui_helpers::menu_row;

use super::default_textbox;
use super::tab_dropdown_extra::draw_dropdown_secondary;

fn dropdown_menu_row(ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    menu_row(ui, label, shortcut, enabled, MENU_ROW_DROPDOWN_PAD_X)
}

fn dropdown_chk(ui: &mut egui::Ui, on: bool, label: &str, sc: &str, enabled: bool) -> bool {
    let txt = if on { format!("✓ {label}") } else { format!("   {label}") };
    dropdown_menu_row(ui, &txt, sc, enabled)
}

pub(super) fn draw_tab_dropdown_menu(app: &mut YachaeApp, ctx: &egui::Context) {
    let Some((tab, anchor_x)) = app.open_tab_dropdown else {
        return;
    };
    let pal = app.skin.palette();
    let ro = app.is_read_only();
    let mut close_menu = false;

    let area_resp = egui::Area::new(egui::Id::new("hangul_tab_dropdown_menu"))
        .fixed_pos(egui::pos2(anchor_x.max(4.0), 29.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(if pal.is_dark { egui::Color32::from_rgb(38, 42, 50) } else { egui::Color32::WHITE })
                .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                .shadow(egui::epaint::Shadow {
                    offset: [2, 3],
                    blur: 8,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(45),
                })
                .inner_margin(egui::Margin::symmetric(4, 5))
                .show(ui, |ui| {
                    ui.set_width(244.0);
                    match tab {
                        RibbonTab::Edit => {
                            if dropdown_menu_row(ui, "되돌리기", "Ctrl+Z", !ro) {
                                app.current_mut().undo();
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "다시 실행", "Ctrl+Y", !ro) {
                                app.current_mut().redo();
                                close_menu = true;
                            }
                            ui.separator();
                            if dropdown_menu_row(ui, "오려두기", "Ctrl+X", !ro) {
                                app.action_cut();
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "복사하기", "Ctrl+C", true) {
                                app.action_copy();
                                close_menu = true;
                            }
                            let can_paste = !ro && (app.rich_clipboard.has_content() || app.clipboard_block.is_some());
                            if dropdown_menu_row(ui, "붙이기", "Ctrl+V", can_paste) {
                                app.action_paste();
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "모양 복사 / 적용...", "Alt+C", true) {
                                app.trigger_format_painter();
                                close_menu = true;
                            }
                            ui.separator();
                            if dropdown_menu_row(ui, "모두 선택", "Ctrl+A", true) {
                                let n = app.current().doc.blocks.len();
                                if n > 0 {
                                    app.current_mut().block_selection = Some((0, n - 1));
                                }
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "찾기 / 찾아 바꾸기...", "Ctrl+F", true) {
                                app.show_find_replace = true;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "가나다순 정렬", "", !ro) {
                                app.sort_selected(true);
                                close_menu = true;
                            }
                            ui.separator();
                            if dropdown_menu_row(ui, "문서 정보...", "Ctrl+Q,I", true) {
                                app.show_doc_info = true;
                                close_menu = true;
                            }
                        }
                        RibbonTab::View => {
                            if dropdown_chk(ui, app.show_crop_marks, "쪽 윤곽 (여백 표시)", "", true) {
                                app.show_crop_marks = !app.show_crop_marks;
                                close_menu = true;
                            }
                            if dropdown_chk(ui, app.show_rulers, "가로 눈금자", "", true) {
                                app.show_rulers = !app.show_rulers;
                                app.persist_settings();
                                close_menu = true;
                            }
                            if dropdown_chk(ui, app.show_vertical_ruler, "세로 눈금자", "", true) {
                                app.show_vertical_ruler = !app.show_vertical_ruler;
                                app.persist_settings();
                                close_menu = true;
                            }
                            if dropdown_chk(ui, app.show_para_marks, "문단 부호", "", true) {
                                app.show_para_marks = !app.show_para_marks;
                                app.persist_settings();
                                close_menu = true;
                            }
                            if dropdown_chk(ui, app.show_format_codes, "조판 부호", "", true) {
                                app.show_format_codes = !app.show_format_codes;
                                close_menu = true;
                            }
                            if dropdown_chk(ui, app.show_grid, "격자 보이기", "", true) {
                                app.show_grid = !app.show_grid;
                                close_menu = true;
                            }
                            ui.separator();
                            if dropdown_chk(ui, app.show_left_panel, "작업 창 (문서 개요)", "", true) {
                                app.show_left_panel = !app.show_left_panel;
                                close_menu = true;
                            }
                            if dropdown_chk(ui, app.show_inspector, "HWPX XML 인스펙터", "", true) {
                                app.show_inspector = !app.show_inspector;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "도구 상자 접기/펴기", "Ctrl+F1", true) {
                                app.ribbon_collapsed = !app.ribbon_collapsed;
                                close_menu = true;
                            }
                            ui.separator();
                            for (lbl, mode) in [("쪽 윤곽 보기", ViewMode::Page), ("웹 모양 보기", ViewMode::Web), ("두 쪽 보기", ViewMode::TwoPage)] {
                                if dropdown_chk(ui, app.view_mode == mode, lbl, "", true) {
                                    app.view_mode = mode;
                                    close_menu = true;
                                }
                            }
                            for (lbl, z) in [("100% 보기", 1.0_f32), ("쪽 맞춤", 0.85), ("폭 맞춤", 1.25)] {
                                if dropdown_menu_row(ui, lbl, "", true) {
                                    app.zoom = z;
                                    close_menu = true;
                                }
                            }
                            if app.tabs.len() > 1 {
                                ui.separator();
                                let mut pick_tab: Option<usize> = None;
                                for ti in 0..app.tabs.len().min(9) {
                                    let tname: String = app.tabs[ti].display_name(ti).chars().take(24).collect();
                                    if dropdown_chk(ui, app.active_tab == ti, &format!("{} {tname}", ti + 1), "", true) {
                                        pick_tab = Some(ti);
                                        close_menu = true;
                                    }
                                }
                                if let Some(ti) = pick_tab { app.active_tab = ti; }
                            }
                        }
                        RibbonTab::Insert => {
                            if dropdown_menu_row(ui, "도형(G)...", "", !ro) {
                                app.show_shape_dialog = true;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "그림(P)...", "", !ro) {
                                app.action_insert_image();
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "표 만들기(T)...", "", !ro) {
                                app.show_table_dialog = true;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "글상자(Q) 넣기", "", !ro) {
                                app.insert_block_after_selected(Block::TextBox(default_textbox("글상자", "내용을 입력하세요.", "#2B7CD3", "#F0F7FF")), "글상자 삽입");
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "수식(S)...", "", !ro) {
                                app.show_equation_dialog = true;
                                close_menu = true;
                            }
                            ui.separator();
                            if dropdown_menu_row(ui, "가로선 (문단 띠)", "", !ro) {
                                app.insert_block_after_selected(Block::HorizontalRule, "가로 구분선 삽입");
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "오늘 날짜 넣기(D)", "", !ro) {
                                let today = chrono::Local::now().format("%Y년 %m월 %d일").to_string();
                                app.append_text_to_selected_para(&today);
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "문자표 (특수문자)...", "Ctrl+F10", !ro) {
                                app.show_char_map = true;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "각주 넣기...", "", !ro) {
                                app.show_footnote_dialog = true;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "메모(U)...", "", !ro) {
                                app.show_memo_dialog = true;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "하이퍼링크(Y)...", "", !ro) {
                                app.show_hyperlink_dialog = true;
                                close_menu = true;
                            }
                            ui.separator();
                            if dropdown_menu_row(ui, "쪽 나누기", "Ctrl+Enter", !ro) {
                                app.insert_block_after_selected(Block::PageBreak, "쪽 나누기 삽입");
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "단 나누기", "Ctrl+Shift+Enter", !ro) {
                                app.insert_block_after_selected(Block::ColumnBreak, "단 나누기 삽입");
                                close_menu = true;
                            }
                        }
                        RibbonTab::Format => {
                            if dropdown_menu_row(ui, "글자 모양(L)...", "Alt+L", true) {
                                app.show_char_dialog = true;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "문단 모양(M)...", "Alt+T", true) {
                                app.show_para_dialog = true;
                                close_menu = true;
                            }
                            ui.separator();
                            let sel = app.current().selected_block;
                            if dropdown_menu_row(ui, "문단 번호 적용/해제", "", !ro) {
                                let t = app.current_mut();
                                t.push_undo("문단 번호 전환");
                                if let Some(Block::Paragraph(p)) = t.doc.blocks.get_mut(sel) {
                                    p.list_kind = if p.list_kind == ListKind::Numbered { ListKind::None } else { ListKind::Numbered };
                                }
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "글머리표 적용/해제", "", !ro) {
                                let t = app.current_mut();
                                t.push_undo("글머리표 전환");
                                if let Some(Block::Paragraph(p)) = t.doc.blocks.get_mut(sel) {
                                    p.list_kind = if p.list_kind == ListKind::Bullet { ListKind::None } else { ListKind::Bullet };
                                }
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "스타일(S)...", "F6", true) {
                                app.show_styles_dialog = true;
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "모양 복사 / 적용...", "Alt+C", true) {
                                app.trigger_format_painter();
                                close_menu = true;
                            }
                            if dropdown_menu_row(ui, "서식 지우기", "", !ro) {
                                let t = app.current_mut();
                                t.push_undo("서식 초기화");
                                if let Some(Block::Paragraph(p)) = t.doc.blocks.get_mut(sel) {
                                    p.heading = HeadingLevel::Body;
                                    p.alignment = Alignment::Justify;
                                    p.list_kind = ListKind::None;
                                    p.set_style_all(CharStyle::default());
                                }
                                close_menu = true;
                            }
                            ui.separator();
                            for (lbl, sc, al) in [
                                ("양쪽 정렬", "Ctrl+Shift+M", Alignment::Justify),
                                ("왼쪽 정렬", "Ctrl+Shift+L", Alignment::Left),
                                ("가운데 정렬", "Ctrl+Shift+C", Alignment::Center),
                                ("오른쪽 정렬", "Ctrl+Shift+R", Alignment::Right),
                                ("배분 정렬", "Ctrl+Shift+T", Alignment::Distribute),
                                ("나눔 정렬", "Ctrl+Shift+I", Alignment::Divide),
                            ] {
                                if dropdown_menu_row(ui, lbl, sc, !ro) {
                                    app.set_selected_alignment(al);
                                    close_menu = true;
                                }
                            }
                        }
                        other => close_menu = draw_dropdown_secondary(app, ui, other, ro),
                    }
                });
        });

    if !close_menu
        && ctx.input(|i| i.pointer.any_pressed())
        && ctx
            .input(|i| i.pointer.interact_pos())
            .map(|p| !area_resp.response.rect.contains(p) && p.y > 30.0)
            .unwrap_or(false)
    {
        close_menu = true;
    }

    if close_menu {
        app.open_tab_dropdown = None;
    }
}


