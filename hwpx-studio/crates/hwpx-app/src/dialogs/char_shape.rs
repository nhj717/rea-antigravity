use eframe::egui;
use hwpx_core::ScriptScope;

use crate::config::presets::{DIALOG_TEXT_COLORS, FONT_FAMILIES};
use crate::fonts::{make_text_format, parse_hex_color, HANCOM_BLUE};
use crate::state::YachaeApp;


pub(super) fn draw_char_shape_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_char_dialog {
        app.char_draft = None;
        return;
    }
    if app.char_draft.is_none() {
        app.char_draft = app.active_para_style();
    }
    let mut open = app.show_char_dialog;
    let ro = app.is_read_only();
    let loaded = app.loaded_fonts.clone();
    let sel_char_len = app.active_char_selection().map(|(a, z)| z - a);
    let mut commit_st: Option<hwpx_core::CharStyle> = None;
    let mut cancel_now = false;

    egui::Window::new("글자 모양 (Alt+L)")
        .open(&mut open)
        .collapsible(false)
        .default_width(470.0)
        .show(ctx, |ui| {
            let Some(ref mut st) = app.char_draft else {
                ui.label("문단을 선택한 뒤 글자 모양을 설정하세요.");
                return;
            };
            if let Some(len) = sel_char_len {
                ui.label(egui::RichText::new(format!("선택 구간({len}자)에만 적용됩니다.")).size(11.5).color(HANCOM_BLUE));
            }
            ui.horizontal(|ui| {
                ui.selectable_value(&mut app.char_dlg_tab, 0, "기본");
                ui.selectable_value(&mut app.char_dlg_tab, 1, "확장");
                ui.selectable_value(&mut app.char_dlg_tab, 2, "테두리/배경");
            });
            ui.separator();

            if app.char_dlg_tab == 1 {
                ui.label(egui::RichText::new("확장 글자 속성 (OWPML 1.4)").strong().color(HANCOM_BLUE));
                egui::Grid::new("char_ext_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.label("장평 (50%~200%):");
                    ui.add_enabled(!ro, egui::Slider::new(&mut st.char_ratio, 50..=200).suffix("%"));
                    ui.end_row();
                    ui.label("자간 (-50%~50%):");
                    ui.add_enabled(!ro, egui::Slider::new(&mut st.char_spacing, -50..=50).suffix("%"));
                    ui.end_row();
                    ui.label("상대 크기 (10%~200%):");
                    ui.add_enabled(!ro, egui::Slider::new(&mut st.rel_size_pct, 10..=200).suffix("%"));
                    ui.end_row();
                    ui.label("글자 위치 (-100%~100%):");
                    ui.add_enabled(!ro, egui::Slider::new(&mut st.offset_pct, -100..=100).suffix("%"));
                    ui.end_row();
                });
            } else if app.char_dlg_tab == 2 {
                ui.label(egui::RichText::new("글자 배경 / 형광펜").strong().color(HANCOM_BLUE));
                ui.horizontal(|ui| {
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(st.highlight_color.is_none(), "없음")).clicked() {
                        st.highlight_color = None;
                    }
                    for (hex, name) in [("#FEF08A", "노랑"), ("#DCFCE7", "연두"), ("#DBEAFE", "하늘"), ("#FCE7F3", "분홍")] {
                        let on = st.highlight_color.as_deref().map(|h| h.eq_ignore_ascii_case(hex)).unwrap_or(false);
                        if ui.add_enabled(!ro, egui::SelectableLabel::new(on, egui::RichText::new(name).color(egui::Color32::BLACK).background_color(parse_hex_color(hex)))).clicked() {
                            st.highlight_color = Some(hex.to_string());
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(egui::RichText::new("글자 테두리 색").strong().color(HANCOM_BLUE));
                ui.horizontal(|ui| {
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(st.border_color.is_none(), "테두리 없음")).clicked() {
                        st.border_color = None;
                    }
                    for (hex, name) in [("#2B7CD3", "파랑"), ("#DC2626", "빨강"), ("#15803D", "초록"), ("#475569", "회색")] {
                        let on = st.border_color.as_deref().map(|h| h.eq_ignore_ascii_case(hex)).unwrap_or(false);
                        if ui.add_enabled(!ro, egui::SelectableLabel::new(on, name)).clicked() {
                            st.border_color = Some(hex.to_string());
                        }
                    }
                });
            } else {
                egui::Grid::new("char_shape_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.label("기준 크기 (pt):");
                    ui.add_enabled(!ro, egui::DragValue::new(&mut st.font_size_pt).range(6.0..=72.0).speed(0.5).suffix(" pt"));
                    ui.end_row();
                    ui.label("언어:");
                    egui::ComboBox::from_id_salt("alt_l_lang")
                        .selected_text(app.active_script_scope.label())
                        .show_ui(ui, |ui| {
                            for sc in [ScriptScope::All, ScriptScope::Hangul, ScriptScope::Latin, ScriptScope::Hanja, ScriptScope::Symbol] {
                                ui.selectable_value(&mut app.active_script_scope, sc, sc.label());
                            }
                        });
                    ui.end_row();
                    ui.label("글꼴:");
                    let cur_f = st.font_for_script(app.active_script_scope).to_string();
                    egui::ComboBox::from_id_salt("alt_l_font")
                        .selected_text(&cur_f)
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            for &fname in FONT_FAMILIES {
                                if ui.selectable_label(cur_f == fname, fname).clicked() {
                                    st.set_font_for_script(app.active_script_scope, fname);
                                }
                            }
                        });
                    ui.end_row();
                    ui.label("장평 / 자간:");
                    ui.horizontal(|ui| {
                        ui.add_enabled(!ro, egui::DragValue::new(&mut st.char_ratio).range(50..=200).suffix("%"));
                        ui.add_enabled(!ro, egui::DragValue::new(&mut st.char_spacing).range(-50..=50).suffix("%"));
                    });
                    ui.end_row();
                    ui.label("상대 크기 / 위치:");
                    ui.horizontal(|ui| {
                        ui.add_enabled(!ro, egui::DragValue::new(&mut st.rel_size_pct).range(10..=200).suffix("%"));
                        ui.add_enabled(!ro, egui::DragValue::new(&mut st.offset_pct).range(-100..=100).suffix("%"));
                    });
                    ui.end_row();
                    ui.label("글자 색 (RGB):");
                    ui.horizontal(|ui| {
                        for &(hex, [r, g, b]) in DIALOG_TEXT_COLORS {
                            let col = egui::Color32::from_rgb(r, g, b);
                            let sel_c = st.text_color.eq_ignore_ascii_case(hex);
                            if ui.add_enabled(!ro, egui::Button::new(egui::RichText::new("■").color(col)).selected(sel_c)).clicked() {
                                st.text_color = hex.to_string();
                            }
                        }
                        let mut c32 = parse_hex_color(&st.text_color);
                        if !ro && egui::color_picker::color_edit_button_srgba(ui, &mut c32, egui::color_picker::Alpha::Opaque).changed() {
                            st.text_color = format!("#{:02X}{:02X}{:02X}", c32.r(), c32.g(), c32.b());
                        }
                    });
                    ui.end_row();
                });
                ui.add_space(4.0);
                ui.label("속성 (10종):");
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.bold, "진하게"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.italic, "기울임"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.underline, "밑줄"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.outline, "외곽선"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.shadow, "그림자"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.emboss, "양각"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.engrave, "음각"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.superscript, "위 첨자"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.subscript, "아래 첨자"));
                    ui.add_enabled(!ro, egui::Checkbox::new(&mut st.strikethrough, "취소선"));
                });
            }

            ui.separator();
            ui.label(egui::RichText::new("미리 보기").size(11.0).color(egui::Color32::GRAY));
            egui::Frame::new()
                .fill(egui::Color32::WHITE)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(203, 213, 225)))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let color = parse_hex_color(&st.text_color);
                    let mut job = egui::text::LayoutJob::default();
                    job.halign = egui::Align::Center;
                    job.append("야채한글 2018 — 가나다라 ABC 123", 0.0, make_text_format(st, (st.font_size_pt * 1.35).clamp(11.0, 32.0), &loaded, color));
                    ui.label(job);
                });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro, egui::Button::new("설정(D)").min_size(egui::vec2(72.0, 24.0))).clicked() {
                    commit_st = Some(st.clone());
                }
                if ui.button("취소").clicked() {
                    cancel_now = true;
                }
            });
        });

    if let Some(new_st) = commit_st {
        app.apply_char_format("글자 모양 변경", move |s| *s = new_st.clone());
        app.show_char_dialog = false;
        app.char_draft = None;
    } else if cancel_now || !open {
        app.show_char_dialog = false;
        app.char_draft = None;
    }
}
