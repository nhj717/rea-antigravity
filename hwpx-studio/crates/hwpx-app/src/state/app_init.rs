use std::collections::HashMap;
use std::path::PathBuf;

use hwpx_core::{
    read_document_file, Document, PiiOptions, ScriptScope, SearchOptions, ShapeKind, TabAlign,
    TabLeader,
};

use crate::clipboard::RichClipboard;
use crate::fonts::LoadedFonts;
use crate::rulers::TabStopKind;
use crate::settings_store::load_settings;
use crate::status_bar::ViewMode;

use super::{DocumentTab, FormatPainterMode, InspectorTab, RibbonTab, TaskPaneTab, YachaeApp};

impl YachaeApp {
    pub fn new(loaded_fonts: LoadedFonts) -> Self {
        let initial_path = std::env::args()
            .nth(1)
            .filter(|a| !a.starts_with("--"))
            .map(PathBuf::from);
        let (first_tab, status_message) = if let Some(path) = initial_path {
            match read_document_file(&path) {
                Ok(d) => {
                    let is_hwp = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .map(|s| s.eq_ignore_ascii_case("hwp"))
                        .unwrap_or(false);
                    let save_path = if is_hwp { None } else { Some(path.clone()) };
                    let msg = if is_hwp {
                        format!("HWP 5.0 열림: {} (저장 시 .hwpx로 변환됩니다)", path.display())
                    } else {
                        format!("열림: {}", path.display())
                    };
                    let mut tab = DocumentTab::new(d, save_path);
                    tab.source_path = Some(path);
                    (tab, msg)
                }
                Err(err) => (
                    DocumentTab::new(Document::new_sample(), None),
                    format!("파일 열기 실패 ({}): {err}", path.display()),
                ),
            }
        } else {
            (
                DocumentTab::new(Document::new_sample(), None),
                "준비 완료 — 야채한글 (KS X 6101 HWPX)".to_string(),
            )
        };

        let persisted = load_settings();
        Self {
            tabs: vec![first_tab],
            active_tab: 0,
            ribbon_tab: RibbonTab::Edit,
            ribbon_collapsed: false,
            skin: persisted.skin_theme(),
            zoom: 1.0,
            view_mode: ViewMode::Page,
            tab_stop_kind: TabStopKind::Left,
            show_rulers: persisted.show_rulers,
            show_vertical_ruler: persisted.show_vertical_ruler,
            ruler_in_cm: true,
            show_crop_marks: true,
            show_para_marks: persisted.show_para_marks,
            show_format_codes: false,
            show_grid: false,
            show_left_panel: false,
            task_pane_tab: TaskPaneTab::Outline,
            show_inspector: false,
            inspector_tab: InspectorTab::SectionXml,
            insert_mode: true,
            clipboard_block: None,
            rich_clipboard: RichClipboard::new(),
            copied_style: None,
            copied_para_shape: None,
            format_painter_mode: FormatPainterMode::Both,
            format_painter_armed: false,
            show_format_painter_dialog: false,
            image_textures: HashMap::new(),
            show_file_backstage: false,
            open_tab_dropdown: None,
            show_char_dialog: false,
            show_para_dialog: false,
            show_page_setup_dialog: false,
            show_find_replace: false,
            quick_find_input: String::new(),
            find_query: String::new(),
            replace_query: String::new(),
            find_case_sensitive: false,
            search_hits: Vec::new(),
            show_char_map: false,
            char_map_category: 0,
            show_word_count: false,
            show_doc_info: false,
            show_header_footer: false,
            show_table_dialog: false,
            new_table_rows: 3,
            new_table_cols: 3,
            hover_table_rc: (3, 3),
            show_shape_dialog: false,
            shape_kind: ShapeKind::RoundedRect,
            shape_text: "핵심 요약 도형".to_string(),
            shape_fill: "#E8F1FC".to_string(),
            shape_stroke: "#2B7CD3".to_string(),
            show_pii_dialog: false,
            pii_findings: Vec::new(),
            pii_mask_style: 0,
            pii_options: PiiOptions::default(),
            quick_find_focused: false,
            pending_ctrl_q: false,
            last_window_title: String::new(),
            show_proof_dialog: false,
            proof_issues: Vec::new(),
            show_compare_dialog: false,
            compare_title: String::new(),
            compare_diff: Vec::new(),
            show_memo_dialog: false,
            memo_draft: String::new(),
            show_footnote_dialog: false,
            footnote_draft: String::new(),
            show_hyperlink_dialog: false,
            hyperlink_draft: String::new(),
            show_settings_dialog: false,
            show_equation_dialog: false,
            equation_draft: "E = mc²   (또는  a² + b² = c²)".to_string(),
            show_hanja_dialog: false,
            show_snippet_dialog: false,
            default_font: persisted.default_font,
            auto_correct_enabled: persisted.auto_correct_enabled,
            recent_files: persisted.recent_files,
            formula_draft: "=SUM(A1:C1)".to_string(),
            char_dlg_tab: 0,
            para_dlg_tab: 0,
            page_dlg_tab: 0,
            active_script_scope: ScriptScope::All,
            show_cell_split_dialog: false,
            split_rows: 2,
            split_cols: 1,
            show_columns_dialog: false,
            show_page_number_dialog: false,
            show_styles_dialog: false,
            selected_style_idx: 0,
            show_password_dialog: false,
            password_input: String::new(),
            password_confirm: String::new(),
            unlock_attempt: String::new(),
            show_print_dialog: false,
            find_opts: SearchOptions::default(),
            cur_search_hit: None,
            hyperlink_label_draft: String::new(),
            snippet_key_draft: String::new(),
            snippet_val_draft: String::new(),
            user_snippets: persisted.user_snippets,
            char_draft: None,
            para_draft: None,
            page_draft: None,
            meta_draft: None,
            doc_info_tab: 0,
            hanja_filter: String::new(),
            tab_new_pos_pt: 72.0,
            tab_new_align: TabAlign::Left,
            tab_new_leader: TabLeader::Dot,
            status_message,
            loaded_fonts,
            next_image_seq: 1,
        }
    }

}
