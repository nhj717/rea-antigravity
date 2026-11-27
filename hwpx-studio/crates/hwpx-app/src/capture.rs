use std::path::PathBuf;

use eframe::egui;

use crate::fonts::SkinTheme;
use crate::state::{RibbonTab, YachaeApp};

#[derive(Clone, Copy)]
pub enum CaptureAction {
    None,
    DocInfo,
    PageSetup,
    HeaderFooter,
    CharShape,
    ParaShape,
    FindReplace,
    XmlInspector,
    SkinPastel,
    SkinDark,
    TableDialog,
    ShapeDialog,
    EquationDialog,
    CharMap,
    Footnote,
    Hyperlink,
    Memo,
    PiiScan,
    ProofSpell,
    WordCount,
    Hanja,
    Snippet,
    CompareDiff,
    Settings,
}

pub struct CaptureSpec {
    pub filename: &'static str,
    pub ribbon_tab: RibbonTab,
    pub show_file_backstage: bool,
    pub select_block: usize,
    pub action: CaptureAction,
}

pub const CAPTURE_TAB_SPECS: &[CaptureSpec] = &[
    CaptureSpec { filename: "01_file_tab.png", ribbon_tab: RibbonTab::Edit, show_file_backstage: true, select_block: 0, action: CaptureAction::None },
    CaptureSpec { filename: "02_edit_tab.png", ribbon_tab: RibbonTab::Edit, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "03_view_tab.png", ribbon_tab: RibbonTab::View, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "04_insert_tab.png", ribbon_tab: RibbonTab::Insert, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "05_format_tab.png", ribbon_tab: RibbonTab::Format, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "06_page_tab.png", ribbon_tab: RibbonTab::Page, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "07_security_tab.png", ribbon_tab: RibbonTab::Security, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "08_review_tab.png", ribbon_tab: RibbonTab::Review, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "09_tools_tab.png", ribbon_tab: RibbonTab::Tools, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "10_table_tab.png", ribbon_tab: RibbonTab::TableLayout, show_file_backstage: false, select_block: 3, action: CaptureAction::None },
];

pub const CAPTURE_ALL_SPECS: &[CaptureSpec] = &[
    CaptureSpec { filename: "01_tab_file.png", ribbon_tab: RibbonTab::Edit, show_file_backstage: true, select_block: 0, action: CaptureAction::None },
    CaptureSpec { filename: "02_tab_edit.png", ribbon_tab: RibbonTab::Edit, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "03_tab_view.png", ribbon_tab: RibbonTab::View, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "04_tab_insert.png", ribbon_tab: RibbonTab::Insert, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "05_tab_format.png", ribbon_tab: RibbonTab::Format, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "06_tab_page.png", ribbon_tab: RibbonTab::Page, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "07_tab_security.png", ribbon_tab: RibbonTab::Security, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "08_tab_review.png", ribbon_tab: RibbonTab::Review, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "09_tab_tools.png", ribbon_tab: RibbonTab::Tools, show_file_backstage: false, select_block: 1, action: CaptureAction::None },
    CaptureSpec { filename: "10_tab_table.png", ribbon_tab: RibbonTab::TableLayout, show_file_backstage: false, select_block: 3, action: CaptureAction::None },
    CaptureSpec { filename: "11_tool_doc_info.png", ribbon_tab: RibbonTab::Edit, show_file_backstage: false, select_block: 1, action: CaptureAction::DocInfo },
    CaptureSpec { filename: "12_tool_page_setup_f7.png", ribbon_tab: RibbonTab::Page, show_file_backstage: false, select_block: 1, action: CaptureAction::PageSetup },
    CaptureSpec { filename: "13_tool_header_footer.png", ribbon_tab: RibbonTab::Page, show_file_backstage: false, select_block: 1, action: CaptureAction::HeaderFooter },
    CaptureSpec { filename: "14_tool_char_shape_alt_l.png", ribbon_tab: RibbonTab::Format, show_file_backstage: false, select_block: 1, action: CaptureAction::CharShape },
    CaptureSpec { filename: "15_tool_para_shape_alt_t.png", ribbon_tab: RibbonTab::Format, show_file_backstage: false, select_block: 1, action: CaptureAction::ParaShape },
    CaptureSpec { filename: "16_tool_find_replace.png", ribbon_tab: RibbonTab::Edit, show_file_backstage: false, select_block: 1, action: CaptureAction::FindReplace },
    CaptureSpec { filename: "17_tool_xml_inspector.png", ribbon_tab: RibbonTab::View, show_file_backstage: false, select_block: 1, action: CaptureAction::XmlInspector },
    CaptureSpec { filename: "18_tool_skin_pastel.png", ribbon_tab: RibbonTab::View, show_file_backstage: false, select_block: 1, action: CaptureAction::SkinPastel },
    CaptureSpec { filename: "19_tool_skin_dark.png", ribbon_tab: RibbonTab::View, show_file_backstage: false, select_block: 1, action: CaptureAction::SkinDark },
    CaptureSpec { filename: "20_tool_table_dialog.png", ribbon_tab: RibbonTab::Insert, show_file_backstage: false, select_block: 1, action: CaptureAction::TableDialog },
    CaptureSpec { filename: "21_tool_shape_dialog.png", ribbon_tab: RibbonTab::Insert, show_file_backstage: false, select_block: 1, action: CaptureAction::ShapeDialog },
    CaptureSpec { filename: "22_tool_equation_dialog.png", ribbon_tab: RibbonTab::Insert, show_file_backstage: false, select_block: 1, action: CaptureAction::EquationDialog },
    CaptureSpec { filename: "23_tool_char_map.png", ribbon_tab: RibbonTab::Insert, show_file_backstage: false, select_block: 1, action: CaptureAction::CharMap },
    CaptureSpec { filename: "24_tool_footnote.png", ribbon_tab: RibbonTab::Insert, show_file_backstage: false, select_block: 1, action: CaptureAction::Footnote },
    CaptureSpec { filename: "25_tool_hyperlink.png", ribbon_tab: RibbonTab::Insert, show_file_backstage: false, select_block: 1, action: CaptureAction::Hyperlink },
    CaptureSpec { filename: "26_tool_memo.png", ribbon_tab: RibbonTab::Review, show_file_backstage: false, select_block: 1, action: CaptureAction::Memo },
    CaptureSpec { filename: "27_tool_pii_scan.png", ribbon_tab: RibbonTab::Security, show_file_backstage: false, select_block: 1, action: CaptureAction::PiiScan },
    CaptureSpec { filename: "28_tool_proof_spell.png", ribbon_tab: RibbonTab::Review, show_file_backstage: false, select_block: 1, action: CaptureAction::ProofSpell },
    CaptureSpec { filename: "29_tool_word_count.png", ribbon_tab: RibbonTab::Review, show_file_backstage: false, select_block: 1, action: CaptureAction::WordCount },
    CaptureSpec { filename: "30_tool_hanja_f9.png", ribbon_tab: RibbonTab::Tools, show_file_backstage: false, select_block: 1, action: CaptureAction::Hanja },
    CaptureSpec { filename: "31_tool_snippet_ctrl_f3.png", ribbon_tab: RibbonTab::Tools, show_file_backstage: false, select_block: 1, action: CaptureAction::Snippet },
    CaptureSpec { filename: "32_tool_compare_diff.png", ribbon_tab: RibbonTab::Tools, show_file_backstage: false, select_block: 1, action: CaptureAction::CompareDiff },
    CaptureSpec { filename: "33_tool_settings.png", ribbon_tab: RibbonTab::Tools, show_file_backstage: false, select_block: 1, action: CaptureAction::Settings },
];

pub struct CaptureController {
    out_dir: PathBuf,
    specs: &'static [CaptureSpec],
    step: usize,
    wait_frames: u8,
    requested: bool,
    applied_step: Option<usize>,
}

impl CaptureController {
    pub fn from_args() -> Option<Self> {
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            if arg == "--capture-tabs" {
                return args.next().map(|d| Self::new(PathBuf::from(d), CAPTURE_TAB_SPECS));
            }
            if arg == "--capture-all" {
                return args.next().map(|d| Self::new(PathBuf::from(d), CAPTURE_ALL_SPECS));
            }
        }
        None
    }

    fn new(out_dir: PathBuf, specs: &'static [CaptureSpec]) -> Self {
        Self {
            out_dir,
            specs,
            step: 0,
            wait_frames: 0,
            requested: false,
            applied_step: None,
        }
    }

    pub fn prepare_frame(&mut self, app: &mut YachaeApp) {
        if self.applied_step != Some(self.step) {
            if let Some(spec) = self.specs.get(self.step) {
                apply_capture_spec(app, spec);
                self.applied_step = Some(self.step);
            }
        }
    }

    pub fn finalize_frame(&mut self, ctx: &egui::Context) {
        ctx.request_repaint();

        let mut captured_img: Option<std::sync::Arc<egui::ColorImage>> = None;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Screenshot { image, .. } = ev {
                    captured_img = Some(image.clone());
                }
            }
        });

        if let Some(img) = captured_img {
            if let Some(spec) = self.specs.get(self.step) {
                let _ = std::fs::create_dir_all(&self.out_dir);
                let path = self.out_dir.join(spec.filename);
                let (w, h) = (img.width() as u32, img.height() as u32);
                if let Some(rgba) = image::RgbaImage::from_raw(w, h, img.as_raw().to_vec()) {
                    let _ = rgba.save(&path);
                }
            }
            self.step += 1;
            self.wait_frames = 0;
            self.requested = false;
            if self.step >= self.specs.len() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        } else if self.step < self.specs.len() {
            if self.wait_frames < 5 {
                self.wait_frames += 1;
            } else if !self.requested {
                self.requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
        }
    }
}

fn apply_capture_spec(app: &mut YachaeApp, spec: &CaptureSpec) {
    app.reset_all_modals();
    app.ribbon_tab = spec.ribbon_tab;
    app.show_file_backstage = spec.show_file_backstage;
    app.ribbon_collapsed = false;
    let max_b = app.current().doc.blocks.len().saturating_sub(1);
    app.current_mut().selected_block = spec.select_block.min(max_b);
    app.current_mut().block_selection = None;
    if matches!(spec.ribbon_tab, RibbonTab::TableDesign | RibbonTab::TableLayout) {
        app.current_mut().selected_cell = Some((spec.select_block.min(max_b), 1, 1));
    } else {
        app.current_mut().selected_cell = None;
    }

    match spec.action {
        CaptureAction::None => {}
        CaptureAction::DocInfo => app.show_doc_info = true,
        CaptureAction::PageSetup => app.show_page_setup_dialog = true,
        CaptureAction::HeaderFooter => app.show_header_footer = true,
        CaptureAction::CharShape => app.show_char_dialog = true,
        CaptureAction::ParaShape => app.show_para_dialog = true,
        CaptureAction::FindReplace => {
            app.find_query = "야채한글".to_string();
            app.replace_query = "야채한글 2018".to_string();
            app.search_hits = hwpx_core::find_in_document(&app.current().doc, &app.find_query, false);
            app.show_find_replace = true;
        }
        CaptureAction::XmlInspector => {
            app.show_inspector = true;
            app.show_format_codes = true;
        }
        CaptureAction::SkinPastel => app.skin = SkinTheme::Pastel,
        CaptureAction::SkinDark => app.skin = SkinTheme::Dark,
        CaptureAction::TableDialog => app.show_table_dialog = true,
        CaptureAction::ShapeDialog => app.show_shape_dialog = true,
        CaptureAction::EquationDialog => app.show_equation_dialog = true,
        CaptureAction::CharMap => app.show_char_map = true,
        CaptureAction::Footnote => {
            app.footnote_draft = "KS X 6101 (OWPML) 공개 표준 규격 참조".to_string();
            app.show_footnote_dialog = true;
        }
        CaptureAction::Hyperlink => {
            app.hyperlink_draft = "https://standard.go.kr".to_string();
            app.show_hyperlink_dialog = true;
        }
        CaptureAction::Memo => {
            app.memo_draft = "표 열 너비 및 헤더 서식 최종 검토 필요".to_string();
            app.show_memo_dialog = true;
        }
        CaptureAction::PiiScan => {
            app.pii_findings = hwpx_core::scan_sensitive_info(&app.current().doc);
            app.show_pii_dialog = true;
        }
        CaptureAction::ProofSpell => {
            app.proof_issues = hwpx_core::check_proofreading(&app.current().doc);
            app.show_proof_dialog = true;
        }
        CaptureAction::WordCount => app.show_word_count = true,
        CaptureAction::Hanja => app.show_hanja_dialog = true,
        CaptureAction::Snippet => app.show_snippet_dialog = true,
        CaptureAction::CompareDiff => {
            let mut revised = app.current().doc.clone();
            revised.blocks.push(hwpx_core::Block::Paragraph(
                hwpx_core::Paragraph::new_text("개정안: 부록 및 검수 체크리스트 항목이 추가되었습니다."),
            ));
            app.compare_title = "sample_revised.hwpx".to_string();
            app.compare_diff = hwpx_core::diff_documents(&app.current().doc, &revised);
            app.show_compare_dialog = true;
        }
        CaptureAction::Settings => app.show_settings_dialog = true,
    }
}
