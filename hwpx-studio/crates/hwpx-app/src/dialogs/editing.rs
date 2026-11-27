use eframe::egui;
use hwpx_core::{
    find_next_hit, replace_in_document, replace_in_document_with_options, replace_single_hit,
    SearchDirection,
};

use crate::config::presets::{CHAR_MAP_CATEGORIES, HANJA_DICTIONARY, SNIPPET_PRESETS};
use crate::fonts::HANCOM_BLUE;
use crate::state::YachaeApp;


pub(super) fn draw_find_replace_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_find_replace {
        return;
    }
    let mut open = app.show_find_replace;
    egui::Window::new("찾기 및 찾아 바꾸기 (Ctrl+F / Ctrl+H)")
        .open(&mut open)
        .collapsible(false)
        .default_width(410.0)
        .show(ctx, |ui| {
            egui::Grid::new("find_grid").num_columns(2).show(ui, |ui| {
                ui.label("찾을 내용:");
                ui.text_edit_singleline(&mut app.find_query);
                ui.end_row();
                ui.label("바꿀 내용:");
                ui.text_edit_singleline(&mut app.replace_query);
                ui.end_row();
            });
            ui.horizontal_wrapped(|ui| {
                if ui.checkbox(&mut app.find_opts.case_sensitive, "대소문자 구분").changed() {
                    app.find_case_sensitive = app.find_opts.case_sensitive;
                }
                ui.checkbox(&mut app.find_opts.whole_word, "온전한 낱말");
                ui.checkbox(&mut app.find_opts.ignore_spaces, "띄어쓰기 무시");
                ui.checkbox(&mut app.find_opts.use_regex, "정규 표현식");
            });
            ui.horizontal(|ui| {
                ui.label("방향:");
                ui.radio_value(&mut app.find_opts.direction, SearchDirection::Down, "아래로");
                ui.radio_value(&mut app.find_opts.direction, SearchDirection::Up, "위로");
                ui.radio_value(&mut app.find_opts.direction, SearchDirection::All, "문서 전체");
            });
            ui.horizontal(|ui| {
                if ui.button("다음 찾기").clicked() {
                    app.run_search_with_options();
                    let cur_b = app.current().selected_block;
                    let cur_c = app.current().text_selection.map(|(_, _, z)| z).unwrap_or(0);
                    let forward = app.find_opts.direction != SearchDirection::Up;
                    if let Some((idx, hit)) = find_next_hit(&app.search_hits, cur_b, cur_c, forward) {
                        let h = hit.clone();
                        app.cur_search_hit = Some(idx);
                        let tab = app.current_mut();
                        tab.selected_block = h.block_index;
                        tab.text_selection = Some((h.block_index, h.char_start, h.char_end));
                    }
                }
                if ui.button("모두 찾기").clicked() {
                    app.run_search_with_options();
                }
                if ui.add_enabled(!app.is_read_only(), egui::Button::new("바꾸기")).clicked() {
                    if app.search_hits.is_empty() {
                        app.run_search_with_options();
                    }
                    if let Some(hi) = app.cur_search_hit.filter(|&i| i < app.search_hits.len()).or_else(|| (!app.search_hits.is_empty()).then_some(0)) {
                        let hit = app.search_hits[hi].clone();
                        let repl = app.replace_query.clone();
                        app.current_mut().push_undo("선택 항목 바꾸기");
                        if replace_single_hit(&mut app.current_mut().doc, &hit, &repl) {
                            app.status_message = format!("1건을 '{repl}'(으)로 바꾸었습니다.");
                            app.run_search_with_options();
                        }
                    }
                }
                if ui.add_enabled(!app.is_read_only(), egui::Button::new("모두 바꾸기")).clicked() {
                    let find = app.find_query.clone();
                    let repl = app.replace_query.clone();
                    let opts = app.find_opts;
                    app.current_mut().push_undo("모두 바꾸기");
                    let n = replace_in_document_with_options(&mut app.current_mut().doc, &find, &repl, opts);
                    app.status_message = format!("'{find}' {n}건을 '{repl}'(으)로 바꾸었습니다.");
                    app.run_search_with_options();
                }
            });
            ui.separator();
            ui.label(format!("검색 결과: {}건", app.search_hits.len()));
            egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                let mut jump: Option<(usize, usize)> = None;
                for (hi, hit) in app.search_hits.iter().enumerate() {
                    let active = app.cur_search_hit == Some(hi);
                    if ui.selectable_label(active, format!("[블록 {}] {}", hit.block_index + 1, hit.snippet)).clicked() {
                        jump = Some((hi, hit.block_index));
                    }
                }
                if let Some((hi, bi)) = jump {
                    app.cur_search_hit = Some(hi);
                    app.current_mut().selected_block = bi;
                }
            });
        });
    app.show_find_replace = open;
}

pub(super) fn draw_char_map_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_char_map {
        return;
    }
    let categories = CHAR_MAP_CATEGORIES;

    let mut open = app.show_char_map;
    egui::Window::new("문자표 (특수 문자 넣기)")
        .open(&mut open)
        .collapsible(false)
        .default_width(380.0)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (idx, (cat_name, _)) in categories.iter().enumerate() {
                    ui.selectable_value(&mut app.char_map_category, idx, *cat_name);
                }
            });
            ui.separator();
            let symbols = categories[app.char_map_category % categories.len()].1;
            let mut chosen: Option<&str> = None;
            ui.horizontal_wrapped(|ui| {
                for sym in symbols {
                    if ui
                        .add(egui::Button::new(egui::RichText::new(*sym).size(18.0)).min_size(egui::vec2(34.0, 34.0)))
                        .clicked()
                    {
                        chosen = Some(*sym);
                    }
                }
            });
            if let Some(s) = chosen {
                app.append_text_to_selected_para(s);
                app.status_message = format!("문자 '{s}' 삽입됨");
            }
        });
    app.show_char_map = open;
}


pub(super) fn draw_hanja_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_hanja_dialog {
        return;
    }
    const PAIRS: &[(&str, &str)] = HANJA_DICTIONARY;
    let mut open = app.show_hanja_dialog;
    egui::Window::new("한자 변환 (F9)")
        .open(&mut open)
        .collapsible(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("단어 검색:");
                ui.text_edit_singleline(&mut app.hanja_filter);
            });
            ui.label(format!("수식/실무 한자 사전 ({}어) — 클릭 시 '한글(漢字)' 변환/삽입:", PAIRS.len()));
            ui.separator();
            let q = app.hanja_filter.trim();
            let mut chosen: Option<(&str, &str)> = None;
            egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for &(kr, hj) in PAIRS {
                        if !q.is_empty() && !kr.contains(q) && !hj.contains(q) {
                            continue;
                        }
                        if ui.button(format!("{kr}({hj})")).clicked() {
                            chosen = Some((kr, hj));
                        }
                    }
                });
            });
            if let Some((kr, hj)) = chosen {
                let target = format!("{kr}({hj})");
                if !app.is_read_only() {
                    app.current_mut().push_undo("한자 병기 변환");
                    let n = replace_in_document(&mut app.current_mut().doc, kr, &target, true);
                    if n > 0 {
                        app.status_message = format!("'{kr}' {n}건을 '{target}'(으)로 변환했습니다.");
                    } else {
                        app.append_text_to_selected_para(&target);
                        app.status_message = format!("'{target}' 삽입됨");
                    }
                }
            }
        });
    app.show_hanja_dialog = open;
}

pub(super) fn draw_snippet_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_snippet_dialog {
        return;
    }
    let today = chrono::Local::now().format("%Y년 %m월 %d일").to_string();
    let presets = SNIPPET_PRESETS
        .iter()
        .copied()
        .chain(std::iter::once(("오늘 날짜", today.as_str())));
    let mut open = app.show_snippet_dialog;
    egui::Window::new("상용구 (Ctrl+F3)")
        .open(&mut open)
        .collapsible(false)
        .default_width(430.0)
        .show(ctx, |ui| {
            ui.label("클릭하면 현재 문단에 상용구를 즉시 삽입합니다:");
            ui.separator();
            let mut pick: Option<String> = None;
            let mut del_user: Option<usize> = None;
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for (name, text) in presets {
                    if ui.button(format!("[{name}]  {text}")).clicked() {
                        pick = Some(text.to_string());
                    }
                }
                for (idx, (name, text)) in app.user_snippets.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.button(format!("[사용자: {name}]  {text}")).clicked() {
                            pick = Some(text.clone());
                        }
                        if ui.small_button("삭제").clicked() {
                            del_user = Some(idx);
                        }
                    });
                }
            });
            ui.separator();
            ui.label(egui::RichText::new("새 사용자 상용구 등록").strong().color(HANCOM_BLUE));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut app.snippet_key_draft).desired_width(90.0).hint_text("준말/제목"));
                ui.add(egui::TextEdit::singleline(&mut app.snippet_val_draft).desired_width(210.0).hint_text("본문 문구"));
                if ui.button("추가").clicked() && !app.snippet_key_draft.trim().is_empty() && !app.snippet_val_draft.trim().is_empty() {
                    app.user_snippets.push((app.snippet_key_draft.trim().to_string(), app.snippet_val_draft.trim().to_string()));
                    app.snippet_key_draft.clear();
                    app.snippet_val_draft.clear();
                    app.persist_settings();
                }
            });
            if let Some(i) = del_user {
                app.user_snippets.remove(i);
                app.persist_settings();
            }
            if let Some(s) = pick {
                app.append_text_to_selected_para(&s);
                app.status_message = "상용구 삽입됨".to_string();
            }
        });
    app.show_snippet_dialog = open;
}

