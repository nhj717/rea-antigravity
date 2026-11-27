use hwpx_core::Document;

use crate::fonts::SkinTheme;
use crate::settings_store::save_settings;
use crate::settings_store::PersistedSettings;

use super::{DocumentTab, YachaeApp};

macro_rules! any_modal_flag {
    ($self:expr, $($field:ident),+ $(,)?) => {
        $($self.$field)||+
    };
}

macro_rules! clear_modal_flags {
    ($self:expr, $($field:ident),+ $(,)?) => {
        $($self.$field = false;)+
    };
}

macro_rules! with_modal_flags {
    ($mac:ident, $self:expr) => {
        $mac!(
            $self,
            show_file_backstage,
            show_char_dialog,
            show_para_dialog,
            show_page_setup_dialog,
            show_find_replace,
            show_char_map,
            show_word_count,
            show_doc_info,
            show_header_footer,
            show_table_dialog,
            show_shape_dialog,
            show_pii_dialog,
            show_proof_dialog,
            show_compare_dialog,
            show_memo_dialog,
            show_footnote_dialog,
            show_hyperlink_dialog,
            show_settings_dialog,
            show_equation_dialog,
            show_hanja_dialog,
            show_snippet_dialog,
            show_format_painter_dialog,
            show_cell_split_dialog,
            show_columns_dialog,
            show_page_number_dialog,
            show_styles_dialog,
            show_password_dialog,
            show_print_dialog,
        )
    };
}

impl YachaeApp {
    pub fn persist_settings(&self) {
        let mut s = PersistedSettings {
            default_font: self.default_font.clone(),
            auto_correct_enabled: self.auto_correct_enabled,
            skin: String::new(),
            show_rulers: self.show_rulers,
            show_vertical_ruler: self.show_vertical_ruler,
            show_para_marks: self.show_para_marks,
            recent_files: self.recent_files.clone(),
            user_snippets: self.user_snippets.clone(),
        };
        s.set_skin_theme(self.skin);
        save_settings(&s);
    }

    pub fn record_recent_file(&mut self, path: &std::path::Path) {
        let mut s = PersistedSettings {
            recent_files: self.recent_files.clone(),
            user_snippets: self.user_snippets.clone(),
            ..PersistedSettings::default()
        };
        s.push_recent(&path.display().to_string());
        self.recent_files = s.recent_files;
        self.persist_settings();
    }

    pub fn current(&self) -> &DocumentTab {
        &self.tabs[self.active_tab]
    }

    pub fn current_mut(&mut self) -> &mut DocumentTab {
        &mut self.tabs[self.active_tab]
    }

    pub fn is_read_only(&self) -> bool {
        self.current().doc.metadata.read_only || !self.current().session_unlocked
    }

    pub fn any_modal_open(&self) -> bool {
        self.open_tab_dropdown.is_some() || with_modal_flags!(any_modal_flag, self)
    }

    pub fn reset_all_modals(&mut self) {
        with_modal_flags!(clear_modal_flags, self);
        self.open_tab_dropdown = None;
        self.char_draft = None;
        self.para_draft = None;
        self.page_draft = None;
        self.format_painter_armed = false;
        self.show_inspector = false;
        self.show_format_codes = false;
        self.skin = SkinTheme::Default;
    }

    pub fn open_new_tab(&mut self, doc: Document, msg: &str) {
        self.tabs.push(DocumentTab::new(doc, None));
        self.active_tab = self.tabs.len() - 1;
        self.status_message = msg.to_string();
    }

    pub fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 {
            self.tabs[0] = DocumentTab::new(Document::empty(), None);
            self.active_tab = 0;
            self.status_message = "새 빈 문서로 초기화했습니다.".to_string();
            return;
        }
        self.tabs.remove(idx);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }
}
