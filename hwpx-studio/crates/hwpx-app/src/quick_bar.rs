use eframe::egui;
use hwpx_core::{Alignment, Block, HeadingLevel, ListKind, ScriptScope, VertAlign};

use crate::config::presets::{FONT_FAMILIES, QUICK_TEXT_COLORS};
use crate::fonts::parse_hex_color;
use crate::icons::IconKind;
use crate::state::YachaeApp;
use crate::ui_helpers::{styled_icon_btn, QUICK_BAR_BTN};

pub fn quick_icon_btn(
    ui: &mut egui::Ui,
    icon: IconKind,
    tooltip: &str,
    active: bool,
    dark: bool,
) -> egui::Response {
    styled_icon_btn(ui, icon, tooltip, active, dark, QUICK_BAR_BTN)
}

fn paint_char_color_btn(ui: &mut egui::Ui, hex: &str, enabled: bool, dark: bool) -> egui::Response {
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), sense);
    if enabled && resp.hovered() {
        let bg = if dark { egui::Color32::from_rgb(56, 63, 76) } else { egui::Color32::from_rgb(228, 238, 251) };
        ui.painter().rect_filled(rect, 2.0, bg);
    }
    let fg = if dark { egui::Color32::from_rgb(226, 232, 240) } else { egui::Color32::from_rgb(34, 38, 46) };
    ui.painter().text(
        egui::pos2(rect.center().x, rect.center().y - 2.0),
        egui::Align2::CENTER_CENTER,
        "가",
        egui::FontId::proportional(12.5),
        fg,
    );
    let bar = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + 4.0, rect.max.y - 4.0),
        egui::pos2(rect.max.x - 4.0, rect.max.y - 1.5),
    );
    ui.painter().rect_filled(bar, 0.5, parse_hex_color(hex));
    resp.on_hover_text("글자 색")
}

/// Complete Hangul 2018 서식 도구 상자 matching HWP 2018 layout:
/// 새문서/열기/저장/인쇄/미리보기 | 되돌리기/다시실행 | 스타일/대표/글꼴/크기 | B/I/U/S/형광/글자색 | 6종 정렬 | 줄간격% | 목록/들여쓰기
pub fn draw_quick_format_bar(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();
    let sel = app.current().selected_block;

    let sel_range = app.active_char_selection();
    let active_style = app.active_para_style();

    egui::ScrollArea::horizontal()
        .id_salt("quick_fmt_hscroll")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if quick_icon_btn(ui, IconKind::NewDoc, "새 문서 (Alt+N)", false, pal.is_dark).clicked() {
                    let doc = app.new_default_document();
                    app.open_new_tab(doc, "새 문서 탭 열림");
                }
                if quick_icon_btn(ui, IconKind::Open, "불러오기 (Alt+O)", false, pal.is_dark).clicked() {
                    app.action_open();
                }
                if quick_icon_btn(ui, IconKind::Save, "저장하기 (Alt+S)", false, pal.is_dark).clicked() {
                    app.action_save();
                }
                ui.separator();
                if quick_icon_btn(ui, IconKind::Print, "인쇄 (Alt+P)", false, pal.is_dark).clicked() {
                    app.action_print_preview();
                }
                if quick_icon_btn(ui, IconKind::Preview, "미리 보기", false, pal.is_dark).clicked() {
                    app.action_print_preview();
                }
                ui.separator();
                if quick_icon_btn(ui, IconKind::Undo, "되돌리기 (Ctrl+Z)", false, pal.is_dark).clicked() {
                    if app.current_mut().undo() {
                        app.status_message = "되돌림".to_string();
                    }
                }
                if quick_icon_btn(ui, IconKind::Redo, "다시 실행 (Ctrl+Y)", false, pal.is_dark).clicked() {
                    if app.current_mut().redo() {
                        app.status_message = "다시 실행됨".to_string();
                    }
                }
                ui.separator();

                let cur_block_info = app.current().doc.blocks.get(sel).map(|b| match b {
                    Block::Paragraph(p) => (true, false, false, p.heading, p.line_spacing_pct, p.list_kind, p.indent_level),
                    Block::Table(_) => (false, true, false, HeadingLevel::Body, 160, ListKind::None, 0),
                    Block::TextBox(_) | Block::Shape(_) => (false, false, true, HeadingLevel::Body, 160, ListKind::None, 0),
                    _ => (false, false, false, HeadingLevel::Body, 160, ListKind::None, 0),
                });
                let (is_para, is_table, is_box, mut heading, mut line_spacing, mut list_kind, mut indent) =
                    cur_block_info.unwrap_or((false, false, false, HeadingLevel::Body, 160, ListKind::None, 0));
                let can_char = is_para || is_table || is_box;
                let orig_style = active_style.unwrap_or_default();
                let mut style = orig_style.clone();
                let cur_align = app.active_alignment();
                let cur_vert = app.active_cell_vert_align();
                let mut pick_align: Option<Alignment> = None;
                let mut pick_vert: Option<VertAlign> = None;
                let mut para_changed = false;
                let mut char_changed = false;

                if let Some((a, z)) = sel_range {
                    ui.label(egui::RichText::new(format!("[선택 {}자]", z - a)).size(10.5).strong().color(pal.accent));
                }

                ui.add_enabled_ui(!ro && is_para, |ui| {
                    egui::ComboBox::from_id_salt("quick_style_combo")
                        .selected_text(heading.label())
                        .width(82.0)
                        .show_ui(ui, |ui| {
                            for lvl in [HeadingLevel::Body, HeadingLevel::H1, HeadingLevel::H2, HeadingLevel::H3, HeadingLevel::Quote] {
                                if ui.selectable_label(heading == lvl, lvl.label()).clicked() {
                                    heading = lvl;
                                    style.font_size_pt = lvl.default_size_pt();
                                    style.bold = matches!(lvl, HeadingLevel::H1 | HeadingLevel::H2 | HeadingLevel::H3);
                                    style.italic = lvl == HeadingLevel::Quote;
                                    para_changed = true;
                                    char_changed = true;
                                }
                            }
                        });
                });

                ui.add_enabled_ui(!ro && can_char, |ui| {
                    egui::ComboBox::from_id_salt("quick_script_combo")
                        .selected_text(app.active_script_scope.label())
                        .width(50.0)
                        .show_ui(ui, |ui| {
                            for sc in [ScriptScope::All, ScriptScope::Hangul, ScriptScope::Latin, ScriptScope::Hanja, ScriptScope::Symbol] {
                                if ui.selectable_label(app.active_script_scope == sc, sc.label()).clicked() {
                                    app.active_script_scope = sc;
                                }
                            }
                        });

                    let cur_font = style.font_for_script(app.active_script_scope).to_string();
                    egui::ComboBox::from_id_salt("quick_font_combo")
                        .selected_text(format!("T {cur_font}"))
                        .width(102.0)
                        .show_ui(ui, |ui| {
                            for fname in FONT_FAMILIES {
                                if ui.selectable_label(cur_font == *fname, *fname).clicked() {
                                    style.set_font_for_script(app.active_script_scope, fname);
                                    char_changed = true;
                                }
                            }
                        });

                    if ui.add(egui::DragValue::new(&mut style.font_size_pt).range(8.0..=48.0).speed(0.5).suffix(" pt")).on_hover_text("글자 크기").changed() {
                        char_changed = true;
                    }
                });

                ui.separator();
                if ui.add_enabled(!ro && can_char, egui::SelectableLabel::new(style.bold, egui::RichText::new("가").strong())).on_hover_text("진하게 (Ctrl+B)").clicked() {
                    style.bold = !style.bold;
                    char_changed = true;
                }
                if ui.add_enabled(!ro && can_char, egui::SelectableLabel::new(style.italic, egui::RichText::new("가").italics())).on_hover_text("기울임 (Ctrl+I)").clicked() {
                    style.italic = !style.italic;
                    char_changed = true;
                }
                if ui.add_enabled(!ro && can_char, egui::SelectableLabel::new(style.underline, egui::RichText::new("가").underline())).on_hover_text("밑줄 (Ctrl+U)").clicked() {
                    style.underline = !style.underline;
                    char_changed = true;
                }
                if ui.add_enabled(!ro && can_char, egui::SelectableLabel::new(style.strikethrough, egui::RichText::new("가").strikethrough())).on_hover_text("취소선").clicked() {
                    style.strikethrough = !style.strikethrough;
                    char_changed = true;
                }

                let hl_on = can_char && style.highlight_color.is_some();
                if ui
                    .add_enabled(
                        !ro && can_char,
                        egui::SelectableLabel::new(
                            hl_on,
                            egui::RichText::new("가")
                                .color(egui::Color32::from_rgb(30, 41, 59))
                                .background_color(if hl_on {
                                    egui::Color32::from_rgb(254, 240, 138)
                                } else {
                                    egui::Color32::from_rgb(220, 232, 248)
                                }),
                        ),
                    )
                    .on_hover_text("형광펜 / 글자 음영 전환")
                    .clicked()
                {
                    style.highlight_color = if hl_on { None } else { Some("#FEF08A".to_string()) };
                    char_changed = true;
                }

                let color_resp = paint_char_color_btn(ui, &style.text_color, !ro && can_char, pal.is_dark);
                let popup_id = ui.make_persistent_id("quick_text_color_popup");
                if color_resp.clicked() && !ro && can_char {
                    ui.memory_mut(|m| m.toggle_popup(popup_id));
                }
                egui::popup_below_widget(ui, popup_id, &color_resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                    ui.set_min_width(126.0);
                    ui.horizontal(|ui| {
                        for &(hex, [r, g, b], tip) in QUICK_TEXT_COLORS {
                            let col = egui::Color32::from_rgb(r, g, b);
                            let (rect, btn) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                            ui.painter().rect(rect, 2.0, col, egui::Stroke::new(1.0_f32, pal.hairline), egui::StrokeKind::Inside);
                            if btn.on_hover_text(tip).clicked() {
                                style.text_color = hex.to_string();
                                char_changed = true;
                            }
                        }
                    });
                });

                ui.separator();
                for (a, icon, tip) in [
                    (Alignment::Justify, IconKind::AlignJustify, "양쪽 정렬 (Ctrl+Shift+M)"),
                    (Alignment::Left, IconKind::AlignLeft, "왼쪽 정렬 (Ctrl+Shift+L)"),
                    (Alignment::Center, IconKind::AlignCenter, "가운데 정렬 (Ctrl+Shift+C)"),
                    (Alignment::Right, IconKind::AlignRight, "오른쪽 정렬 (Ctrl+Shift+R)"),
                    (Alignment::Distribute, IconKind::AlignDistribute, "배분 정렬 (Ctrl+Shift+T)"),
                    (Alignment::Divide, IconKind::AlignDivide, "나눔 정렬 (Ctrl+Shift+I)"),
                ] {
                    if quick_icon_btn(ui, icon, tip, cur_align == a, pal.is_dark).clicked() && !ro {
                        pick_align = Some(a);
                    }
                }

                if let Some(va_now) = cur_vert {
                    ui.separator();
                    for (va, ic, tip) in [
                        (VertAlign::Top, IconKind::VertTop, "셀 세로 정렬: 위"),
                        (VertAlign::Middle, IconKind::VertMiddle, "셀 세로 정렬: 가운데"),
                        (VertAlign::Bottom, IconKind::VertBottom, "셀 세로 정렬: 아래"),
                    ] {
                        if quick_icon_btn(ui, ic, tip, va_now == va, pal.is_dark).clicked() && !ro {
                            pick_vert = Some(va);
                        }
                    }
                }

                ui.separator();
                if ui.add_enabled(!ro && is_para, egui::DragValue::new(&mut line_spacing).range(100..=300).speed(5).suffix(" %")).on_hover_text("줄 간격").changed() {
                    para_changed = true;
                }
                ui.separator();
                if quick_icon_btn(ui, IconKind::BulletList, "글머리표 (•)", is_para && list_kind == ListKind::Bullet, pal.is_dark).clicked() && !ro && is_para {
                    list_kind = if list_kind == ListKind::Bullet { ListKind::None } else { ListKind::Bullet };
                    para_changed = true;
                }
                if quick_icon_btn(ui, IconKind::NumberList, "문단 번호 (1.)", is_para && list_kind == ListKind::Numbered, pal.is_dark).clicked() && !ro && is_para {
                    list_kind = if list_kind == ListKind::Numbered { ListKind::None } else { ListKind::Numbered };
                    para_changed = true;
                }
                if quick_icon_btn(ui, IconKind::Outdent, "내어쓰기", false, pal.is_dark).clicked() && !ro && is_para && indent > 0 {
                    indent -= 1;
                    para_changed = true;
                }
                if quick_icon_btn(ui, IconKind::Indent, "들여쓰기", false, pal.is_dark).clicked() && !ro && is_para && indent < 5 {
                    indent += 1;
                    para_changed = true;
                }

                if let Some(a) = pick_align {
                    app.set_selected_alignment(a);
                }
                if let Some(va) = pick_vert {
                    app.set_selected_cell_vert_align(va);
                }
                if para_changed && !ro && is_para {
                    let range = app.current().selected_block_range();
                    let tab = app.current_mut();
                    tab.push_undo("문단 서식 변경");
                    for b in &mut tab.doc.blocks[range] {
                        if let Block::Paragraph(p) = b {
                            p.heading = heading;
                            p.line_spacing_pct = line_spacing;
                            p.list_kind = list_kind;
                            p.indent_level = indent;
                        }
                    }
                }
                if char_changed && !ro {
                    app.apply_char_format("글자 서식 변경", |s| {
                        if style.font_name != orig_style.font_name { s.font_name = style.font_name.clone(); }
                        if style.latin_font_name != orig_style.latin_font_name { s.latin_font_name = style.latin_font_name.clone(); }
                        if (style.font_size_pt - orig_style.font_size_pt).abs() > 0.01 { s.font_size_pt = style.font_size_pt; }
                        if style.bold != orig_style.bold { s.bold = style.bold; }
                        if style.italic != orig_style.italic { s.italic = style.italic; }
                        if style.underline != orig_style.underline { s.underline = style.underline; }
                        if style.strikethrough != orig_style.strikethrough { s.strikethrough = style.strikethrough; }
                        if style.text_color != orig_style.text_color { s.text_color = style.text_color.clone(); }
                        if style.highlight_color != orig_style.highlight_color { s.highlight_color = style.highlight_color.clone(); }
                    });
                }
            });
        });
}
