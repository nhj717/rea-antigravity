use std::collections::HashMap;

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::config::palette::{HANCOM_BLUE_ACCENT, HANCOM_BLUE_TINT};
use crate::error::Result;
use crate::model::{
    Alignment, Block, BlockAlign, CharStyle, GutterSide, ObjectWrap, PageSettings, Run, ShapeBlock,
    ShapeKind,
};

use super::section_state::{SectionState, SpecialTblKind};
use super::xml_utils::{get_attr, local_name, parse_attr, ParsedHeader};

pub(super) fn parse_section_xml(
    xml: &str,
    header: &ParsedHeader,
    bin_bytes: &HashMap<String, (String, String, Vec<u8>)>,
) -> Result<(Option<PageSettings>, Vec<Block>)> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut st = SectionState::new();
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(ref e) => {
                let qname = e.name();
                let name = local_name(qname.as_ref());
                match name {
                    b"header" => st.in_header_ctrl = true,
                    b"footer" => st.in_footer_ctrl = true,
                    b"footNote" => st.in_footnote_ctrl = true,
                    b"fieldBegin" => {
                        let ftype = get_attr(e, b"type").unwrap_or_default();
                        let fname = get_attr(e, b"name").unwrap_or_default();
                        if ftype.eq_ignore_ascii_case("HYPERLINK") {
                            st.in_field_hyperlink = true;
                            if !fname.is_empty() && st.in_top_p && st.table_depth == 0 {
                                st.cur_para.hyperlink_label = Some(fname);
                            }
                        } else if fname == "yachae-memo" {
                            st.in_field_memo = true;
                        }
                    }
                    b"stringParam" if st.in_field_hyperlink || st.in_field_memo => {
                        st.in_string_param = get_attr(e, b"name");
                        st.cur_param_text.clear();
                    }
                    b"pagePr" => {
                        let mut p = st.page_settings.unwrap_or_else(PageSettings::a4);
                        if let Some(w) = parse_attr(e, b"width") {
                            p.width_mm = crate::model::hwpunit_to_mm(w);
                        }
                        if let Some(h) = parse_attr(e, b"height") {
                            p.height_mm = crate::model::hwpunit_to_mm(h);
                        }
                        if let Some(ls) = get_attr(e, b"landscape") {
                            p.landscape = ls.eq_ignore_ascii_case("NARROWLY");
                        }
                        if let Some(gt) = get_attr(e, b"gutterType") {
                            p.gutter_side = GutterSide::from_hwpx(&gt);
                        }
                        st.page_settings = Some(p);
                    }
                    b"p" if st.table_depth == 0
                        && !st.in_header_ctrl
                        && !st.in_footer_ctrl
                        && !st.in_footnote_ctrl
                        && !st.in_shape_drawtext =>
                    {
                        st.begin_top_paragraph(e, header);
                    }
                    b"p" if st.in_shape_drawtext => {
                        if let Some(sh) = st.in_shape.as_mut() {
                            if st.shape_para_count == 0 {
                                if let Some(pid) = parse_attr(e, b"paraPrIDRef") {
                                    if let Some(&align) = header.para_alignments.get(&pid) {
                                        sh.text_alignment = align;
                                    }
                                }
                            } else if !sh.text.is_empty() {
                                sh.text.push('\n');
                            }
                            st.shape_para_count += 1;
                        }
                    }
                    b"p" if st.table_depth == 1 => {
                        let is_textbox = matches!(st.cur_tbl_special, SpecialTblKind::TextBox { .. });
                        if let Some(cell) = st.cur_cell.as_mut() {
                            if st.cell_para_count == 0 {
                                if let Some(pid) = parse_attr(e, b"paraPrIDRef") {
                                    if let Some(&align) = header.para_alignments.get(&pid) {
                                        cell.alignment = align;
                                    }
                                }
                            }
                            if st.cell_para_count > 0 && (!cell.text.is_empty() || is_textbox) {
                                cell.text.push('\n');
                            }
                            st.cell_para_count += 1;
                        }
                    }
                    b"rect" | b"ellipse" | b"polygon" if st.table_depth == 0 => {
                        st.cur_para_has_object = true;
                        let kind = get_attr(e, b"name")
                            .and_then(|n| n.strip_prefix("yachae-shape:").map(ShapeKind::from_tag))
                            .unwrap_or_else(|| {
                                if name == b"ellipse" {
                                    ShapeKind::Ellipse
                                } else if name == b"rect" && parse_attr::<u32>(e, b"ratio").unwrap_or(0) > 0 {
                                    ShapeKind::RoundedRect
                                } else {
                                    ShapeKind::Rectangle
                                }
                            });
                        let wrap_mode = get_attr(e, b"textWrap")
                            .map(|w| ObjectWrap::from_hwpx(&w))
                            .unwrap_or(ObjectWrap::TopAndBottom);
                        st.in_shape = Some(ShapeBlock {
                            kind,
                            text: String::new(),
                            width_mm: 90.0,
                            height_mm: 28.0,
                            fill_color: HANCOM_BLUE_TINT.to_string(),
                            stroke_color: HANCOM_BLUE_ACCENT.to_string(),
                            alignment: BlockAlign::from_alignment(st.cur_para.alignment),
                            text_alignment: Alignment::Center,
                            wrap_mode,
                            text_style: CharStyle {
                                font_size_pt: 11.0,
                                ..CharStyle::default()
                            },
                        });
                        st.in_shape_drawtext = false;
                        st.shape_para_count = 0;
                    }
                    b"line" if st.table_depth == 0 && st.in_shape.is_none() => {
                        st.cur_para_has_object = true;
                        st.in_line = true;
                    }
                    b"drawText" if st.in_shape.is_some() => {
                        st.in_shape_drawtext = true;
                        st.shape_para_count = 0;
                    }
                    b"pic" => {
                        st.in_pic = true;
                        st.pic_width_mm = None;
                        st.pic_align = None;
                        st.pic_wrap = get_attr(e, b"textWrap")
                            .map(|w| ObjectWrap::from_hwpx(&w))
                            .unwrap_or(ObjectWrap::TopAndBottom);
                    }
                    b"run" => {
                        let char_pr_id = parse_attr(e, b"charPrIDRef").unwrap_or(0);
                        let style = header.char_styles.get(&char_pr_id).cloned().unwrap_or_default();
                        if st.table_depth == 0 {
                            if st.in_shape_drawtext {
                                if let Some(sh) = st.in_shape.as_mut() {
                                    sh.text_style = style.clone();
                                }
                            }
                            st.cur_run_style = style;
                        } else if st.table_depth == 1 {
                            st.cell_run_style = Some(style);
                        }
                    }
                    b"tbl" => {
                        st.table_depth += 1;
                        if st.table_depth == 1 {
                            st.cur_para_has_object = true;
                            st.cur_tbl_special = SpecialTblKind::Normal;
                            st.cur_tbl_style_preset = None;
                            st.cur_tbl_width_mm = None;
                            st.cur_tbl_height_mm = None;
                            st.cur_tbl_pos_align = None;
                            st.cur_tbl_row_cnt = parse_attr(e, b"rowCnt").unwrap_or(0);
                            st.cur_tbl_col_cnt = parse_attr(e, b"colCnt").unwrap_or(0);
                            st.cur_tbl_rows.clear();
                            st.cur_row_cells = None;
                            st.cur_cell = None;
                            st.cur_cell_addr = None;
                            st.cur_cell_width_hu = None;
                        }
                    }
                    b"tr" if st.table_depth == 1 => st.cur_row_cells = Some(Vec::new()),
                    b"tc" if st.table_depth == 1 => st.begin_table_cell(e, header),
                    b"t" => {
                        st.in_text = true;
                        st.cur_text.clear();
                    }
                    _ => st.handle_shared_tag(name, e, header),
                }
            }
            Event::Empty(ref e) => {
                let qname = e.name();
                let name = local_name(qname.as_ref());
                match name {
                    b"line" if st.table_depth == 0 && st.in_shape.is_none() => {
                        st.cur_para_has_object = true;
                        st.flush_para_runs_if_nonempty();
                        st.blocks.push(Block::HorizontalRule);
                    }
                    b"img" => st.push_img_from_attrs(e, bin_bytes),
                    b"lineBreak" if st.in_text => st.cur_text.push('\n'),
                    b"tab" if st.in_text => st.cur_text.push('\t'),
                    b"fwSpace" | b"nbSpace" if st.in_text => st.cur_text.push(' '),
                    _ => st.handle_shared_tag(name, e, header),
                }
            }
            Event::Text(e) => {
                if st.in_text {
                    if let Ok(t) = e.unescape() {
                        st.cur_text.push_str(&t);
                    }
                } else if st.in_string_param.is_some() {
                    if let Ok(t) = e.unescape() {
                        st.cur_param_text.push_str(&t);
                    }
                }
            }
            Event::End(ref e) => {
                let qname = e.name();
                match local_name(qname.as_ref()) {
                    b"header" => st.in_header_ctrl = false,
                    b"footer" => st.in_footer_ctrl = false,
                    b"footNote" => st.in_footnote_ctrl = false,
                    b"fieldBegin" => {
                        st.in_field_hyperlink = false;
                        st.in_field_memo = false;
                        st.in_string_param = None;
                    }
                    b"stringParam" => {
                        if let Some(pname) = st.in_string_param.take() {
                            let val = std::mem::take(&mut st.cur_param_text);
                            if !val.is_empty() && st.in_top_p && st.table_depth == 0 {
                                if st.in_field_hyperlink
                                    && (pname.eq_ignore_ascii_case("Path")
                                        || pname.eq_ignore_ascii_case("Command"))
                                {
                                    let cleaned = val
                                        .split(';')
                                        .next()
                                        .unwrap_or(&val)
                                        .replace("\\:", ":")
                                        .trim()
                                        .to_string();
                                    if !cleaned.is_empty() {
                                        st.cur_para.hyperlink = Some(cleaned);
                                    }
                                } else if st.in_field_memo && pname.eq_ignore_ascii_case("Memo") {
                                    st.cur_para.memo = Some(val);
                                }
                            }
                        }
                    }
                    b"pic" => st.in_pic = false,
                    b"drawText" => st.in_shape_drawtext = false,
                    b"rect" | b"ellipse" | b"polygon" if st.table_depth == 0 => {
                        st.in_shape_drawtext = false;
                        if let Some(sh) = st.in_shape.take() {
                            st.flush_para_runs_if_nonempty();
                            st.blocks.push(Block::Shape(sh));
                        }
                    }
                    b"line" if st.in_line => {
                        st.in_line = false;
                        st.flush_para_runs_if_nonempty();
                        st.blocks.push(Block::HorizontalRule);
                    }
                    b"t" => finish_text_run(&mut st),
                    b"tc" if st.table_depth == 1 => {
                        if let (Some(row_cells), Some(cell)) =
                            (st.cur_row_cells.as_mut(), st.cur_cell.take())
                        {
                            row_cells.push((
                                st.cur_cell_addr.take(),
                                st.cur_cell_width_hu.take(),
                                cell,
                            ));
                        }
                    }
                    b"tr" if st.table_depth == 1 => {
                        if let Some(row_cells) = st.cur_row_cells.take() {
                            st.cur_tbl_rows.push(row_cells);
                        }
                    }
                    b"tbl" => st.finish_table(),
                    b"p" if st.table_depth == 0
                        && st.in_top_p
                        && !st.in_header_ctrl
                        && !st.in_footer_ctrl
                        && !st.in_footnote_ctrl
                        && !st.in_shape_drawtext =>
                    {
                        st.in_top_p = false;
                        if let Some(img_idx) = st.pending_image_idx.take() {
                            if !st.cur_para.runs.is_empty() {
                                let cap = st.cur_para.plain_text();
                                if let Some(Block::Image(img)) = st.blocks.get_mut(img_idx) {
                                    img.caption = cap;
                                }
                                st.cur_para.runs.clear();
                            }
                        } else if !st.cur_para_has_object || !st.cur_para.runs.is_empty() {
                            if st.cur_para.runs.is_empty() {
                                st.cur_para.runs.push(Run {
                                    text: String::new(),
                                    style: st.cur_run_style.clone(),
                                });
                            }
                            st.blocks.push(Block::Paragraph(st.cur_para.clone()));
                        }
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    Ok((st.page_settings, st.blocks))
}

fn finish_text_run(st: &mut SectionState) {
    st.in_text = false;
    if st.in_header_ctrl {
        let p = st.page_settings.get_or_insert_with(PageSettings::a4);
        p.header_text.push_str(&st.cur_text);
        st.cur_text.clear();
    } else if st.in_footer_ctrl {
        let p = st.page_settings.get_or_insert_with(PageSettings::a4);
        p.footer_text.push_str(&st.cur_text);
        st.cur_text.clear();
    } else if st.in_footnote_ctrl && st.in_top_p && st.table_depth == 0 {
        if !st.cur_text.is_empty() {
            let entry = st.cur_para.footnote.get_or_insert_with(String::new);
            if !entry.is_empty() {
                entry.push('\n');
            }
            entry.push_str(&st.cur_text);
        }
        st.cur_text.clear();
    } else if st.in_shape_drawtext {
        if let Some(sh) = st.in_shape.as_mut() {
            sh.text.push_str(&st.cur_text);
        }
        st.cur_text.clear();
    } else if st.table_depth == 0 && st.in_top_p {
        if !st.cur_text.is_empty() {
            st.cur_para.runs.push(Run {
                text: std::mem::take(&mut st.cur_text),
                style: st.cur_run_style.clone(),
            });
        }
    } else if st.table_depth == 1 {
        if let Some(cell) = st.cur_cell.as_mut() {
            cell.text.push_str(&st.cur_text);
            if let Some(cs) = st.cell_run_style.as_ref() {
                let was_bold = cell.bold;
                cell.apply_char_style(cs);
                if was_bold {
                    cell.bold = true;
                }
            }
        }
        st.cur_text.clear();
    }
}
