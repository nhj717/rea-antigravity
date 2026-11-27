use std::collections::HashMap;

use crate::config::palette::{HANCOM_BLUE_ACCENT, HANCOM_BLUE_TINT, TEXTBOX_DEFAULT_FILL};
use crate::model::{
    hwpunit_to_mm, Alignment, Block, BlockAlign, CharStyle, ColumnKind, HeadingLevel, ImageBlock,
    LineSpacingKind, ListKind, ObjectWrap, PageSettings, Paragraph, ShapeBlock, ShapeKind,
    TableCell, TableStylePreset, TextBoxBlock, VertAlign,
};

use quick_xml::events::BytesStart;

use super::table_grid::{
    apply_margin_attrs, apply_page_border_fill_attrs, apply_page_num_attrs, build_table_grid,
    new_cell_with_header, RawCell,
};
use super::xml_utils::{get_attr, parse_attr, parse_optional_color, ParsedHeader};

#[derive(Debug, Clone)]
pub(super) enum SpecialTblKind {
    Normal,
    TextBox {
        border_color: String,
        fill_color: String,
    },
    Shape {
        kind: ShapeKind,
        fill_color: String,
        stroke_color: String,
        width_mm: f32,
        height_mm: f32,
    },
}

pub(super) struct SectionState {
    pub(super) page_settings: Option<PageSettings>,
    pub(super) blocks: Vec<Block>,
    pub(super) in_header_ctrl: bool,
    pub(super) in_footer_ctrl: bool,
    pub(super) in_footnote_ctrl: bool,
    pub(super) in_field_hyperlink: bool,
    pub(super) in_field_memo: bool,
    pub(super) in_string_param: Option<String>,
    pub(super) cur_param_text: String,
    pub(super) in_top_p: bool,
    pub(super) cur_para: Paragraph,
    pub(super) cur_para_has_object: bool,
    pub(super) cur_run_style: CharStyle,
    pub(super) in_text: bool,
    pub(super) cur_text: String,

    pub(super) in_pic: bool,
    pub(super) pic_width_mm: Option<f32>,
    pub(super) pic_align: Option<BlockAlign>,
    pub(super) pic_wrap: ObjectWrap,
    pub(super) pending_image_idx: Option<usize>,

    pub(super) in_shape: Option<ShapeBlock>,
    pub(super) in_shape_drawtext: bool,
    pub(super) shape_para_count: usize,
    pub(super) in_line: bool,

    pub(super) table_depth: usize,
    pub(super) cur_tbl_row_cnt: usize,
    pub(super) cur_tbl_col_cnt: usize,
    pub(super) cur_tbl_rows: Vec<Vec<RawCell>>,
    pub(super) cur_tbl_special: SpecialTblKind,
    pub(super) cur_tbl_style_preset: Option<TableStylePreset>,
    pub(super) cur_tbl_width_mm: Option<f32>,
    pub(super) cur_tbl_height_mm: Option<f32>,
    pub(super) cur_tbl_pos_align: Option<BlockAlign>,
    pub(super) cur_row_cells: Option<Vec<RawCell>>,
    pub(super) cur_cell: Option<TableCell>,
    pub(super) cur_cell_addr: Option<(usize, usize)>,
    pub(super) cur_cell_width_hu: Option<u32>,
    pub(super) cell_para_count: usize,
    pub(super) cell_run_style: Option<CharStyle>,
}

impl SectionState {
    pub(super) fn new() -> Self {
        Self {
            page_settings: None,
            blocks: Vec::new(),
            in_header_ctrl: false,
            in_footer_ctrl: false,
            in_footnote_ctrl: false,
            in_field_hyperlink: false,
            in_field_memo: false,
            in_string_param: None,
            cur_param_text: String::new(),
            in_top_p: false,
            cur_para: Paragraph::new_text(""),
            cur_para_has_object: false,
            cur_run_style: CharStyle::default(),
            in_text: false,
            cur_text: String::new(),
            in_pic: false,
            pic_width_mm: None,
            pic_align: None,
            pic_wrap: ObjectWrap::TopAndBottom,
            pending_image_idx: None,
            in_shape: None,
            in_shape_drawtext: false,
            shape_para_count: 0,
            in_line: false,
            table_depth: 0,
            cur_tbl_row_cnt: 0,
            cur_tbl_col_cnt: 0,
            cur_tbl_rows: Vec::new(),
            cur_tbl_special: SpecialTblKind::Normal,
            cur_tbl_style_preset: None,
            cur_tbl_width_mm: None,
            cur_tbl_height_mm: None,
            cur_tbl_pos_align: None,
            cur_row_cells: None,
            cur_cell: None,
            cur_cell_addr: None,
            cur_cell_width_hu: None,
            cell_para_count: 0,
            cell_run_style: None,
        }
    }

    pub(super) fn flush_para_runs_if_nonempty(&mut self) {
        if !self.cur_para.runs.is_empty() {
            self.blocks.push(Block::Paragraph(self.cur_para.clone()));
            self.cur_para.runs.clear();
        }
    }

    /// Handles attribute-only elements that may arrive as either `<tag .../>` or `<tag ...>...</tag>`.
    pub(super) fn handle_shared_tag(&mut self, name: &[u8], e: &BytesStart<'_>, header: &ParsedHeader) {
        match name {
            b"pageNum" => {
                apply_page_num_attrs(e, self.page_settings.get_or_insert_with(PageSettings::a4));
            }
            b"pageBorderFill" => {
                apply_page_border_fill_attrs(
                    e,
                    header,
                    self.page_settings.get_or_insert_with(PageSettings::a4),
                );
            }
            b"margin" if self.page_settings.is_some() && self.table_depth == 0 => {
                apply_margin_attrs(e, self.page_settings.as_mut().unwrap());
            }
            b"grid" if self.page_settings.is_some() => {
                if let Some(p) = self.page_settings.as_mut() {
                    if let Some(lg) = parse_attr(e, b"lineGrid") {
                        p.line_grid = lg;
                    }
                    if let Some(cg) = parse_attr(e, b"charGrid") {
                        p.char_grid = cg;
                    }
                }
            }
            b"startNum" if self.page_settings.is_some() => {
                if let Some(st) = parse_attr::<u16>(e, b"page").filter(|&n| n >= 1) {
                    if let Some(p) = self.page_settings.as_mut() {
                        p.page_num_start = st;
                    }
                }
            }
            b"colPr" if self.page_settings.is_some() => {
                if let Some(p) = self.page_settings.as_mut() {
                    if let Some(c) = parse_attr::<u8>(e, b"colCount") {
                        p.columns = c.clamp(1, 3);
                    }
                    if let Some(tp) = get_attr(e, b"type") {
                        p.col_kind = ColumnKind::from_hwpx(&tp);
                    }
                    if let Some(gap) = parse_attr::<u32>(e, b"sameGap").filter(|&g| g > 0) {
                        p.col_gap_mm = hwpunit_to_mm(gap);
                    }
                }
            }
            b"colLine" if self.page_settings.is_some() => {
                if let Some(p) = self.page_settings.as_mut() {
                    p.col_divider_line = get_attr(e, b"type")
                        .map(|t| !t.eq_ignore_ascii_case("NONE"))
                        .unwrap_or(true);
                }
            }
            b"subList" if self.table_depth == 1 => {
                if let Some(cell) = self.cur_cell.as_mut() {
                    if let Some(va) = get_attr(e, b"vertAlign") {
                        cell.vert_align = VertAlign::from_hwpx(&va);
                    }
                }
            }
            b"sz" if self.in_shape.is_some() && !self.in_shape_drawtext => {
                if let Some(sh) = self.in_shape.as_mut() {
                    if let Some(w) = parse_attr(e, b"width") {
                        sh.width_mm = hwpunit_to_mm(w);
                    }
                    if let Some(h) = parse_attr(e, b"height") {
                        sh.height_mm = hwpunit_to_mm(h);
                    }
                }
            }
            b"pos" if self.in_shape.is_some() && !self.in_shape_drawtext => {
                if let Some(sh) = self.in_shape.as_mut() {
                    if let Some(ha) = get_attr(e, b"horzAlign") {
                        sh.alignment = BlockAlign::from_hwpx(&ha);
                    }
                }
            }
            b"lineShape" if self.in_shape.is_some() => {
                if let Some(sh) = self.in_shape.as_mut() {
                    if let Some(col) = parse_optional_color(e, b"color", header.bgr_colors) {
                        sh.stroke_color = col;
                    }
                }
            }
            b"winBrush" if self.in_shape.is_some() => {
                if let Some(sh) = self.in_shape.as_mut() {
                    if let Some(col) = parse_optional_color(e, b"faceColor", header.bgr_colors) {
                        sh.fill_color = col;
                    }
                }
            }
            b"sz" if self.in_pic => {
                if let Some(w) = parse_attr(e, b"width") {
                    self.pic_width_mm = Some(hwpunit_to_mm(w));
                }
            }
            b"pos" if self.in_pic => {
                if let Some(ha) = get_attr(e, b"horzAlign") {
                    self.pic_align = Some(BlockAlign::from_hwpx(&ha));
                }
            }
            b"sz" if self.table_depth == 1 && self.cur_cell.is_none() => {
                if let Some(w) = parse_attr(e, b"width") {
                    self.cur_tbl_width_mm = Some(hwpunit_to_mm(w));
                }
                if let Some(h) = parse_attr(e, b"height") {
                    self.cur_tbl_height_mm = Some(hwpunit_to_mm(h));
                }
            }
            b"pos" if self.table_depth == 1 && self.cur_cell.is_none() => {
                if let Some(ha) = get_attr(e, b"horzAlign") {
                    self.cur_tbl_pos_align = Some(BlockAlign::from_hwpx(&ha));
                }
            }
            b"cellAddr" if self.table_depth == 1 => {
                if let (Some(col), Some(row)) = (parse_attr(e, b"colAddr"), parse_attr(e, b"rowAddr")) {
                    self.cur_cell_addr = Some((row, col));
                }
            }
            b"cellSpan" if self.table_depth == 1 => {
                if let Some(cell) = self.cur_cell.as_mut() {
                    if let Some(cs) = parse_attr::<u32>(e, b"colSpan") {
                        cell.col_span = cs.max(1);
                    }
                    if let Some(rs) = parse_attr::<u32>(e, b"rowSpan") {
                        cell.row_span = rs.max(1);
                    }
                }
            }
            b"cellSz" if self.table_depth == 1 => {
                if let Some(w) = parse_attr(e, b"width") {
                    self.cur_cell_width_hu = Some(w);
                }
            }
            _ => {}
        }
    }

    pub(super) fn begin_top_paragraph(&mut self, e: &BytesStart<'_>, header: &ParsedHeader) {
        self.in_top_p = true;
        self.cur_para_has_object = false;
        self.pending_image_idx = None;
        if get_attr(e, b"pageBreak").as_deref() == Some("1") {
            self.blocks.push(Block::PageBreak);
        } else if get_attr(e, b"columnBreak").as_deref() == Some("1") {
            self.blocks.push(Block::ColumnBreak);
        }
        let para_pr_id = parse_attr(e, b"paraPrIDRef").unwrap_or(0);
        let style_id = parse_attr(e, b"styleIDRef").unwrap_or(0);
        let (border_color, bg_color) = header
            .para_border_fills
            .get(&para_pr_id)
            .and_then(|bf| header.border_fills.get(bf))
            .cloned()
            .unwrap_or((None, None));
        self.cur_para = Paragraph {
            heading: header
                .style_headings
                .get(&style_id)
                .copied()
                .unwrap_or_else(|| HeadingLevel::from_style_id(style_id)),
            alignment: header
                .para_alignments
                .get(&para_pr_id)
                .copied()
                .unwrap_or(Alignment::Justify),
            list_kind: header
                .para_list_kinds
                .get(&para_pr_id)
                .copied()
                .unwrap_or(ListKind::None),
            line_spacing_pct: header
                .para_line_spacings
                .get(&para_pr_id)
                .copied()
                .unwrap_or(160),
            line_spacing_kind: header
                .para_ls_kinds
                .get(&para_pr_id)
                .copied()
                .unwrap_or(LineSpacingKind::Percent),
            indent_level: header.para_indent_levels.get(&para_pr_id).copied().unwrap_or(0),
            left_indent_pt: header.para_left_indents_pt.get(&para_pr_id).copied().unwrap_or(0.0),
            first_line_indent_pt: header.para_first_indents.get(&para_pr_id).copied().unwrap_or(0.0),
            right_indent_pt: header.para_right_indents.get(&para_pr_id).copied().unwrap_or(0.0),
            space_before_pt: header.para_space_before.get(&para_pr_id).copied().unwrap_or(0.0),
            space_after_pt: header.para_space_after.get(&para_pr_id).copied().unwrap_or(4.0),
            use_line_grid: header.para_use_grid.get(&para_pr_id).copied().unwrap_or(true),
            break_hangul_word: header.para_break_hangul.get(&para_pr_id).copied().unwrap_or(false),
            break_latin_word: header.para_break_latin.get(&para_pr_id).copied().unwrap_or(true),
            widow_orphan: header.para_widow_orphan.get(&para_pr_id).copied().unwrap_or(false),
            keep_with_next: header.para_keep_with_next.get(&para_pr_id).copied().unwrap_or(false),
            keep_lines: header.para_keep_lines.get(&para_pr_id).copied().unwrap_or(false),
            page_break_before: header
                .para_page_break_before
                .get(&para_pr_id)
                .copied()
                .unwrap_or(false),
            tab_stops: header
                .para_tab_refs
                .get(&para_pr_id)
                .and_then(|tid| header.tab_defs.get(tid))
                .cloned()
                .unwrap_or_default(),
            border_color,
            bg_color,
            ..Paragraph::new_text("")
        };
        self.cur_para.runs.clear();
    }

    pub(super) fn begin_table_cell(&mut self, e: &BytesStart<'_>, header: &ParsedHeader) {
        if let Some(tc_name) = get_attr(e, b"name") {
            if tc_name == "yachae-textbox" {
                self.cur_tbl_special = SpecialTblKind::TextBox {
                    border_color: HANCOM_BLUE_ACCENT.to_string(),
                    fill_color: TEXTBOX_DEFAULT_FILL.to_string(),
                };
            } else if let Some(rest) = tc_name.strip_prefix("yachae-textbox:") {
                let (bc, fc) = rest
                    .split_once(':')
                    .map(|(a, b)| (a.to_string(), b.to_string()))
                    .unwrap_or_else(|| {
                        (HANCOM_BLUE_ACCENT.to_string(), TEXTBOX_DEFAULT_FILL.to_string())
                    });
                self.cur_tbl_special = SpecialTblKind::TextBox {
                    border_color: bc,
                    fill_color: fc,
                };
            } else if let Some(rest) = tc_name.strip_prefix("yachae-shape:") {
                let parts: Vec<&str> = rest.split(':').collect();
                let kind = parts
                    .first()
                    .map(|s| ShapeKind::from_tag(s))
                    .unwrap_or(ShapeKind::Rectangle);
                let fill_color = parts
                    .get(1)
                    .copied()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(HANCOM_BLUE_TINT)
                    .to_string();
                let stroke_color = parts
                    .get(2)
                    .copied()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(HANCOM_BLUE_ACCENT)
                    .to_string();
                let width_mm = parts
                    .get(3)
                    .and_then(|s| s.parse::<f32>().ok())
                    .or(self.cur_tbl_width_mm)
                    .unwrap_or(90.0);
                let height_mm = parts
                    .get(4)
                    .and_then(|s| s.parse::<f32>().ok())
                    .or(self.cur_tbl_height_mm)
                    .unwrap_or(28.0);
                self.cur_tbl_special = SpecialTblKind::Shape {
                    kind,
                    fill_color,
                    stroke_color,
                    width_mm,
                    height_mm,
                };
            }
        }
        let is_header = get_attr(e, b"header")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let bf_id = parse_attr::<usize>(e, b"borderFillIDRef");
        if is_header && self.cur_tbl_style_preset.is_none() {
            self.cur_tbl_style_preset = match bf_id {
                Some(3) => Some(TableStylePreset::HancomBlue),
                Some(4) => Some(TableStylePreset::YachaeGreen),
                Some(5) => Some(TableStylePreset::Classic),
                _ => None,
            };
        }
        let (border_color, bg_color) = bf_id
            .filter(|&id| id >= 7)
            .and_then(|id| header.border_fills.get(&id))
            .cloned()
            .unwrap_or((None, None));
        self.cur_cell = Some(new_cell_with_header(is_header, bg_color, border_color));
        self.cur_cell_addr = None;
        self.cur_cell_width_hu = None;
        self.cell_para_count = 0;
        self.cell_run_style = None;
    }

    pub(super) fn finish_table(&mut self) {
        if self.table_depth == 1 {
            let raw_rows = std::mem::take(&mut self.cur_tbl_rows);
            let tbl_style = self
                .cur_tbl_style_preset
                .take()
                .unwrap_or(TableStylePreset::HancomBlue);
            self.flush_para_runs_if_nonempty();
            match std::mem::replace(&mut self.cur_tbl_special, SpecialTblKind::Normal) {
                SpecialTblKind::TextBox {
                    border_color,
                    fill_color,
                } => {
                    let first_cell = raw_rows.first().and_then(|r| r.first()).map(|(_, _, c)| c);
                    let alignment = first_cell.map(|c| c.alignment).unwrap_or(self.cur_para.alignment);
                    let raw = first_cell.map(|c| c.text.clone()).unwrap_or_default();
                    let (title, body) = raw
                        .split_once('\n')
                        .map(|(a, b)| (a.to_string(), b.to_string()))
                        .unwrap_or_else(|| ("글상자".to_string(), raw));
                    self.blocks.push(Block::TextBox(TextBoxBlock {
                        title,
                        text: body,
                        border_color,
                        fill_color,
                        alignment,
                        ..TextBoxBlock::default()
                    }));
                }
                SpecialTblKind::Shape {
                    kind,
                    fill_color,
                    stroke_color,
                    width_mm,
                    height_mm,
                } => {
                    let first_cell = raw_rows.first().and_then(|r| r.first()).map(|(_, _, c)| c);
                    let text = first_cell.map(|c| c.text.clone()).unwrap_or_default();
                    let text_alignment = first_cell
                        .map(|c| c.alignment)
                        .unwrap_or(Alignment::Center);
                    let alignment = self.cur_tbl_pos_align.unwrap_or_else(|| {
                        BlockAlign::from_alignment(self.cur_para.alignment)
                    });
                    self.blocks.push(Block::Shape(ShapeBlock {
                        kind,
                        text,
                        width_mm,
                        height_mm,
                        fill_color,
                        stroke_color,
                        alignment,
                        text_alignment,
                        wrap_mode: ObjectWrap::TopAndBottom,
                        text_style: CharStyle {
                            font_size_pt: 11.0,
                            ..CharStyle::default()
                        },
                    }));
                }
                SpecialTblKind::Normal => {
                    let tbl = build_table_grid(
                        self.cur_tbl_row_cnt,
                        self.cur_tbl_col_cnt,
                        tbl_style,
                        raw_rows,
                    );
                    if !tbl.rows.is_empty() {
                        self.blocks.push(Block::Table(tbl));
                    }
                }
            }
        }
        self.table_depth = self.table_depth.saturating_sub(1);
    }

    pub(super) fn push_img_from_attrs(
        &mut self,
        e: &BytesStart<'_>,
        bin_bytes: &HashMap<String, (String, String, Vec<u8>)>,
    ) {
        let Some(bin_id) = get_attr(e, b"binaryItemIDRef") else {
            return;
        };
        let Some((filename, mime, data)) = bin_bytes.get(&bin_id) else {
            return;
        };
        self.cur_para_has_object = true;
        let alignment = self
            .pic_align
            .unwrap_or_else(|| BlockAlign::from_alignment(self.cur_para.alignment));
        let width_mm = self.pic_width_mm.unwrap_or(100.0);
        self.blocks.push(Block::Image(ImageBlock {
            id: bin_id,
            filename: filename.clone(),
            mime_type: mime.clone(),
            width_mm,
            caption: String::new(),
            bytes: data.clone(),
            alignment,
            wrap_mode: self.pic_wrap,
        }));
        self.pending_image_idx = Some(self.blocks.len() - 1);
    }
}
