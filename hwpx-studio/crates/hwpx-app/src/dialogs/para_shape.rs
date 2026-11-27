use eframe::egui;
use hwpx_core::{Alignment, Block, LineSpacingKind, ListKind, TabAlign, TabLeader, TabStop};

use crate::fonts::{parse_hex_color, HANCOM_BLUE};
use crate::state::YachaeApp;

/// Classic Hangul 2018 `Alt+T` 문단 모양 (Transactional 설정/취소, 4 tabs: 기본/확장/탭설정/테두리배경)
pub(super) fn draw_para_shape_dialog(app: &mut YachaeApp, ctx: &egui::Context) {
    if !app.show_para_dialog {
        app.para_draft = None;
        return;
    }
    let sel = app.current().selected_block;
    if app.para_draft.is_none() {
        if let Some(Block::Paragraph(para)) = app.current().doc.blocks.get(sel) {
            app.para_draft = Some(para.para_shape());
        }
    }
    let mut open = app.show_para_dialog;
    let ro = app.is_read_only();
    let mut commit_ps: Option<hwpx_core::ParaShape> = None;
    let mut cancel_now = false;

    egui::Window::new("문단 모양 (Alt+T)")
        .open(&mut open)
        .collapsible(false)
        .default_width(480.0)
        .show(ctx, |ui| {
            let Some(ref mut ps) = app.para_draft else {
                ui.label("문단을 선택한 뒤 문단 모양을 설정하세요.");
                return;
            };
            ui.horizontal(|ui| {
                ui.selectable_value(&mut app.para_dlg_tab, 0, "기본");
                ui.selectable_value(&mut app.para_dlg_tab, 1, "확장");
                ui.selectable_value(&mut app.para_dlg_tab, 2, "탭 설정");
                ui.selectable_value(&mut app.para_dlg_tab, 3, "테두리/배경");
            });
            ui.separator();

            if app.para_dlg_tab == 1 {
                ui.label(egui::RichText::new("줄 나눔 및 문단 보호").strong().color(HANCOM_BLUE));
                ui.add_enabled(!ro, egui::Checkbox::new(&mut ps.use_line_grid, "편집 용지 줄 격자 사용"));
                ui.add_enabled(!ro, egui::Checkbox::new(&mut ps.break_hangul_word, "한글 단위: 어절 (단어 단위) 줄 나눔"));
                ui.add_enabled(!ro, egui::Checkbox::new(&mut ps.break_latin_word, "영어 단위: 단어 단위 줄 나눔"));
                ui.add_enabled(!ro, egui::Checkbox::new(&mut ps.widow_orphan, "외톨이줄 보호"));
                ui.add_enabled(!ro, egui::Checkbox::new(&mut ps.keep_with_next, "다음 문단과 함께"));
                ui.add_enabled(!ro, egui::Checkbox::new(&mut ps.keep_lines, "문단 보호 (쪽 분리 방지)"));
                ui.add_enabled(!ro, egui::Checkbox::new(&mut ps.page_break_before, "문단 앞에서 항상 쪽 나눔"));
            } else if app.para_dlg_tab == 2 {
                ui.label(egui::RichText::new("사용자 정의 탭 설정").strong().color(HANCOM_BLUE));
                ui.horizontal(|ui| {
                    ui.label("위치(pt):");
                    ui.add_enabled(!ro, egui::DragValue::new(&mut app.tab_new_pos_pt).range(4.0..=500.0).speed(2.0));
                    egui::ComboBox::from_id_salt("tab_al_cb").selected_text(app.tab_new_align.label()).width(80.0).show_ui(ui, |ui| {
                        for a in [TabAlign::Left, TabAlign::Center, TabAlign::Right, TabAlign::Decimal] {
                            ui.selectable_value(&mut app.tab_new_align, a, a.label());
                        }
                    });
                    egui::ComboBox::from_id_salt("tab_ld_cb").selected_text(app.tab_new_leader.label()).width(70.0).show_ui(ui, |ui| {
                        for l in [TabLeader::None, TabLeader::Dot, TabLeader::Dash, TabLeader::Solid] {
                            ui.selectable_value(&mut app.tab_new_leader, l, l.label());
                        }
                    });
                    if ui.add_enabled(!ro, egui::Button::new("추가")).clicked() {
                        let p_pt = app.tab_new_pos_pt;
                        ps.tab_stops.retain(|t| (t.pos_pt - p_pt).abs() > 2.0);
                        ps.tab_stops.push(TabStop { pos_pt: p_pt, align: app.tab_new_align, leader: app.tab_new_leader });
                        ps.tab_stops.sort_by(|a, b| a.pos_pt.total_cmp(&b.pos_pt));
                    }
                });
                ui.separator();
                let mut del_idx = None;
                for (ti, ts) in ps.tab_stops.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{:.1} pt · {} · 채움선: {}", ts.pos_pt, ts.align.label(), ts.leader.label()));
                        if ui.add_enabled(!ro, egui::Button::new("삭제").small()).clicked() {
                            del_idx = Some(ti);
                        }
                    });
                }
                if let Some(di) = del_idx {
                    ps.tab_stops.remove(di);
                }
                if !ps.tab_stops.is_empty() && ui.add_enabled(!ro, egui::Button::new("모두 지우기")).clicked() {
                    ps.tab_stops.clear();
                }
            } else if app.para_dlg_tab == 3 {
                ui.label(egui::RichText::new("문단 테두리 및 배경색").strong().color(HANCOM_BLUE));
                ui.horizontal(|ui| {
                    ui.label("테두리:");
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(ps.border_color.is_none(), "없음")).clicked() {
                        ps.border_color = None;
                    }
                    for (hex, lbl) in [("#2B7CD3", "파랑"), ("#475569", "회색"), ("#15803D", "초록"), ("#B91C1C", "빨강")] {
                        let on = ps.border_color.as_deref() == Some(hex);
                        if ui.add_enabled(!ro, egui::SelectableLabel::new(on, lbl)).clicked() {
                            ps.border_color = Some(hex.to_string());
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("배경색:");
                    if ui.add_enabled(!ro, egui::SelectableLabel::new(ps.bg_color.is_none(), "없음")).clicked() {
                        ps.bg_color = None;
                    }
                    for (hex, lbl) in [("#F0F7FF", "연파랑"), ("#FEF9C3", "연노랑"), ("#F4FBF6", "연초록"), ("#F1F5F9", "연회색")] {
                        let on = ps.bg_color.as_deref() == Some(hex);
                        if ui.add_enabled(!ro, egui::SelectableLabel::new(on, egui::RichText::new(lbl).color(egui::Color32::BLACK).background_color(parse_hex_color(hex)))).clicked() {
                            ps.bg_color = Some(hex.to_string());
                        }
                    }
                });
            } else {
                egui::Grid::new("para_shape_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.label("정렬 방식:");
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for a in [Alignment::Justify, Alignment::Left, Alignment::Center, Alignment::Right, Alignment::Distribute, Alignment::Divide] {
                            ui.add_enabled(!ro, egui::SelectableLabel::new(ps.alignment == a, a.label())).clicked().then(|| ps.alignment = a);
                        }
                    });
                    ui.end_row();
                    ui.label("줄 간격:");
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("ps_ls_kind").selected_text(ps.line_spacing_kind.label()).width(90.0).show_ui(ui, |ui| {
                            for k in [LineSpacingKind::Percent, LineSpacingKind::FixedPt, LineSpacingKind::AtLeastPt] {
                                ui.selectable_value(&mut ps.line_spacing_kind, k, k.label());
                            }
                        });
                        ui.add_enabled(!ro, egui::DragValue::new(&mut ps.line_spacing_pct).range(8..=300));
                    });
                    ui.end_row();
                    ui.label("왼쪽 / 오른쪽 여백:");
                    ui.horizontal(|ui| {
                        ui.add_enabled(!ro, egui::DragValue::new(&mut ps.left_indent_pt).range(0.0..=200.0).suffix(" pt"));
                        ui.add_enabled(!ro, egui::DragValue::new(&mut ps.right_indent_pt).range(0.0..=200.0).suffix(" pt"));
                    });
                    ui.end_row();
                    ui.label("첫 줄:");
                    ui.horizontal(|ui| {
                        ui.add_enabled(!ro, egui::DragValue::new(&mut ps.first_line_indent_pt).range(-60.0..=60.0).suffix(" pt"));
                        if ui.add_enabled(!ro, egui::SelectableLabel::new(ps.first_line_indent_pt.abs() < 0.05, "보통")).clicked() {
                            ps.first_line_indent_pt = 0.0;
                        }
                        if ui.add_enabled(!ro, egui::SelectableLabel::new(ps.first_line_indent_pt > 0.05, "들여쓰기")).clicked() && ps.first_line_indent_pt <= 0.0 {
                            ps.first_line_indent_pt = 10.0;
                        }
                        if ui.add_enabled(!ro, egui::SelectableLabel::new(ps.first_line_indent_pt < -0.05, "내어쓰기")).clicked() && ps.first_line_indent_pt >= 0.0 {
                            ps.first_line_indent_pt = -10.0;
                        }
                    });
                    ui.end_row();
                    ui.label("문단 위 / 아래 간격:");
                    ui.horizontal(|ui| {
                        ui.add_enabled(!ro, egui::DragValue::new(&mut ps.space_before_pt).range(0.0..=40.0).suffix(" pt"));
                        ui.add_enabled(!ro, egui::DragValue::new(&mut ps.space_after_pt).range(0.0..=40.0).suffix(" pt"));
                    });
                    ui.end_row();
                    ui.label("문단 번호/글머리표:");
                    egui::ComboBox::from_id_salt("alt_t_list").selected_text(ps.list_kind.label()).width(150.0).show_ui(ui, |ui| {
                        for k in [ListKind::None, ListKind::Bullet, ListKind::Numbered, ListKind::KoreanGanada, ListKind::Circled] {
                            ui.selectable_value(&mut ps.list_kind, k, k.label());
                        }
                    });
                    ui.end_row();
                });
            }

            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!ro, egui::Button::new("설정(D)").min_size(egui::vec2(72.0, 24.0))).clicked() {
                    commit_ps = Some(ps.clone());
                }
                if ui.button("취소").clicked() {
                    cancel_now = true;
                }
            });
        });

    if let Some(new_ps) = commit_ps {
        let range = app.current().selected_block_range();
        let tab = app.current_mut();
        tab.push_undo("문단 모양 변경");
        for b in &mut tab.doc.blocks[range] {
            if let Block::Paragraph(p) = b {
                p.apply_para_shape(&new_ps);
            }
        }
        app.show_para_dialog = false;
        app.para_draft = None;
    } else if cancel_now || !open {
        app.show_para_dialog = false;
        app.para_draft = None;
    }
}
