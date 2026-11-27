use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui;
use hwpx_core::{
    Block, CharStyle, DiffLine, Document, Metadata, PageSettings, ParaShape, PiiFinding,
    PiiOptions, ProofIssue, RevisionViewMode, ScriptScope, SearchHit, SearchOptions, ShapeKind,
    TabAlign, TabLeader,
};

use crate::clipboard::RichClipboard;
use crate::fonts::{LoadedFonts, SkinTheme};
use crate::rulers::TabStopKind;
use crate::status_bar::ViewMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatPainterMode {
    CharOnly,
    ParaOnly,
    Both,
}

impl FormatPainterMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::CharOnly => "글자 모양",
            Self::ParaOnly => "문단 모양",
            Self::Both => "글자+문단 모양",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonTab {
    Edit,
    View,
    Insert,
    Format,
    Page,
    Security,
    Review,
    Tools,
    TableDesign,
    TableLayout,
    Shape,
    Image,
}

impl RibbonTab {
    pub fn label(self) -> &'static str {
        match self {
            RibbonTab::Edit => "편집",
            RibbonTab::View => "보기",
            RibbonTab::Insert => "입력",
            RibbonTab::Format => "서식",
            RibbonTab::Page => "쪽",
            RibbonTab::Security => "보안",
            RibbonTab::Review => "검토",
            RibbonTab::Tools => "도구",
            RibbonTab::TableDesign => "표 디자인",
            RibbonTab::TableLayout => "표 레이아웃",
            RibbonTab::Shape => "도형",
            RibbonTab::Image => "그림",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskPaneTab {
    Outline,
    Styles,
    Memos,
    Revisions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorTab {
    SectionXml,
    HeaderXml,
    ContentHpf,
    PreviewText,
}

pub struct DocumentTab {
    pub doc: Document,
    pub file_path: Option<PathBuf>,
    pub source_path: Option<PathBuf>,
    pub dirty: bool,
    pub selected_block: usize,
    pub block_selection: Option<(usize, usize)>,
    pub text_selection: Option<(usize, usize, usize)>,
    pub pending_para_focus: Option<(usize, usize)>,
    pub selected_cell: Option<(usize, usize, usize)>,
    pub pending_cell_focus: Option<(usize, usize, usize)>,
    pub cell_selection: Option<(usize, usize, usize, usize, usize)>,
    pub cell_block_mode: bool,
    pub block_heights: HashMap<usize, f32>,
    pub para_metrics: HashMap<usize, (usize, f32, f32)>,
    pub cached_layout_key: (u32, u32),
    pub cached_page_count: usize,
    pub cached_cur_page: usize,
    pub undo_stack: Vec<Document>,
    pub redo_stack: Vec<Document>,
    pub last_typing_undo_time: Option<std::time::Instant>,
    pub last_typing_undo_block: Option<usize>,
    pub track_changes: bool,
    pub revision_log: Vec<String>,
    pub pending_char_style: Option<(usize, usize, CharStyle)>,
    pub revision_view_mode: RevisionViewMode,
    pub session_unlocked: bool,
}


pub struct YachaeApp {
    pub tabs: Vec<DocumentTab>,
    pub active_tab: usize,
    pub ribbon_tab: RibbonTab,
    pub ribbon_collapsed: bool,
    pub skin: SkinTheme,

    // View & UI options (Hangul 2018 defaults)
    pub zoom: f32,
    pub view_mode: ViewMode,
    pub tab_stop_kind: TabStopKind,
    pub show_rulers: bool,
    pub show_vertical_ruler: bool,
    pub ruler_in_cm: bool,
    pub show_crop_marks: bool,
    pub show_para_marks: bool,
    pub show_format_codes: bool,
    pub show_grid: bool,
    pub show_left_panel: bool,
    pub task_pane_tab: TaskPaneTab,
    pub show_inspector: bool,
    pub inspector_tab: InspectorTab,
    pub insert_mode: bool,

    // Clipboard & Style painter
    pub clipboard_block: Option<Block>,
    pub rich_clipboard: RichClipboard,
    pub copied_style: Option<CharStyle>,
    pub copied_para_shape: Option<ParaShape>,
    pub format_painter_mode: FormatPainterMode,
    pub format_painter_armed: bool,
    pub show_format_painter_dialog: bool,
    pub image_textures: HashMap<String, egui::TextureHandle>,

    // Classic Hangul 2018 Modals (F7, Alt+L, Alt+T) + Backstage + Tab Dropdowns
    pub show_file_backstage: bool,
    pub open_tab_dropdown: Option<(RibbonTab, f32)>,
    pub show_char_dialog: bool,
    pub show_para_dialog: bool,
    pub show_page_setup_dialog: bool,
    pub show_find_replace: bool,
    pub quick_find_input: String,
    pub find_query: String,
    pub replace_query: String,
    pub find_case_sensitive: bool,
    pub search_hits: Vec<SearchHit>,

    pub show_char_map: bool,
    pub char_map_category: usize,
    pub show_word_count: bool,
    pub show_doc_info: bool,
    pub show_header_footer: bool,
    pub show_table_dialog: bool,
    pub new_table_rows: usize,
    pub new_table_cols: usize,
    pub hover_table_rc: (usize, usize),
    pub show_shape_dialog: bool,
    pub shape_kind: ShapeKind,
    pub shape_text: String,
    pub shape_fill: String,
    pub shape_stroke: String,

    pub show_pii_dialog: bool,
    pub pii_findings: Vec<PiiFinding>,
    pub pii_mask_style: usize,
    pub pii_options: PiiOptions,
    pub quick_find_focused: bool,
    pub pending_ctrl_q: bool,
    pub last_window_title: String,
    pub show_proof_dialog: bool,
    pub proof_issues: Vec<ProofIssue>,
    pub show_compare_dialog: bool,
    pub compare_title: String,
    pub compare_diff: Vec<DiffLine>,
    pub show_memo_dialog: bool,
    pub memo_draft: String,
    pub show_footnote_dialog: bool,
    pub footnote_draft: String,
    pub show_hyperlink_dialog: bool,
    pub hyperlink_draft: String,
    pub show_settings_dialog: bool,
    pub show_equation_dialog: bool,
    pub equation_draft: String,
    pub show_hanja_dialog: bool,
    pub show_snippet_dialog: bool,
    pub default_font: String,
    pub auto_correct_enabled: bool,
    pub recent_files: Vec<String>,
    pub formula_draft: String,
    pub char_dlg_tab: u8,
    pub para_dlg_tab: u8,
    pub page_dlg_tab: u8,
    pub active_script_scope: ScriptScope,
    pub show_cell_split_dialog: bool,
    pub split_rows: usize,
    pub split_cols: usize,
    pub show_columns_dialog: bool,
    pub show_page_number_dialog: bool,
    pub show_styles_dialog: bool,
    pub selected_style_idx: usize,
    pub show_password_dialog: bool,
    pub password_input: String,
    pub password_confirm: String,
    pub unlock_attempt: String,
    pub show_print_dialog: bool,
    pub find_opts: SearchOptions,
    pub cur_search_hit: Option<usize>,
    pub hyperlink_label_draft: String,
    pub snippet_key_draft: String,
    pub snippet_val_draft: String,
    pub user_snippets: Vec<(String, String)>,
    pub char_draft: Option<CharStyle>,
    pub para_draft: Option<ParaShape>,
    pub page_draft: Option<PageSettings>,
    pub meta_draft: Option<Metadata>,
    pub doc_info_tab: u8,
    pub hanja_filter: String,
    pub tab_new_pos_pt: f32,
    pub tab_new_align: TabAlign,
    pub tab_new_leader: TabLeader,

    pub status_message: String,
    pub loaded_fonts: LoadedFonts,
    pub next_image_seq: usize,
}

