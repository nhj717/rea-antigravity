use eframe::egui;
use hwpx_core::{Alignment, Block, CharStyle, HeadingLevel, ListKind};

use crate::config::presets::LINE_SPACING_PRESETS_PCT;
use crate::icons::{ribbon_group, ribbon_large_button, ribbon_small_button, IconKind};
use crate::state::YachaeApp;

fn adjust_para_left_indent(app: &mut YachaeApp, delta: f32, note: &str) {
    let range = app.current().selected_block_range();
    let tab = app.current_mut();
    tab.push_undo(note);
    for b in &mut tab.doc.blocks[range] {
        if let Block::Paragraph(p) = b {
            p.left_indent_pt = (p.left_indent_pt + delta).clamp(0.0, 200.0);
        }
    }
}


pub(super) fn draw_tab_format(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();
    let sel = app.current().selected_block;

    // Hangul 2018 Visual Quick Style Gallery on `서식`
    ribbon_group(ui, "스타일 갤러리", &pal, |ui| {
        let cur_heading = match app.current().doc.blocks.get(sel) {
            Some(Block::Paragraph(p)) => Some(p.heading),
            _ => None,
        };
        let mut pick_heading: Option<HeadingLevel> = None;
        egui::Frame::new()
            .fill(if pal.is_dark {
                egui::Color32::from_rgb(38, 43, 52)
            } else {
                egui::Color32::WHITE
            })
            .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
            .corner_radius(egui::CornerRadius::same(2))
            .inner_margin(egui::Margin::symmetric(4, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for (lvl, name, sz, bold) in [
                        (HeadingLevel::Body, "바탕글", 11.5, false),
                        (HeadingLevel::H1, "제목 1", 13.5, true),
                        (HeadingLevel::H2, "제목 2", 12.5, true),
                        (HeadingLevel::H3, "제목 3", 11.5, true),
                        (HeadingLevel::Quote, "인용문", 11.5, false),
                    ] {
                        let active = cur_heading == Some(lvl);
                        let mut rt = egui::RichText::new(name).size(sz);
                        if bold {
                            rt = rt.strong();
                        }
                        if lvl == HeadingLevel::Quote {
                            rt = rt.italics();
                        }
                        if matches!(lvl, HeadingLevel::H1 | HeadingLevel::H2) {
                            rt = rt.color(pal.accent);
                        }
                        let btn = egui::Button::new(rt)
                            .selected(active)
                            .min_size(egui::vec2(52.0, 42.0));
                        if ui.add_enabled(!ro && cur_heading.is_some(), btn).clicked() {
                            pick_heading = Some(lvl);
                        }
                    }
                });
            });
        if let Some(lvl) = pick_heading {
            let tab = app.current_mut();
            tab.push_undo("스타일 적용");
            if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
                p.heading = lvl;
                for r in &mut p.runs {
                    r.style.font_size_pt = lvl.default_size_pt();
                    r.style.bold = matches!(lvl, HeadingLevel::H1 | HeadingLevel::H2 | HeadingLevel::H3);
                    r.style.italic = lvl == HeadingLevel::Quote;
                }
            }
        }
    });

    ribbon_group(ui, "글자 · 문단", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::CharShape, "글자 모양", false, true, &pal)
            .on_hover_text("글자 모양 · 장평 · 자간 (Alt+L)")
            .clicked()
        {
            app.show_char_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::ParaShape, "문단 모양", false, true, &pal)
            .on_hover_text("문단 모양 · 들여쓰기 · 줄 간격 (Alt+T)")
            .clicked()
        {
            app.show_para_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::NewPara, "새 문단", false, !ro, &pal).clicked() {
            let p = app.new_default_paragraph("");
            app.insert_block_after_selected(Block::Paragraph(p), "새 문단 추가");
        }
    });

    ribbon_group(ui, "문단 정렬", &pal, |ui| {
        let cur_al = app.active_alignment();
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for (a, ic, lbl) in [
                    (Alignment::Justify, IconKind::AlignJustify, "양쪽"),
                    (Alignment::Left, IconKind::AlignLeft, "왼쪽"),
                    (Alignment::Center, IconKind::AlignCenter, "가운데"),
                ] {
                    if ribbon_small_button(ui, ic, lbl, cur_al == a, !ro, &pal).clicked() {
                        app.set_selected_alignment(a);
                    }
                }
            });
            ui.horizontal(|ui| {
                for (a, ic, lbl) in [
                    (Alignment::Right, IconKind::AlignRight, "오른쪽"),
                    (Alignment::Distribute, IconKind::AlignDistribute, "배분"),
                    (Alignment::Divide, IconKind::AlignDivide, "나눔"),
                ] {
                    if ribbon_small_button(ui, ic, lbl, cur_al == a, !ro, &pal).clicked() {
                        app.set_selected_alignment(a);
                    }
                }
            });
        });
        let is_para = matches!(app.current().doc.blocks.get(sel), Some(Block::Paragraph(_)));
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::Indent, "들여쓰기", false, !ro && is_para, &pal)
                .on_hover_text("문단 왼쪽 여백 증가 (+10 pt)")
                .clicked()
            {
                adjust_para_left_indent(app, 10.0, "문단 들여쓰기 (+10pt)");
            }
            if ribbon_small_button(ui, IconKind::Outdent, "내어쓰기", false, !ro && is_para, &pal)
                .on_hover_text("문단 왼쪽 여백 감소 (-10 pt)")
                .clicked()
            {
                adjust_para_left_indent(app, -10.0, "문단 내어쓰기 (-10pt)");
            }
        });
    });

    if let Some(Block::Paragraph(p)) = app.current().doc.blocks.get(sel) {
        let mut st = p.primary_style();
        let mut list_kind = p.list_kind;
        let mut first_indent = p.first_line_indent_pt;
        let mut line_spacing = p.line_spacing_pct;
        let mut changed = false;

        ribbon_group(ui, "장평 · 자간", &pal, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("장평:");
                    changed |= ui
                        .add_enabled(!ro, egui::DragValue::new(&mut st.char_ratio).range(50..=200).suffix("%"))
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("자간:");
                    changed |= ui
                        .add_enabled(!ro, egui::DragValue::new(&mut st.char_spacing).range(-50..=50).suffix("%"))
                        .changed();
                });
            });
        });

        ribbon_group(ui, "문단 번호 · 간격", &pal, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("목록:");
                    egui::ComboBox::from_id_salt("list_kind_combo")
                        .selected_text(list_kind.label())
                        .width(108.0)
                        .show_ui(ui, |ui| {
                            for k in [
                                ListKind::None,
                                ListKind::Bullet,
                                ListKind::Numbered,
                                ListKind::KoreanGanada,
                                ListKind::Circled,
                            ] {
                                if ui.selectable_label(list_kind == k, k.label()).clicked() {
                                    list_kind = k;
                                    changed = true;
                                }
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("줄간격:");
                    egui::ComboBox::from_id_salt("line_spacing_combo")
                        .selected_text(format!("{line_spacing}%"))
                        .width(68.0)
                        .show_ui(ui, |ui| {
                            for &pct in LINE_SPACING_PRESETS_PCT {
                                if ui.selectable_label(line_spacing == pct, format!("{pct}%")).clicked() {
                                    line_spacing = pct;
                                    changed = true;
                                }
                            }
                        });
                });
            });
            ui.vertical(|ui| {
                if ribbon_small_button(ui, IconKind::StylePainter, "스타일(F6)", false, true, &pal)
                    .on_hover_text("스타일 목록 편집 및 적용 (F6)")
                    .clicked()
                {
                    app.show_styles_dialog = true;
                }
                ui.horizontal(|ui| {
                    ui.label("첫줄:");
                    changed |= ui
                        .add_enabled(!ro, egui::DragValue::new(&mut first_indent).range(-60.0..=60.0).speed(1.0).suffix("pt"))
                        .on_hover_text("첫 줄 들여쓰기(+)/내어쓰기(-) pt")
                        .changed();
                });
            });
        });

        if changed && !ro {
            let tab = app.current_mut();
            tab.push_undo("문단/글자 서식 변경");
            if let Some(Block::Paragraph(para)) = tab.doc.blocks.get_mut(sel) {
                para.list_kind = list_kind;
                para.first_line_indent_pt = first_indent;
                para.line_spacing_pct = line_spacing;
                para.set_style_all(st);
            }
        }
    }

    ribbon_group(ui, "모양 복사", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::StylePainter, "모양 복사", app.format_painter_armed, true, &pal)
            .on_hover_text("모양 복사 / 적용 (Alt+C)")
            .clicked()
        {
            app.trigger_format_painter();
        }
        ui.vertical(|ui| {
            let can_apply = !ro && (app.copied_style.is_some() || app.copied_para_shape.is_some());
            if ribbon_small_button(ui, IconKind::CharShape, "모양 적용", false, can_apply, &pal).clicked() {
                app.apply_format_painter_to_selected();
            }
            if ribbon_small_button(ui, IconKind::ClearFormat, "서식 지우기", false, !ro, &pal).clicked() {
                let tab = app.current_mut();
                tab.push_undo("서식 초기화");
                if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(sel) {
                    p.heading = HeadingLevel::Body;
                    p.alignment = Alignment::Justify;
                    p.list_kind = ListKind::None;
                    p.indent_level = 0;
                    p.first_line_indent_pt = 0.0;
                    p.right_indent_pt = 0.0;
                    p.line_spacing_pct = 160;
                    p.set_style_all(CharStyle::default());
                }
            }
        });
    });
}

