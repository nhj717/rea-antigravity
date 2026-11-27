use eframe::egui;
use hwpx_core::{Block, HeadingLevel, ShapeBlock, ShapeKind};

use crate::icons::{ribbon_group, ribbon_large_button, ribbon_small_button, IconKind};
use crate::state::YachaeApp;

use super::default_textbox;


pub(super) fn draw_tab_insert(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();

    // Hangul 2018 Signature Inline Mini Shape Palette on `입력`
    ribbon_group(ui, "도형 팔레트", &pal, |ui| {
        egui::Frame::new()
            .fill(if pal.is_dark {
                egui::Color32::from_rgb(38, 43, 52)
            } else {
                egui::Color32::WHITE
            })
            .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
            .corner_radius(egui::CornerRadius::same(2))
            .inner_margin(egui::Margin::symmetric(5, 3))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(3.0, 2.0);
                    ui.horizontal(|ui| {
                        for (lbl, tip, kind) in [
                            ("□", "직사각형 넣기", ShapeKind::Rectangle),
                            ("◎", "둥근 사각형 넣기", ShapeKind::RoundedRect),
                            ("○", "타원 넣기", ShapeKind::Ellipse),
                        ] {
                            if ui
                                .add_enabled(!ro, egui::Button::new(lbl).min_size(egui::vec2(24.0, 20.0)))
                                .on_hover_text(tip)
                                .clicked()
                            {
                                let sh = ShapeBlock::new(kind, kind.label());
                                app.insert_block_after_selected(Block::Shape(sh), &format!("{} 삽입", kind.label()));
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        for (lbl, tip, kind) in [
                            ("→", "화살표 도형 넣기", ShapeKind::ArrowRight),
                            ("◇", "말풍선 넣기", ShapeKind::Callout),
                        ] {
                            if ui
                                .add_enabled(!ro, egui::Button::new(lbl).min_size(egui::vec2(24.0, 20.0)))
                                .on_hover_text(tip)
                                .clicked()
                            {
                                let sh = ShapeBlock::new(kind, kind.label());
                                app.insert_block_after_selected(Block::Shape(sh), &format!("{} 삽입", kind.label()));
                            }
                        }
                        if ui
                            .add_enabled(!ro, egui::Button::new("가").min_size(egui::vec2(24.0, 20.0)))
                            .on_hover_text("가로 글상자 넣기")
                            .clicked()
                        {
                            app.insert_block_after_selected(
                                Block::TextBox(default_textbox(
                                    "가로 글상자",
                                    "내용을 입력하세요.",
                                    "#2B7CD3",
                                    "#F0F7FF",
                                )),
                                "가로 글상자 삽입",
                            );
                        }
                    });
                });
            });
    });

    ribbon_group(ui, "표 · 그림 · 개체", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Table, "표", false, !ro, &pal).clicked() {
            app.show_table_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::Image, "그림", false, !ro, &pal).clicked() {
            app.action_insert_image();
        }
        if ribbon_large_button(ui, IconKind::TextBox, "글상자", false, !ro, &pal).clicked() {
            app.insert_block_after_selected(
                Block::TextBox(default_textbox(
                    "글상자 제목",
                    "강조할 내용을 입력하세요.",
                    "#2B7CD3",
                    "#F0F7FF",
                )),
                "글상자 삽입",
            );
        }
        if ribbon_large_button(ui, IconKind::Shape, "도형", false, !ro, &pal).clicked() {
            app.show_shape_dialog = true;
        }
        if ribbon_large_button(ui, IconKind::Equation, "수식", false, !ro, &pal).clicked() {
            app.show_equation_dialog = true;
        }
    });

    ribbon_group(ui, "구분 · 차례", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::Toc, "차례(목차)", false, !ro, &pal)
            .on_hover_text("문서의 H1/H2/H3 제목으로 자동 목차 생성")
            .clicked()
        {
            let mut lines = Vec::new();
            for b in &app.current().doc.blocks {
                if let Block::Paragraph(p) = b {
                    match p.heading {
                        HeadingLevel::H1 => lines.push(format!("■ {}", p.plain_text())),
                        HeadingLevel::H2 => lines.push(format!("   ▸ {}", p.plain_text())),
                        HeadingLevel::H3 => lines.push(format!("      · {}", p.plain_text())),
                        _ => {}
                    }
                }
            }
            let body = if lines.is_empty() {
                "제목 1~3 스타일 문단이 없습니다.".to_string()
            } else {
                lines.join("\n")
            };
            app.insert_block_after_selected(
                Block::TextBox(default_textbox(
                    "차례 (자동 목차)",
                    &body,
                    "#15803D",
                    "#F4FBF6",
                )),
                "자동 목차 생성",
            );
        }
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::HorizLine, "가로선", false, !ro, &pal).clicked() {
                app.insert_block_after_selected(Block::HorizontalRule, "가로 구분선 삽입");
            }
            if ribbon_small_button(ui, IconKind::PageBreak, "쪽 나누기", false, !ro, &pal).clicked() {
                app.insert_block_after_selected(Block::PageBreak, "쪽 나누기 삽입");
            }
        });
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::Columns, "단 나누기", false, !ro, &pal)
                .on_hover_text("다단 편집 시 다음 단으로 넘기기")
                .clicked()
            {
                app.insert_block_after_selected(Block::ColumnBreak, "단 나누기 삽입");
            }
        });
    });

    ribbon_group(ui, "주석 · 머리말", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::HeaderFooter, "머리/꼬리말", false, true, &pal).clicked() {
            app.show_header_footer = true;
        }
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::Footnote, "각주 넣기", false, !ro, &pal).clicked() {
                let sel = app.current().selected_block;
                app.footnote_draft = match app.current().doc.blocks.get(sel) {
                    Some(Block::Paragraph(p)) => p.footnote.clone().unwrap_or_default(),
                    _ => String::new(),
                };
                app.show_footnote_dialog = true;
            }
            if ribbon_small_button(ui, IconKind::Hyperlink, "하이퍼링크", false, !ro, &pal).clicked() {
                let sel = app.current().selected_block;
                app.hyperlink_draft = match app.current().doc.blocks.get(sel) {
                    Some(Block::Paragraph(p)) => p.hyperlink.clone().unwrap_or_default(),
                    _ => String::new(),
                };
                app.show_hyperlink_dialog = true;
            }
        });
    });

    ribbon_group(ui, "문자 · 메모", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::CharMap, "문자표", false, !ro, &pal)
            .on_hover_text("문자표 (Ctrl+F10)")
            .clicked()
        {
            app.show_char_map = true;
        }
        ui.vertical(|ui| {
            if ribbon_small_button(ui, IconKind::Calendar, "날짜/시간", false, !ro, &pal).clicked() {
                let today = chrono::Local::now().format("%Y년 %m월 %d일").to_string();
                app.append_text_to_selected_para(&today);
            }
            if ribbon_small_button(ui, IconKind::Memo, "메모 넣기", false, !ro, &pal).clicked() {
                let sel = app.current().selected_block;
                app.memo_draft = match app.current().doc.blocks.get(sel) {
                    Some(Block::Paragraph(p)) => p.memo.clone().unwrap_or_default(),
                    _ => String::new(),
                };
                app.show_memo_dialog = true;
            }
        });
    });
}

