use std::collections::HashMap;

use crate::config::{fonts::STYLE_REGISTRY_SEED_FONTS, palette};
use crate::model::{
    pt_to_hwpunit, pt_to_hwpunit_signed, Alignment, CharStyle, CharStyleKey, LineSpacingKind,
    ListKind, Paragraph, TabStop, TableCell, TableStylePreset,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct ParaStyleKey {
    pub(super) alignment: Alignment,
    pub(super) line_spacing_pct: u16,
    pub(super) line_spacing_kind: LineSpacingKind,
    pub(super) indent_level: u8,
    pub(super) left_indent_hu: u32,
    pub(super) first_indent_hu: i32,
    pub(super) right_indent_hu: u32,
    pub(super) space_before_hu: u32,
    pub(super) space_after_hu: u32,
    pub(super) list_kind: ListKind,
    pub(super) use_line_grid: bool,
    pub(super) break_hangul_word: bool,
    pub(super) break_latin_word: bool,
    pub(super) widow_orphan: bool,
    pub(super) keep_with_next: bool,
    pub(super) keep_lines: bool,
    pub(super) page_break_before: bool,
    pub(super) tab_pr_id: usize,
    pub(super) border_fill_id: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TabPrKey(Vec<(i32, u8, u8)>);

pub(super) struct StyleRegistry {
    pub(super) char_styles: Vec<CharStyle>,
    char_index: HashMap<CharStyleKey, usize>,
    pub(super) para_styles: Vec<ParaStyleKey>,
    para_index: HashMap<ParaStyleKey, usize>,
    pub(super) tab_lists: Vec<Vec<TabStop>>,
    tab_index: HashMap<TabPrKey, usize>,
    pub(super) font_names: Vec<String>,
    pub(super) extra_border_fills: Vec<(Option<String>, String)>,
}

impl StyleRegistry {
    pub(super) fn new() -> Self {
        let mut reg = Self {
            char_styles: Vec::new(),
            char_index: HashMap::new(),
            para_styles: Vec::new(),
            para_index: HashMap::new(),
            tab_lists: vec![Vec::new()],
            tab_index: HashMap::from([(TabPrKey(Vec::new()), 0)]),
            font_names: STYLE_REGISTRY_SEED_FONTS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            extra_border_fills: Vec::new(),
        };
        reg.intern_char(&CharStyle::default());
        for align in [
            Alignment::Justify,
            Alignment::Left,
            Alignment::Center,
            Alignment::Right,
            Alignment::Distribute,
            Alignment::Divide,
        ] {
            reg.intern_simple_para(align);
        }
        reg
    }

    pub(super) fn font_id(&self, name: &str) -> usize {
        self.font_names.iter().position(|f| f == name).unwrap_or(0)
    }

    fn intern_font(&mut self, name: &str) {
        if !name.is_empty() && !self.font_names.iter().any(|f| f == name) {
            self.font_names.push(name.to_string());
        }
    }

    pub(super) fn intern_char(&mut self, style: &CharStyle) -> usize {
        self.intern_font(&style.font_name);
        if let Some(lf) = &style.latin_font_name {
            self.intern_font(lf);
        }
        if let Some(bc) = &style.border_color {
            let fill = style
                .highlight_color
                .clone()
                .unwrap_or_else(|| palette::WHITE.to_string());
            self.intern_custom_border_fill(Some(bc.clone()), fill);
        }
        let key = style.key();
        if let Some(&id) = self.char_index.get(&key) {
            return id;
        }
        let id = self.char_styles.len();
        self.char_styles.push(style.clone());
        self.char_index.insert(key, id);
        id
    }

    fn intern_tabs(&mut self, tabs: &[TabStop]) -> usize {
        if tabs.is_empty() {
            return 0;
        }
        let key = TabPrKey(
            tabs.iter()
                .map(|t| (pt_to_hwpunit_signed(t.pos_pt), t.align as u8, t.leader as u8))
                .collect(),
        );
        if let Some(&id) = self.tab_index.get(&key) {
            return id;
        }
        let id = self.tab_lists.len();
        self.tab_lists.push(tabs.to_vec());
        self.tab_index.insert(key, id);
        id
    }

    pub(super) fn intern_simple_para(&mut self, alignment: Alignment) -> usize {
        self.intern_para_full(
            alignment, 160, LineSpacingKind::Percent, 0, 0.0, 0.0, 0.0, 0.0, 4.0,
            ListKind::None, true, false, true, false, false, false, false, &[], None, None,
        )
    }

    pub(super) fn intern_paragraph(&mut self, p: &Paragraph) -> usize {
        self.intern_para_full(
            p.alignment,
            p.line_spacing_pct,
            p.line_spacing_kind,
            p.indent_level,
            p.left_indent_pt,
            p.first_line_indent_pt,
            p.right_indent_pt,
            p.space_before_pt,
            p.space_after_pt,
            p.list_kind,
            p.use_line_grid,
            p.break_hangul_word,
            p.break_latin_word,
            p.widow_orphan,
            p.keep_with_next,
            p.keep_lines,
            p.page_break_before,
            &p.tab_stops,
            p.border_color.as_deref(),
            p.bg_color.as_deref(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn intern_para_full(
        &mut self,
        alignment: Alignment,
        line_spacing_pct: u16,
        line_spacing_kind: LineSpacingKind,
        indent_level: u8,
        left_indent_pt: f32,
        first_line_indent_pt: f32,
        right_indent_pt: f32,
        space_before_pt: f32,
        space_after_pt: f32,
        list_kind: ListKind,
        use_line_grid: bool,
        break_hangul_word: bool,
        break_latin_word: bool,
        widow_orphan: bool,
        keep_with_next: bool,
        keep_lines: bool,
        page_break_before: bool,
        tab_stops: &[TabStop],
        border_color: Option<&str>,
        bg_color: Option<&str>,
    ) -> usize {
        let tab_pr_id = self.intern_tabs(tab_stops);
        let border_fill_id = if border_color.is_some() || bg_color.is_some() {
            let fill = bg_color.unwrap_or(palette::WHITE).to_string();
            self.intern_custom_border_fill(border_color.map(str::to_string), fill)
        } else {
            1
        };
        let eff_left = if left_indent_pt > 0.0 {
            left_indent_pt
        } else {
            indent_level as f32 * 20.0
        };
        let key = ParaStyleKey {
            alignment,
            line_spacing_pct,
            line_spacing_kind,
            indent_level,
            left_indent_hu: pt_to_hwpunit(eff_left),
            first_indent_hu: pt_to_hwpunit_signed(first_line_indent_pt),
            right_indent_hu: pt_to_hwpunit(right_indent_pt.max(0.0)),
            space_before_hu: pt_to_hwpunit(space_before_pt.max(0.0)),
            space_after_hu: pt_to_hwpunit(space_after_pt.max(0.0)),
            list_kind,
            use_line_grid,
            break_hangul_word,
            break_latin_word,
            widow_orphan,
            keep_with_next,
            keep_lines,
            page_break_before,
            tab_pr_id,
            border_fill_id,
        };
        if let Some(&id) = self.para_index.get(&key) {
            return id;
        }
        let id = self.para_styles.len();
        self.para_styles.push(key.clone());
        self.para_index.insert(key, id);
        id
    }

    pub(super) fn intern_box_border_fill(&mut self, border_color: &str, fill_color: &str) -> usize {
        let b = border_color.trim().to_ascii_uppercase();
        let f = fill_color.trim().to_ascii_uppercase();
        if b == palette::HANCOM_BLUE_ACCENT && f == palette::TEXTBOX_DEFAULT_FILL {
            return 6;
        }
        self.intern_custom_border_fill(Some(b), f)
    }

    pub(super) fn intern_custom_border_fill(
        &mut self,
        border_color: Option<String>,
        fill_color: String,
    ) -> usize {
        let b = border_color.map(|s| s.trim().to_ascii_uppercase());
        let f = fill_color.trim().to_ascii_uppercase();
        if let Some(pos) = self
            .extra_border_fills
            .iter()
            .position(|(eb, ef)| eb == &b && ef == &f)
        {
            return 7 + pos;
        }
        self.extra_border_fills.push((b, f));
        6 + self.extra_border_fills.len()
    }
}

pub(super) fn custom_cell_colors<'a>(
    style: TableStylePreset,
    cell: &'a TableCell,
) -> Option<(&'a str, &'a str)> {
    if cell.bg_color.is_none() && cell.border_color.is_none() {
        return None;
    }
    let default_fill = if cell.is_header {
        match style {
            TableStylePreset::HancomBlue => palette::HANCOM_BLUE_TINT,
            TableStylePreset::YachaeGreen => palette::YACHAE_GREEN_TINT,
            TableStylePreset::Classic | TableStylePreset::Striped => palette::CLASSIC_HEADER_TINT,
        }
    } else {
        palette::WHITE
    };
    let border = cell.border_color.as_deref().unwrap_or(palette::DEFAULT_BORDER_GRAY);
    let fill = cell.bg_color.as_deref().unwrap_or(default_fill);
    Some((border, fill))
}
