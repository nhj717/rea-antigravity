use eframe::egui;

use crate::fonts::{SkinPalette, HANCOM_BLUE};
use crate::state::YachaeApp;
use crate::ui_helpers::button_fill_color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Page,
    Web,
    TwoPage,
}

impl ViewMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Page => "쪽 윤곽",
            Self::Web => "웹 모양",
            Self::TwoPage => "두 쪽",
        }
    }
}

fn col_index_to_letter(col: usize) -> String {
    let mut n = col;
    let mut out = String::new();
    loop {
        out.insert(0, (b'A' + (n % 26) as u8) as char);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    out
}

fn draw_view_mode_icon(ui: &mut egui::Ui, mode: ViewMode, active: bool, pal: &SkinPalette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, 18.0), egui::Sense::click());
    let bg = button_fill_color(
        active,
        resp.hovered(),
        pal.is_dark,
        (egui::Color32::from_rgb(212, 231, 252), egui::Color32::from_rgb(45, 76, 114)),
        (egui::Color32::from_rgb(228, 236, 246), egui::Color32::from_rgb(56, 63, 76)),
    );
    let border = if active { pal.accent } else { egui::Color32::TRANSPARENT };
    let p = ui.painter();
    p.rect(rect, 2.0, bg, egui::Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);
    let st = egui::Stroke::new(1.1_f32, if active { pal.accent } else { pal.text_muted });
    let r = rect.shrink2(egui::vec2(4.0, 3.0));
    match mode {
        ViewMode::Page => {
            p.rect_stroke(r, 0.5, st, egui::StrokeKind::Inside);
            p.line_segment([egui::pos2(r.min.x + 2.5, r.min.y + 4.0), egui::pos2(r.max.x - 2.5, r.min.y + 4.0)], st);
            p.line_segment([egui::pos2(r.min.x + 2.5, r.min.y + 7.5), egui::pos2(r.max.x - 2.5, r.min.y + 7.5)], st);
        }
        ViewMode::Web => {
            p.rect_stroke(r, 0.5, st, egui::StrokeKind::Inside);
            p.line_segment([egui::pos2(r.min.x, r.min.y + 3.0), egui::pos2(r.max.x, r.min.y + 3.0)], st);
            p.line_segment([egui::pos2(r.min.x + 2.5, r.min.y + 7.0), egui::pos2(r.max.x - 2.5, r.min.y + 7.0)], st);
        }
        ViewMode::TwoPage => {
            let mid = r.center().x;
            p.rect_stroke(egui::Rect::from_min_max(r.min, egui::pos2(mid - 0.5, r.max.y)), 0.5, st, egui::StrokeKind::Inside);
            p.rect_stroke(egui::Rect::from_min_max(egui::pos2(mid + 0.5, r.min.y), r.max), 0.5, st, egui::StrokeKind::Inside);
        }
    }
    resp.on_hover_text(mode.label())
}

pub fn draw_status_bar(app: &mut YachaeApp, ctx: &egui::Context) {
    let pal = app.skin.palette();
    egui::TopBottomPanel::bottom("yachae_status_bar")
        .frame(
            egui::Frame::new()
                .fill(pal.status_bg)
                .inner_margin(egui::Margin::symmetric(8, 3))
                .stroke(egui::Stroke::new(1.0_f32, pal.hairline)),
        )
        .show(ctx, |ui| {
            let stats = app.current().doc.stats();
            let total_pages = app.current().cached_page_count.max(1);
            let cur_page = app.current().cached_cur_page.clamp(1, total_pages);
            let cols = app.current().doc.page.columns;
            let sel_block = app.current().selected_block;
            let sel_cell = app.current().selected_cell;
            let text_sel = app.current().text_selection;
            let track_changes = app.current().track_changes;
            let total_w = ui.available_width();
            let compact = total_w < 1040.0;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = if compact { 4.0 } else { 5.0 };
                ui.label(egui::RichText::new(format!("{cur_page}/{total_pages}쪽")).size(11.0));
                ui.separator();
                ui.label(egui::RichText::new(format!("{cols}단")).size(11.0));
                ui.separator();

                if let Some((_, r, c)) = sel_cell {
                    let cell_addr = format!("({}{}): 문자 입력", col_index_to_letter(c), r + 1);
                    ui.label(egui::RichText::new(cell_addr).size(11.0).color(HANCOM_BLUE));
                } else {
                    let (line_num, col_num) = if let Some(hwpx_core::Block::Paragraph(p)) = app.current().doc.blocks.get(sel_block) {
                        let txt = p.plain_text();
                        let pos = text_sel
                            .filter(|(b, _, _)| *b == sel_block)
                            .map(|(_, _, end)| end)
                            .unwrap_or(0);
                        let before: String = txt.chars().take(pos).collect();
                        let local_ln = before.matches('\n').count() + 1;
                        let local_col = before.rsplit('\n').next().map(|s| s.chars().count()).unwrap_or(0) + 1;
                        (sel_block + local_ln, local_col)
                    } else {
                        (sel_block + 1, 1)
                    };
                    ui.label(egui::RichText::new(format!("{line_num}줄")).size(11.0));
                    ui.separator();
                    ui.label(egui::RichText::new(format!("{col_num}칸")).size(11.0));
                }

                ui.separator();
                ui.label(egui::RichText::new(format!("{}글자", stats.chars)).size(11.0))
                    .on_hover_text(format!(
                        "문단 {} · 표 {} · 글자 {} (공백제외 {})",
                        stats.paragraphs, stats.tables, stats.chars, stats.chars_no_spaces
                    ));
                if !compact && sel_cell.is_none() {
                    ui.separator();
                    ui.label(egui::RichText::new("문자 입력").size(11.0))
                        .on_hover_text(format!("KS X 6101 · 글꼴: {}", app.loaded_fonts.summary()));
                }
                if !compact {
                    ui.separator();
                    ui.label(egui::RichText::new("1/1 구역").size(11.0));
                }
                ui.separator();

                let mode_text = if app.insert_mode { "삽입" } else { "수정" };
                if ui.add(egui::Button::new(egui::RichText::new(mode_text).size(11.0)).frame(false)).on_hover_text("Insert 키로 삽입/수정 전환").clicked() {
                    app.insert_mode = !app.insert_mode;
                }
                ui.separator();

                let tc_text = if compact {
                    if track_changes { "기록 중" } else { "기록 중지" }
                } else if track_changes {
                    "변경 내용 [기록 중]"
                } else {
                    "변경 내용 [기록 중지]"
                };
                let tc_col = if track_changes { egui::Color32::from_rgb(200, 45, 45) } else { HANCOM_BLUE };
                if ui.add(egui::Button::new(egui::RichText::new(tc_text).size(11.0).color(tc_col)).frame(false))
                    .on_hover_text("변경 내용 추적 전환")
                    .clicked()
                {
                    let next = !track_changes;
                    app.current_mut().track_changes = next;
                    app.status_message = if next {
                        "변경 내용 기록을 시작했습니다.".to_string()
                    } else {
                        "변경 내용 기록을 중지했습니다.".to_string()
                    };
                }

                // Right-aligned controls first so remaining space for status_message is 100% overlap-free!
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{:.0}%", app.zoom * 100.0)).size(11.0));
                    let slider_w = if compact { 64.0 } else { 88.0 };
                    ui.scope(|ui| {
                        ui.spacing_mut().slider_width = slider_w;
                        ui.add(egui::Slider::new(&mut app.zoom, 0.25..=4.00).show_value(false).step_by(0.05));
                    });
                    if !compact {
                        if ui.add(egui::Button::new(egui::RichText::new("폭 맞춤").size(10.5)).frame(false)).clicked() {
                            app.zoom = 1.25;
                        }
                        if ui.add(egui::Button::new(egui::RichText::new("쪽 맞춤").size(10.5)).frame(false)).clicked() {
                            app.zoom = 0.85;
                        }
                        ui.separator();
                    }

                    // 3 Authentic HWP 2018 Vector View Mode Icons (쪽 윤곽 / 웹 모양 / 두 쪽)
                    for mode in [ViewMode::TwoPage, ViewMode::Web, ViewMode::Page] {
                        if draw_view_mode_icon(ui, mode, app.view_mode == mode, &pal).clicked() {
                            app.view_mode = mode;
                        }
                    }

                    let rem_w = ui.available_width() - 12.0;
                    if rem_w >= 56.0 {
                        ui.separator();
                        ui.add_sized(
                            egui::vec2(rem_w, 16.0),
                            egui::Label::new(
                                egui::RichText::new(&app.status_message)
                                    .size(10.5)
                                    .color(pal.text_muted),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&app.status_message);
                    }
                });
            });
        });
}
