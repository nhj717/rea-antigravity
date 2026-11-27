use std::collections::HashMap;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use crate::config::palette::BLACK;
use crate::error::Result;
use crate::model::{hwpunit_to_pt, CharStyle};

use super::header_tags::apply_header_child_tag;
use super::xml_utils::{
    get_attr, local_name, normalize_owpml_color, parse_attr, parse_shade_color, ParsedHeader,
};

fn build_char_style_from_attrs(e: &BytesStart<'_>, bgr_colors: bool) -> (usize, CharStyle) {
    let id = parse_attr(e, b"id").unwrap_or(0);
    let height = parse_attr::<u32>(e, b"height").unwrap_or(1050);
    let color = get_attr(e, b"textColor")
        .map(|c| normalize_owpml_color(&c, bgr_colors))
        .unwrap_or_else(|| BLACK.to_string());
    let shade = parse_shade_color(e, bgr_colors);
    let style = CharStyle {
        font_size_pt: hwpunit_to_pt(height),
        text_color: color,
        highlight_color: shade,
        ..CharStyle::default()
    };
    (id, style)
}

pub(super) fn parse_header_xml(xml: &str, bgr_colors: bool) -> Result<ParsedHeader> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut header = ParsedHeader {
        bgr_colors,
        ..ParsedHeader::default()
    };
    let mut hangul_fonts: HashMap<usize, String> = HashMap::new();
    let mut latin_fonts: HashMap<usize, String> = HashMap::new();
    let mut font_scope = String::new();
    let mut cur_char_id: Option<usize> = None;
    let mut cur_char_bf: Option<usize> = None;
    let mut cur_char_style = CharStyle::default();
    let mut cur_para_id: Option<usize> = None;
    let mut in_hwpunitchar_case = false;
    let mut cur_bf_id: Option<usize> = None;
    let mut cur_bf_border: Option<String> = None;
    let mut cur_bf_fill: Option<String> = None;
    let mut cur_tab_id: Option<usize> = None;

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(ref e) => {
                let qname = e.name();
                let name = local_name(qname.as_ref());
                match name {
                    b"fontface" => {
                        font_scope = get_attr(e, b"lang").unwrap_or_default().to_ascii_uppercase();
                    }
                    b"borderFill" => {
                        cur_bf_id = parse_attr(e, b"id");
                        cur_bf_border = None;
                        cur_bf_fill = None;
                    }
                    b"tabPr" => cur_tab_id = parse_attr(e, b"id"),
                    b"charPr" => {
                        let (id, style) = build_char_style_from_attrs(e, bgr_colors);
                        cur_char_bf = parse_attr(e, b"borderFillIDRef");
                        cur_char_id = Some(id);
                        cur_char_style = style;
                    }
                    b"paraPr" => {
                        let pid = parse_attr(e, b"id");
                        cur_para_id = pid;
                        if let (Some(pid), Some(tid)) = (pid, parse_attr::<usize>(e, b"tabPrIDRef")) {
                            if tid > 0 {
                                header.para_tab_refs.insert(pid, tid);
                            }
                        }
                        if let (Some(pid), Some(sg)) = (pid, get_attr(e, b"snapToGrid")) {
                            header.para_use_grid.insert(pid, sg != "0");
                        }
                    }
                    b"case" => {
                        if get_attr(e, b"required-namespace")
                            .map(|ns| ns.contains("HwpUnitChar"))
                            .unwrap_or(false)
                        {
                            in_hwpunitchar_case = true;
                        }
                    }
                    _ => apply_header_child_tag(
                        name, e, &mut header, &mut hangul_fonts, &mut latin_fonts, &font_scope,
                        cur_char_id, &mut cur_char_style, cur_para_id, in_hwpunitchar_case,
                        cur_bf_id, &mut cur_bf_border, &mut cur_bf_fill, cur_tab_id, bgr_colors,
                    ),
                }
            }
            Event::Empty(ref e) => {
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if name == b"charPr" {
                    let (id, style) = build_char_style_from_attrs(e, bgr_colors);
                    header.char_styles.insert(id, style);
                } else {
                    apply_header_child_tag(
                        name, e, &mut header, &mut hangul_fonts, &mut latin_fonts, &font_scope,
                        cur_char_id, &mut cur_char_style, cur_para_id, in_hwpunitchar_case,
                        cur_bf_id, &mut cur_bf_border, &mut cur_bf_fill, cur_tab_id, bgr_colors,
                    );
                }
            }
            Event::End(ref e) => {
                let qname = e.name();
                match local_name(qname.as_ref()) {
                    b"fontface" => font_scope.clear(),
                    b"borderFill" => {
                        if let Some(id) = cur_bf_id.take() {
                            header.border_fills.insert(id, (cur_bf_border.take(), cur_bf_fill.take()));
                        }
                    }
                    b"tabPr" => cur_tab_id = None,
                    b"charPr" => {
                        if let Some(id) = cur_char_id.take() {
                            if let Some(bf) = cur_char_bf.take().filter(|&b| b >= 7) {
                                if let Some((bc, _)) = header.border_fills.get(&bf) {
                                    cur_char_style.border_color = bc.clone();
                                }
                            }
                            header.char_styles.insert(id, cur_char_style.clone());
                        }
                    }
                    b"paraPr" => cur_para_id = None,
                    b"case" => in_hwpunitchar_case = false,
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    Ok(header)
}
