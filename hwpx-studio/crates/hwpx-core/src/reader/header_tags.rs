use std::collections::HashMap;

use quick_xml::events::BytesStart;

use crate::model::{
    hwpunit_to_pt, hwpunit_to_pt_signed, Alignment, CharStyle, HeadingLevel, LineSpacingKind,
    ListKind, TabAlign, TabLeader, TabStop,
};

use super::xml_utils::{get_attr, parse_attr, parse_optional_color, ParsedHeader};

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_header_child_tag(
    name: &[u8],
    e: &BytesStart<'_>,
    header: &mut ParsedHeader,
    hangul_fonts: &mut HashMap<usize, String>,
    latin_fonts: &mut HashMap<usize, String>,
    font_scope: &str,
    cur_char_id: Option<usize>,
    cur_char_style: &mut CharStyle,
    cur_para_id: Option<usize>,
    in_hwpunitchar_case: bool,
    cur_bf_id: Option<usize>,
    cur_bf_border: &mut Option<String>,
    cur_bf_fill: &mut Option<String>,
    cur_tab_id: Option<usize>,
    bgr_colors: bool,
) {
    match name {
        b"leftBorder" if cur_bf_id.is_some() => {
            let is_none = get_attr(e, b"type")
                .map(|t| t.eq_ignore_ascii_case("NONE"))
                .unwrap_or(false);
            if !is_none {
                if let Some(col) = parse_optional_color(e, b"color", bgr_colors) {
                    *cur_bf_border = Some(col);
                }
            }
        }
        b"winBrush" if cur_bf_id.is_some() => {
            if let Some(col) = parse_optional_color(e, b"faceColor", bgr_colors) {
                *cur_bf_fill = Some(col);
            }
        }
        b"font" if font_scope == "HANGUL" || font_scope == "LATIN" => {
            if let (Some(fid), Some(face)) = (parse_attr(e, b"id"), get_attr(e, b"face")) {
                if font_scope == "HANGUL" {
                    hangul_fonts.insert(fid, face);
                } else {
                    latin_fonts.insert(fid, face);
                }
            }
        }
        b"fontRef" if cur_char_id.is_some() => {
            if let Some(fid) = parse_attr(e, b"hangul") {
                if let Some(fname) = hangul_fonts.get(&fid) {
                    cur_char_style.font_name = fname.clone();
                }
            }
            if let Some(lfid) = parse_attr(e, b"latin") {
                if let Some(lfname) = latin_fonts.get(&lfid).or_else(|| hangul_fonts.get(&lfid)) {
                    if lfname != &cur_char_style.font_name {
                        cur_char_style.latin_font_name = Some(lfname.clone());
                    }
                }
            }
        }
        b"ratio" if cur_char_id.is_some() => {
            if let Some(r) = parse_attr::<u16>(e, b"hangul") {
                cur_char_style.char_ratio = r.clamp(50, 200);
            }
        }
        b"spacing" if cur_char_id.is_some() => {
            if let Some(sp) = parse_attr::<i16>(e, b"hangul") {
                cur_char_style.char_spacing = sp.clamp(-50, 50);
            }
        }
        b"relSz" if cur_char_id.is_some() => {
            if let Some(rs) = parse_attr::<u16>(e, b"hangul") {
                cur_char_style.rel_size_pct = rs.clamp(10, 250);
            }
        }
        b"offset" if cur_char_id.is_some() => {
            if let Some(of) = parse_attr::<i16>(e, b"hangul") {
                cur_char_style.offset_pct = of.clamp(-100, 100);
            }
        }
        b"bold" if cur_char_id.is_some() => cur_char_style.bold = true,
        b"italic" if cur_char_id.is_some() => cur_char_style.italic = true,
        b"emboss" if cur_char_id.is_some() => cur_char_style.emboss = true,
        b"engraver" if cur_char_id.is_some() => cur_char_style.engrave = true,
        b"suplerscript" | b"superscript" if cur_char_id.is_some() => {
            cur_char_style.superscript = true;
        }
        b"subscript" if cur_char_id.is_some() => cur_char_style.subscript = true,
        b"outline" if cur_char_id.is_some() => {
            if get_attr(e, b"type")
                .map(|t| !t.eq_ignore_ascii_case("NONE"))
                .unwrap_or(false)
            {
                cur_char_style.outline = true;
            }
        }
        b"shadow" if cur_char_id.is_some() => {
            if get_attr(e, b"type")
                .map(|t| !t.eq_ignore_ascii_case("NONE"))
                .unwrap_or(false)
            {
                cur_char_style.shadow = true;
            }
        }
        b"underline" if cur_char_id.is_some() => {
            let is_none = get_attr(e, b"type")
                .map(|t| t.eq_ignore_ascii_case("NONE"))
                .unwrap_or(false);
            if !is_none {
                cur_char_style.underline = true;
            }
        }
        b"strikeout" if cur_char_id.is_some() => {
            let shape_none = get_attr(e, b"shape")
                .map(|s| s.eq_ignore_ascii_case("NONE"))
                .unwrap_or(false);
            let type_none = get_attr(e, b"type")
                .map(|t| t.eq_ignore_ascii_case("NONE"))
                .unwrap_or(false);
            if !shape_none && !type_none {
                cur_char_style.strikethrough = true;
            }
        }
        b"tabItem" if cur_tab_id.is_some() => {
            if let (Some(tid), Some(pos_hu)) = (cur_tab_id, parse_attr(e, b"pos")) {
                let align = get_attr(e, b"type")
                    .map(|s| TabAlign::from_hwpx(&s))
                    .unwrap_or(TabAlign::Left);
                let leader = get_attr(e, b"leader")
                    .map(|s| TabLeader::from_hwpx(&s))
                    .unwrap_or(TabLeader::None);
                header.tab_defs.entry(tid).or_default().push(TabStop {
                    pos_pt: hwpunit_to_pt(pos_hu),
                    align,
                    leader,
                });
            }
        }
        b"align" if cur_para_id.is_some() => {
            if let (Some(pid), Some(h)) = (cur_para_id, get_attr(e, b"horizontal")) {
                header.para_alignments.insert(pid, Alignment::from_hwpx(&h));
            }
        }
        b"heading" if cur_para_id.is_some() => {
            if let Some(pid) = cur_para_id {
                let htype = get_attr(e, b"type").unwrap_or_default();
                let id_ref = parse_attr(e, b"idRef").unwrap_or(0);
                let lk = match htype.to_ascii_uppercase().as_str() {
                    "BULLET" => ListKind::Bullet,
                    "NUMBER" => match id_ref {
                        2 => ListKind::KoreanGanada,
                        3 => ListKind::Circled,
                        _ => ListKind::Numbered,
                    },
                    _ => ListKind::None,
                };
                header.para_list_kinds.insert(pid, lk);
            }
        }
        b"breakSetting" if cur_para_id.is_some() => {
            if let Some(pid) = cur_para_id {
                if let Some(bl) = get_attr(e, b"breakLatinWord") {
                    header
                        .para_break_latin
                        .insert(pid, !bl.eq_ignore_ascii_case("BREAK_WORD"));
                }
                if let Some(bn) = get_attr(e, b"breakNonLatinWord") {
                    header
                        .para_break_hangul
                        .insert(pid, bn.eq_ignore_ascii_case("KEEP_WORD"));
                }
                if get_attr(e, b"widowOrphan").as_deref() == Some("1") {
                    header.para_widow_orphan.insert(pid, true);
                }
                if get_attr(e, b"keepWithNext").as_deref() == Some("1") {
                    header.para_keep_with_next.insert(pid, true);
                }
                if get_attr(e, b"keepLines").as_deref() == Some("1") {
                    header.para_keep_lines.insert(pid, true);
                }
                if get_attr(e, b"pageBreakBefore").as_deref() == Some("1") {
                    header.para_page_break_before.insert(pid, true);
                }
            }
        }
        b"lineSpacing" if cur_para_id.is_some() && !in_hwpunitchar_case => {
            if let (Some(pid), Some(v)) = (cur_para_id, parse_attr(e, b"value")) {
                header.para_line_spacings.insert(pid, v);
                if let Some(tp) = get_attr(e, b"type") {
                    header.para_ls_kinds.insert(pid, LineSpacingKind::from_hwpx(&tp));
                }
            }
        }
        b"intent" if cur_para_id.is_some() && !in_hwpunitchar_case => {
            if let (Some(pid), Some(v)) = (cur_para_id, parse_attr(e, b"value")) {
                header.para_first_indents.insert(pid, hwpunit_to_pt_signed(v));
            }
        }
        b"left" if cur_para_id.is_some() && !in_hwpunitchar_case => {
            if let (Some(pid), Some(v)) = (cur_para_id, parse_attr(e, b"value")) {
                header.para_left_indents_pt.insert(pid, hwpunit_to_pt(v));
                header.para_indent_levels.insert(pid, ((v + 1000) / 2000).min(5) as u8);
            }
        }
        b"right" if cur_para_id.is_some() && !in_hwpunitchar_case => {
            if let (Some(pid), Some(v)) = (cur_para_id, parse_attr(e, b"value")) {
                header.para_right_indents.insert(pid, hwpunit_to_pt(v));
            }
        }
        b"prev" if cur_para_id.is_some() && !in_hwpunitchar_case => {
            if let (Some(pid), Some(v)) = (cur_para_id, parse_attr(e, b"value")) {
                header.para_space_before.insert(pid, hwpunit_to_pt(v));
            }
        }
        b"next" if cur_para_id.is_some() && !in_hwpunitchar_case => {
            if let (Some(pid), Some(v)) = (cur_para_id, parse_attr(e, b"value")) {
                header.para_space_after.insert(pid, hwpunit_to_pt(v));
            }
        }
        b"border" if cur_para_id.is_some() => {
            if let (Some(pid), Some(bf)) = (cur_para_id, parse_attr(e, b"borderFillIDRef")) {
                if bf >= 7 {
                    header.para_border_fills.insert(pid, bf);
                }
            }
        }
        b"style" => record_style_heading(e, &mut header.style_headings),
        _ => {}
    }
}

fn record_style_heading(e: &BytesStart<'_>, map: &mut HashMap<usize, HeadingLevel>) {
    let Some(id) = parse_attr(e, b"id") else {
        return;
    };
    let name = get_attr(e, b"name").unwrap_or_default();
    let eng = get_attr(e, b"engName")
        .unwrap_or_default()
        .to_ascii_lowercase();

    let heading = if name.contains("제목 1") || name.contains("개요 1") || eng.contains("heading 1")
    {
        HeadingLevel::H1
    } else if name.contains("제목 2") || name.contains("개요 2") || eng.contains("heading 2") {
        HeadingLevel::H2
    } else if name.contains("제목 3") || name.contains("개요 3") || eng.contains("heading 3") {
        HeadingLevel::H3
    } else if name.contains("인용") || eng.contains("quote") {
        HeadingLevel::Quote
    } else {
        HeadingLevel::Body
    };
    map.insert(id, heading);
}
