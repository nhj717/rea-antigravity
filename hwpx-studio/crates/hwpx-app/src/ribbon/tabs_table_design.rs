use eframe::egui;
use hwpx_core::{Block, TableStylePreset};

use crate::config::presets::{TABLE_CELL_BG_SWATCHES, TABLE_CELL_BORDER_SWATCHES};
use crate::fonts::parse_hex_color;
use crate::icons::{ribbon_group, ribbon_large_button, IconKind};
use crate::state::YachaeApp;

fn draw_cell_color_row<'a>(
    ui: &mut egui::Ui,
    label: &str,
    swatches: &[(&'a str, &'a str)],
    enabled: bool,
) -> Option<Option<&'a str>> {
    let mut picked: Option<Option<&'a str>> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_sized(
            egui::vec2(38.0, 18.0),
            egui::Label::new(egui::RichText::new(label).size(11.0)),
        );
        if ui
            .add_enabled(
                enabled,
                egui::Button::new(egui::RichText::new("없음").size(10.0))
                    .min_size(egui::vec2(30.0, 18.0)),
            )
            .on_hover_text(format!("셀 {label}색 없음 (기본값)"))
            .clicked()
        {
            picked = Some(None);
        }
        for &(name, hex) in swatches {
            let (rect, resp) = ui.allocate_exact_size(
                egui::vec2(16.0, 16.0),
                if enabled {
                    egui::Sense::click()
                } else {
                    egui::Sense::hover()
                },
            );
            let col = parse_hex_color(hex);
            ui.painter().rect(
                rect,
                2.0,
                col,
                egui::Stroke::new(
                    if resp.hovered() { 1.6_f32 } else { 1.0_f32 },
                    egui::Color32::from_rgb(100, 116, 139),
                ),
                egui::StrokeKind::Inside,
            );
            if resp
                .on_hover_text(format!("셀 {label}색: {name} ({hex})"))
                .clicked()
            {
                picked = Some(Some(hex));
            }
        }
    });
    picked
}

pub(super) fn draw_tab_table_design(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();
    let sel = app.current().selected_block;
    if !matches!(app.current().doc.blocks.get(sel), Some(Block::Table(_))) {
        return;
    }

    ribbon_group(ui, "표 스타일", &pal, |ui| {
        if ribbon_large_button(ui, IconKind::HeaderRow, "제목줄 전환", false, !ro, &pal).clicked()
        {
            let tab = app.current_mut();
            tab.push_undo("표 제목줄 전환");
            if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                t.toggle_header_row();
            }
        }
        let cur_style = match &app.current().doc.blocks[sel] {
            Block::Table(t) => t.style,
            _ => TableStylePreset::HancomBlue,
        };
        ui.vertical(|ui| {
            for row_presets in [
                [TableStylePreset::HancomBlue, TableStylePreset::YachaeGreen],
                [TableStylePreset::Classic, TableStylePreset::Striped],
            ] {
                ui.horizontal(|ui| {
                    for preset in row_presets {
                        if ui
                            .add_enabled(
                                !ro,
                                egui::SelectableLabel::new(cur_style == preset, preset.label()),
                            )
                            .clicked()
                        {
                            let tab = app.current_mut();
                            tab.push_undo("표 스타일 변경");
                            if let Some(Block::Table(t)) = tab.doc.blocks.get_mut(sel) {
                                t.style = preset;
                            }
                        }
                    }
                });
            }
        });
    });

    ribbon_group(ui, "셀 배경 · 테두리", &pal, |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            if let Some(pick) = draw_cell_color_row(ui, "배경", TABLE_CELL_BG_SWATCHES, !ro) {
                app.table_set_cell_bg(pick);
            }
            if let Some(pick) = draw_cell_color_row(ui, "테두리", TABLE_CELL_BORDER_SWATCHES, !ro)
            {
                app.table_set_cell_border(pick);
            }
        });
    });
}

pub(super) fn draw_tab_shape(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();
    let sel = app.current().selected_block;
    ribbon_group(ui, "도형 서식", &pal, |ui| {
        if let Some(Block::Shape(sh)) = app.current().doc.blocks.get(sel).cloned() {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("채우기").size(11.0));
                    for (hex, name) in [
                        ("#E8F1FC", "파랑"),
                        ("#DCF5E4", "초록"),
                        ("#FEF3C7", "노랑"),
                        ("#FDE2E4", "분홍"),
                    ] {
                        if ui
                            .add_enabled(!ro, egui::SelectableLabel::new(sh.fill_color == hex, name))
                            .clicked()
                        {
                            let tab = app.current_mut();
                            tab.push_undo("도형 채우기 색 변경");
                            if let Some(Block::Shape(s)) = tab.doc.blocks.get_mut(sel) {
                                s.fill_color = hex.to_string();
                            }
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("선 색").size(11.0));
                    for (hex, name) in [
                        ("#2B7CD3", "파랑"),
                        ("#15803D", "초록"),
                        ("#D97706", "주황"),
                        ("#334155", "진회색"),
                    ] {
                        if ui
                            .add_enabled(
                                !ro,
                                egui::SelectableLabel::new(sh.stroke_color == hex, name),
                            )
                            .clicked()
                        {
                            let tab = app.current_mut();
                            tab.push_undo("도형 선 색 변경");
                            if let Some(Block::Shape(s)) = tab.doc.blocks.get_mut(sel) {
                                s.stroke_color = hex.to_string();
                            }
                        }
                    }
                });
            });
        } else {
            ui.label(
                egui::RichText::new("글상자 서식 편집 중")
                    .size(11.5)
                    .color(pal.text_muted),
            );
        }
    });
}

pub(super) fn draw_tab_image(app: &mut YachaeApp, ui: &mut egui::Ui) {
    let pal = app.skin.palette();
    let ro = app.is_read_only();
    let sel = app.current().selected_block;
    ribbon_group(ui, "그림 크기 · 배치", &pal, |ui| {
        if let Some(Block::Image(im)) = app.current().doc.blocks.get(sel).cloned() {
            let mut w = im.width_mm;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("너비").size(11.5));
                if ui
                    .add_enabled(
                        !ro,
                        egui::DragValue::new(&mut w)
                            .range(20.0..=180.0)
                            .speed(1.0)
                            .suffix(" mm"),
                    )
                    .changed()
                {
                    let tab = app.current_mut();
                    if let Some(Block::Image(i)) = tab.doc.blocks.get_mut(sel) {
                        i.width_mm = w;
                        tab.dirty = true;
                    }
                }
            });
        }
    });
}
