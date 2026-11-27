use eframe::egui;
use hwpx_core::{
    apply_quick_autocorrect, check_proofreading, mask_sensitive_info_with_options,
    scan_sensitive_info_with_options, Block, PiiMaskStyle,
};

use crate::config::metrics::MENU_ROW_DROPDOWN_PAD_X;
use crate::state::{RibbonTab, YachaeApp};
use crate::ui_helpers::menu_row;

fn dd_row(ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    menu_row(ui, label, shortcut, enabled, MENU_ROW_DROPDOWN_PAD_X)
}

fn dd_chk(ui: &mut egui::Ui, on: bool, label: &str, sc: &str, enabled: bool) -> bool {
    let txt = if on { format!("✓ {label}") } else { format!("   {label}") };
    dd_row(ui, &txt, sc, enabled)
}

pub(super) fn draw_dropdown_secondary(
    app: &mut YachaeApp,
    ui: &mut egui::Ui,
    tab: RibbonTab,
    ro: bool,
) -> bool {
    let mut close = false;
    match tab {
        RibbonTab::Page => {
            if dd_row(ui, "편집 용지(J)...", "F7", true) {
                app.show_page_setup_dialog = true;
                close = true;
            }
            let ls = app.current().doc.page.landscape;
            if dd_chk(ui, !ls, "세로 방향", "", !ro) {
                app.current_mut().push_undo("용지 세로");
                app.current_mut().doc.page.landscape = false;
                close = true;
            }
            if dd_chk(ui, ls, "가로 방향", "", !ro) {
                app.current_mut().push_undo("용지 가로");
                app.current_mut().doc.page.landscape = true;
                close = true;
            }
            let pb = app.current().doc.page.page_border;
            if dd_chk(ui, pb, "쪽 테두리", "", !ro) {
                app.current_mut().push_undo("쪽 테두리");
                app.current_mut().doc.page.page_border = !pb;
                close = true;
            }
            ui.separator();
            if dd_row(ui, "머리말 / 꼬리말(H)...", "", !ro) {
                app.show_header_footer = true;
                close = true;
            }
            if dd_row(ui, "쪽 번호 매기기(G)...", "", !ro) {
                app.show_page_number_dialog = true;
                close = true;
            }
            ui.separator();
            if dd_row(ui, "쪽 나누기(P)", "Ctrl+Enter", !ro) {
                app.insert_block_after_selected(Block::PageBreak, "쪽 나누기 삽입");
                close = true;
            }
            if dd_row(ui, "단 나누기(D)", "Ctrl+Shift+Enter", !ro) {
                app.insert_block_after_selected(Block::ColumnBreak, "단 나누기 삽입");
                close = true;
            }
            if dd_row(ui, "다단 설정(U)...", "", !ro) {
                app.show_columns_dialog = true;
                close = true;
            }
            let cur_cols = app.current().doc.page.columns;
            for c in [1u8, 2, 3] {
                if dd_chk(ui, cur_cols == c, &format!("{c}단 나누기"), "", !ro) {
                    app.current_mut().push_undo(&format!("{c}단 설정"));
                    app.current_mut().doc.page.columns = c;
                    close = true;
                }
            }
        }
        RibbonTab::Security => {
            if dd_row(ui, "문서 암호 설정(W)...", "", true) {
                app.password_input.clear();
                app.password_confirm.clear();
                app.unlock_attempt.clear();
                app.show_password_dialog = true;
                close = true;
            }
            if dd_row(ui, "배포용 문서로 저장(B)...", "", true) {
                app.action_save_distribution();
                close = true;
            }
            let ro_lbl = if app.is_read_only() { "문서 잠금 해제 (편집 허용)" } else { "읽기 전용(배포용) 잠금" };
            if dd_row(ui, ro_lbl, "", true) {
                let cur = app.is_read_only();
                app.current_mut().doc.metadata.read_only = !cur;
                close = true;
            }
            ui.separator();
            if dd_row(ui, "개인 정보 보호하기(P)...", "", true) {
                app.pii_findings = scan_sensitive_info_with_options(&app.current().doc, app.pii_options);
                app.show_pii_dialog = true;
                close = true;
            }
            if dd_row(ui, "개인정보 즉시 가리기", "", !ro) {
                let (opts, style) = (app.pii_options, PiiMaskStyle::from_index(app.pii_mask_style));
                app.current_mut().push_undo("개인정보 가리기");
                let cnt = mask_sensitive_info_with_options(&mut app.current_mut().doc, opts, style);
                app.status_message = format!("개인정보 {cnt}건 마스킹 처리됨");
                close = true;
            }
            if dd_row(ui, "메타데이터 정리", "", !ro) {
                let t = app.current_mut();
                t.push_undo("메타데이터 익명화");
                t.doc.metadata.creator = "익명".to_string();
                t.doc.metadata.subject.clear();
                t.doc.metadata.keywords.clear();
                close = true;
            }
        }
        RibbonTab::Review => {
            if dd_row(ui, "맞춤법 검사...", "F8", true) {
                app.proof_issues = check_proofreading(&app.current().doc);
                app.show_proof_dialog = true;
                close = true;
            }
            let tc = app.current().track_changes;
            if dd_chk(ui, tc, "변경 내용 추적(C)", "", true) {
                app.current_mut().track_changes = !tc;
                close = true;
            }
            let pending_cnt = app.current().doc.revisions.iter().filter(|r| r.accepted.is_none()).count();
            if dd_row(ui, "변경 내용 모두 적용", "", !ro && pending_cnt > 0) {
                app.accept_all_revisions();
                close = true;
            }
            if dd_row(ui, "변경 내용 모두 거절", "", !ro && pending_cnt > 0) {
                app.reject_all_revisions();
                close = true;
            }
            ui.separator();
            if dd_row(ui, "문서 비교(D)...", "", true) {
                app.action_compare_with_file();
                close = true;
            }
            if dd_row(ui, "새 메모(M)...", "", !ro) {
                app.show_memo_dialog = true;
                close = true;
            }
            if dd_row(ui, "메모 지우기", "", !ro) {
                let sel = app.current().selected_block;
                if let Some(Block::Paragraph(p)) = app.current_mut().doc.blocks.get_mut(sel) {
                    p.memo = None;
                    app.current_mut().dirty = true;
                }
                close = true;
            }
            if dd_row(ui, "글자 수 세기...", "", true) {
                app.show_word_count = true;
                close = true;
            }
        }
        RibbonTab::Tools => {
            if dd_row(ui, "맞춤법(S)...", "F8", true) {
                app.proof_issues = check_proofreading(&app.current().doc);
                app.show_proof_dialog = true;
                close = true;
            }
            if dd_row(ui, "한자로 바꾸기...", "F9", !ro) {
                app.show_hanja_dialog = true;
                close = true;
            }
            if dd_row(ui, "빠른 교정(Q) 실행", "", !ro) {
                app.current_mut().push_undo("빠른 교정");
                let n = apply_quick_autocorrect(&mut app.current_mut().doc);
                app.status_message = format!("빠른 교정 {n}건 적용됨");
                close = true;
            }
            ui.separator();
            if dd_row(ui, "글자판 / 상용구(K)...", "Ctrl+F3", !ro) {
                app.show_snippet_dialog = true;
                close = true;
            }
            if dd_row(ui, "문서 비교 (Diff)...", "", true) {
                app.action_compare_with_file();
                close = true;
            }
            if dd_row(ui, "HTML로 저장하기...", "", true) {
                app.action_export_html();
                close = true;
            }
            ui.separator();
            if dd_row(ui, "HWPX XML 인스펙터", "", true) {
                app.show_inspector = !app.show_inspector;
                close = true;
            }
            if dd_row(ui, "환경 설정(U)...", "", true) {
                app.show_settings_dialog = true;
                close = true;
            }
        }
        RibbonTab::TableDesign | RibbonTab::TableLayout => {
            let sel = app.current().selected_block;
            if dd_row(ui, "아래에 행 추가", "", !ro) {
                app.current_mut().push_undo("행 추가");
                if let Some(Block::Table(tbl)) = app.current_mut().doc.blocks.get_mut(sel) { tbl.add_row(); }
                close = true;
            }
            if dd_row(ui, "오른쪽에 열 추가", "", !ro) {
                app.current_mut().push_undo("열 추가");
                if let Some(Block::Table(tbl)) = app.current_mut().doc.blocks.get_mut(sel) { tbl.add_col(); }
                close = true;
            }
            if dd_row(ui, "열 너비 균등하게", "", !ro) {
                app.current_mut().push_undo("열 너비 균등");
                if let Some(Block::Table(tbl)) = app.current_mut().doc.blocks.get_mut(sel) { tbl.equalize_col_widths(); }
                close = true;
            }
            if dd_row(ui, "표 도구 상자 열기", "", true) {
                app.ribbon_tab = tab;
                app.ribbon_collapsed = false;
                close = true;
            }
        }
        RibbonTab::Shape | RibbonTab::Image => {
            if dd_row(ui, "개체 도구 상자 열기", "", true) {
                app.ribbon_tab = tab;
                app.ribbon_collapsed = false;
                close = true;
            }
        }
        _ => {}
    }
    close
}
