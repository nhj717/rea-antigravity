use eframe::egui;
use hwpx_core::{build_package_parts, Block, HeadingLevel};

use crate::state::{InspectorTab, RibbonTab, TaskPaneTab, YachaeApp};

pub fn draw_left_outline_panel(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_left_panel {
        return;
    }
    let pal = app.skin.palette();

    egui::SidePanel::left("yachae_outline")
        .default_width(230.0)
        .resizable(true)
        .frame(
            egui::Frame::new()
                .fill(pal.sidebar_bg)
                .inner_margin(egui::Margin::same(8))
                .stroke(egui::Stroke::new(1.0_f32, pal.hairline)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("작업 창").strong().color(pal.accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("×").on_hover_text("작업 창 닫기").clicked() {
                        app.show_left_panel = false;
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut app.task_pane_tab, TaskPaneTab::Outline, "개요");
                ui.selectable_value(&mut app.task_pane_tab, TaskPaneTab::Styles, "스타일");
                ui.selectable_value(&mut app.task_pane_tab, TaskPaneTab::Memos, "메모");
                ui.selectable_value(&mut app.task_pane_tab, TaskPaneTab::Revisions, "이력");
            });
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| match app.task_pane_tab {
                TaskPaneTab::Outline => {
                    let sel = app.current().selected_block;
                    let sel_range = app.current().selected_block_range();
                    let shift_held = ui.input(|i| i.modifiers.shift);
                    let mut jump_to: Option<usize> = None;

                    for (idx, block) in app.current().doc.blocks.iter().enumerate() {
                        let label = match block {
                            Block::Paragraph(p) => {
                                let prefix = match p.heading {
                                    HeadingLevel::H1 => "H1 ",
                                    HeadingLevel::H2 => "  H2 ",
                                    HeadingLevel::H3 => "    H3 ",
                                    HeadingLevel::Quote => "  \" ",
                                    HeadingLevel::Body => "¶ ",
                                };
                                let txt = p.plain_text();
                                let short: String = txt.chars().take(19).collect();
                                if short.is_empty() { format!("{prefix}(빈 문단)") } else { format!("{prefix}{short}") }
                            }
                            Block::Table(t) => format!("[표] {}×{}", t.row_count(), t.col_count()),
                            Block::Image(img) => format!("[그림] {}", img.caption),
                            Block::TextBox(tb) => format!("[글상자] {}", tb.title),
                            Block::Shape(sh) => format!("[도형] {}", sh.kind.label()),
                            Block::HorizontalRule => "--- 가로선".to_string(),
                            Block::PageBreak => "=== 쪽 나누기 ===".to_string(),
                            Block::ColumnBreak => "||| 단 나누기 |||".to_string(),
                        };
                        if ui.selectable_label(sel == idx || sel_range.contains(&idx), label).clicked() {
                            jump_to = Some(idx);
                        }
                    }

                    if let Some(i) = jump_to {
                        app.current_mut().select_block(i, shift_held);
                        if !shift_held {
                            match app.current().doc.blocks.get(i) {
                                Some(Block::Table(_)) => app.ribbon_tab = RibbonTab::TableLayout,
                                Some(Block::Shape(_)) => app.ribbon_tab = RibbonTab::Shape,
                                Some(Block::Image(_)) => app.ribbon_tab = RibbonTab::Image,
                                _ => {}
                            }
                        }
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.label(egui::RichText::new("용지 요약").strong().size(11.5));
                    let p = &app.current().doc.page;
                    ui.label(egui::RichText::new(format!("{:.0}×{:.0} mm ({}) · {}단", p.width_mm, p.height_mm, if p.landscape { "가로" } else { "세로" }, p.columns)).size(10.5).color(pal.text_muted));
                }
                TaskPaneTab::Styles => {
                    let ro = app.is_read_only();
                    for lvl in [HeadingLevel::Body, HeadingLevel::H1, HeadingLevel::H2, HeadingLevel::H3, HeadingLevel::Quote] {
                        if ui.add_enabled(!ro, egui::Button::new(lvl.label()).min_size(egui::vec2(190.0, 24.0))).clicked() {
                            let range = app.current().selected_block_range();
                            let tab = app.current_mut();
                            tab.push_undo("스타일 적용");
                            for b in &mut tab.doc.blocks[range] {
                                if let Block::Paragraph(p) = b {
                                    p.heading = lvl;
                                    for r in &mut p.runs {
                                        r.style.font_size_pt = lvl.default_size_pt();
                                        r.style.bold = matches!(lvl, HeadingLevel::H1 | HeadingLevel::H2 | HeadingLevel::H3);
                                        r.style.italic = lvl == HeadingLevel::Quote;
                                    }
                                }
                            }
                        }
                    }
                }
                TaskPaneTab::Memos => {
                    let mut found = false;
                    for (idx, b) in app.current().doc.blocks.iter().enumerate() {
                        if let Block::Paragraph(p) = b {
                            if let Some(m) = &p.memo {
                                found = true;
                                ui.group(|ui| {
                                    ui.label(egui::RichText::new(format!("#{}: {m}", idx + 1)).size(11.0));
                                });
                            }
                        }
                    }
                    if !found {
                        ui.label(egui::RichText::new("등록된 메모가 없습니다.").size(11.0).color(pal.text_muted));
                    }
                }
                TaskPaneTab::Revisions => {
                    let revs = app.current().doc.revisions.clone();
                    if revs.is_empty() && app.current().revision_log.is_empty() {
                        ui.label(egui::RichText::new("변경 이력이 없습니다.").size(11.0).color(pal.text_muted));
                    } else {
                        for rev in revs.iter().rev().take(20) {
                            ui.group(|ui| {
                                let state = match rev.accepted {
                                    Some(true) => "적용",
                                    Some(false) => "거절",
                                    None => "대기",
                                };
                                ui.label(egui::RichText::new(format!("[{}] {} ({state})", rev.timestamp, rev.after)).size(10.5));
                                if rev.accepted.is_none() && !app.is_read_only() {
                                    ui.horizontal(|ui| {
                                        if ui.small_button("적용").clicked() {
                                            if let Some(r) = app.current_mut().doc.revisions.iter_mut().find(|x| x.id == rev.id) {
                                                r.accepted = Some(true);
                                            }
                                        }
                                        if ui.small_button("거절").clicked() {
                                            let rid = rev.id;
                                            let b_idx = rev.block_idx;
                                            let before = rev.before.clone();
                                            let tab = app.current_mut();
                                            if let Some(Block::Paragraph(p)) = tab.doc.blocks.get_mut(b_idx) {
                                                if !before.is_empty() {
                                                    p.update_text_preserving_runs(&before);
                                                }
                                            }
                                            if let Some(r) = tab.doc.revisions.iter_mut().find(|x| x.id == rid) {
                                                r.accepted = Some(false);
                                            }
                                        }
                                    });
                                }
                            });
                        }
                        for entry in app.current().revision_log.iter().rev().take(10) {
                            ui.label(egui::RichText::new(entry).size(10.0).color(pal.text_muted));
                        }
                    }
                }
            });
        });
}

pub fn draw_right_inspector(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_inspector {
        return;
    }
    let pal = app.skin.palette();

    egui::SidePanel::right("yachae_xml_inspector")
        .default_width(370.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new("KS X 6101 (HWPX) 실시간 구조 검사기")
                    .strong()
                    .color(pal.accent),
            );
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut app.inspector_tab, InspectorTab::SectionXml, "section0.xml");
                ui.selectable_value(&mut app.inspector_tab, InspectorTab::HeaderXml, "header.xml");
                ui.selectable_value(&mut app.inspector_tab, InspectorTab::ContentHpf, "content.hpf");
                ui.selectable_value(&mut app.inspector_tab, InspectorTab::PreviewText, "PrvText.txt");
            });
            ui.separator();

            let parts = build_package_parts(&app.current().doc);
            let mut content = match app.inspector_tab {
                InspectorTab::SectionXml => parts.section0_xml,
                InspectorTab::HeaderXml => parts.header_xml,
                InspectorTab::ContentHpf => parts.content_hpf,
                InspectorTab::PreviewText => parts.preview_text,
            };

            egui::ScrollArea::both().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut content)
                        .font(egui::TextStyle::Monospace)
                        .interactive(false)
                        .desired_width(f32::INFINITY),
                );
            });
        });
}

