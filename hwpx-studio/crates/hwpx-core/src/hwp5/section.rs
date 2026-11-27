use std::collections::HashMap;

use crate::model::{
    hwpunit_to_mm, Block, BlockAlign, CharStyle, ColumnKind, HeadingLevel, ImageBlock, ObjectWrap,
    PageSettings, ParaShape, Paragraph, Run, TextBoxBlock, VertAlign,
};

use super::doc_info::HwpDocInfo;
use super::records::{
    u16_le, u32_le, HwpRecord, HWPTAG_CTRL_HEADER, HWPTAG_PAGE_DEF, HWPTAG_PARA_CHAR_SHAPE,
    HWPTAG_PARA_HEADER, HWPTAG_PARA_TEXT, HWPTAG_SHAPE_COMPONENT_PICTURE,
};
use super::table::parse_table_subtree;

/// Decodes HWP 5.0 `HWPTAG_PARA_TEXT` UTF-16LE buffer, skipping 8-WCHAR inline/extended controls,
/// and returns `(decoded_text, wchar_positions_per_char)` so `PARA_CHAR_SHAPE` offsets map cleanly.
pub(super) fn decode_para_text(data: &[u8]) -> (String, Vec<u32>) {
    let mut units = Vec::with_capacity(data.len() / 2);
    for ch in data.chunks_exact(2) {
        units.push(u16::from_le_bytes([ch[0], ch[1]]));
    }

    let mut text = String::new();
    let mut char_wpos = Vec::new();
    let mut i = 0usize;
    while i < units.len() {
        let code = units[i];
        match code {
            0 => i += 1,
            1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 11 | 12 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21
            | 22 | 23 => {
                i += 8;
            }
            9 => {
                text.push('\t');
                char_wpos.push(i as u32);
                i += 8;
            }
            10 => {
                text.push('\n');
                char_wpos.push(i as u32);
                i += 1;
            }
            13 | 25..=29 => i += 1,
            24 => {
                text.push('-');
                char_wpos.push(i as u32);
                i += 1;
            }
            30 | 31 => {
                text.push(' ');
                char_wpos.push(i as u32);
                i += 1;
            }
            _ => {
                if (0xD800..=0xDBFF).contains(&code) && i + 1 < units.len() {
                    let lo = units[i + 1];
                    if (0xDC00..=0xDFFF).contains(&lo) {
                        for c in String::from_utf16_lossy(&[code, lo]).chars() {
                            text.push(c);
                            char_wpos.push(i as u32);
                        }
                        i += 2;
                        continue;
                    }
                }
                if let Some(c) = char::from_u32(code as u32) {
                    text.push(c);
                    char_wpos.push(i as u32);
                }
                i += 1;
            }
        }
    }
    (text, char_wpos)
}

fn build_paragraph_with_runs(
    text: String,
    char_wpos: &[u32],
    char_runs: &[(u32, usize)],
    doc_info: &HwpDocInfo,
    para_shape: &ParaShape,
) -> Paragraph {
    let mut runs = Vec::new();
    if text.is_empty() {
        let base_style = char_runs
            .first()
            .and_then(|(_, cid)| doc_info.char_shapes.get(*cid))
            .cloned()
            .unwrap_or_default();
        runs.push(Run {
            text: String::new(),
            style: base_style,
        });
    } else if char_runs.is_empty() {
        runs.push(Run {
            text,
            style: CharStyle::default(),
        });
    } else {
        let chars: Vec<char> = text.chars().collect();
        let mut cur_buf = String::new();
        let mut cur_style: Option<CharStyle> = None;

        for (idx, &ch) in chars.iter().enumerate() {
            let wpos = char_wpos.get(idx).copied().unwrap_or(idx as u32);
            let mut cid = char_runs[0].1;
            for &(rpos, rcid) in char_runs {
                if rpos <= wpos {
                    cid = rcid;
                } else {
                    break;
                }
            }
            let st = doc_info.char_shapes.get(cid).cloned().unwrap_or_default();
            if cur_style.as_ref() == Some(&st) {
                cur_buf.push(ch);
            } else {
                if let Some(prev) = cur_style.take() {
                    if !cur_buf.is_empty() {
                        runs.push(Run {
                            text: std::mem::take(&mut cur_buf),
                            style: prev,
                        });
                    }
                }
                cur_style = Some(st);
                cur_buf.push(ch);
            }
        }
        if let Some(prev) = cur_style {
            if !cur_buf.is_empty() {
                runs.push(Run {
                    text: cur_buf,
                    style: prev,
                });
            }
        }
    }

    if runs.is_empty() {
        runs.push(Run::new(""));
    }

    let primary_sz = runs[0].style.font_size_pt;
    let primary_bold = runs[0].style.bold;
    let heading = if primary_sz >= 17.5 && primary_bold {
        HeadingLevel::H1
    } else if primary_sz >= 13.0 && primary_bold {
        HeadingLevel::H2
    } else if primary_sz >= 11.5 && primary_bold {
        HeadingLevel::H3
    } else {
        HeadingLevel::Body
    };

    let mut p = Paragraph::new_text("");
    p.heading = heading;
    p.apply_para_shape(para_shape);
    p.runs = runs;
    p.coalesce_runs();
    p
}

fn apply_page_def_record(data: &[u8], page: &mut PageSettings) {
    let w = u32_le(data, 0).unwrap_or(59528);
    let h = u32_le(data, 4).unwrap_or(84188);
    let ml = u32_le(data, 8).unwrap_or(8504);
    let mr = u32_le(data, 12).unwrap_or(8504);
    let mt = u32_le(data, 16).unwrap_or(5668);
    let mb = u32_le(data, 20).unwrap_or(4252);
    let mh = u32_le(data, 24).unwrap_or(4252);
    let mf = u32_le(data, 28).unwrap_or(4252);
    let gutter = u32_le(data, 32).unwrap_or(0);
    let prop = u32_le(data, 36).unwrap_or(0);
    page.width_mm = hwpunit_to_mm(w).clamp(80.0, 600.0);
    page.height_mm = hwpunit_to_mm(h).clamp(80.0, 800.0);
    page.margin_left_mm = hwpunit_to_mm(ml).clamp(0.0, 100.0);
    page.margin_right_mm = hwpunit_to_mm(mr).clamp(0.0, 100.0);
    page.margin_top_mm = hwpunit_to_mm(mt).clamp(0.0, 100.0);
    page.margin_bottom_mm = hwpunit_to_mm(mb).clamp(0.0, 100.0);
    page.header_mm = hwpunit_to_mm(mh).clamp(0.0, 80.0);
    page.footer_mm = hwpunit_to_mm(mf).clamp(0.0, 80.0);
    page.gutter_mm = hwpunit_to_mm(gutter).clamp(0.0, 50.0);
    page.landscape = (prop & 0x01) != 0;
}

fn apply_col_def_record(data: &[u8], page: &mut PageSettings) {
    let attr = u16_le(data, 4).unwrap_or(4);
    page.col_kind = match attr & 0x03 {
        1 => ColumnKind::Balanced,
        2 => ColumnKind::Parallel,
        _ => ColumnKind::Newspaper,
    };
    // HWP 5.0 CtrlHeader("cold") stores column count in bits 2..9 of attribute UINT16
    let cnt = (((attr >> 2) & 0xFF).max(1)).clamp(1, 3) as u8;
    page.columns = page.columns.max(cnt);
    if cnt >= 2 {
        let gap_hu = u16_le(data, 6).unwrap_or(0) as u32;
        if gap_hu > 0 && gap_hu <= 14173 {
            page.col_gap_mm = hwpunit_to_mm(gap_hu).clamp(1.0, 40.0);
        }
    }
}

fn collect_subtree_text(records: &[HwpRecord<'_>], start: usize, ctrl_level: u16) -> (String, usize) {
    let mut lines = Vec::new();
    let mut j = start;
    while j < records.len() && records[j].level > ctrl_level {
        if records[j].tag_id == HWPTAG_PARA_TEXT {
            let (t, _) = decode_para_text(records[j].data);
            let trimmed = t.trim_end_matches('\r').trim().to_string();
            if !trimmed.is_empty() {
                lines.push(trimmed);
            }
        }
        j += 1;
    }
    (lines.join("\n"), j)
}

fn parse_gso_subtree(
    records: &[HwpRecord<'_>],
    ctrl_data: &[u8],
    start: usize,
    ctrl_level: u16,
    bin_streams: &HashMap<u16, (String, Vec<u8>)>,
    img_seq: &mut usize,
) -> (Option<Block>, usize) {
    let width_mm = if ctrl_data.len() >= 20 {
        hwpunit_to_mm(u32_le(ctrl_data, 16).unwrap_or(28346)).clamp(15.0, 175.0)
    } else {
        90.0
    };
    let mut found_bin_id: Option<u16> = None;
    let mut box_lines: Vec<String> = Vec::new();
    let mut j = start;
    while j < records.len() && records[j].level > ctrl_level {
        let rec = &records[j];
        if rec.tag_id == HWPTAG_SHAPE_COMPONENT_PICTURE && found_bin_id.is_none() {
            for off in [71usize, 55usize] {
                if let Some(bid) = u16_le(rec.data, off) {
                    if bin_streams.contains_key(&bid) {
                        found_bin_id = Some(bid);
                        break;
                    }
                }
            }
        } else if rec.tag_id == HWPTAG_PARA_TEXT {
            let (t, _) = decode_para_text(rec.data);
            let trimmed = t.trim_end_matches('\r').trim().to_string();
            if !trimmed.is_empty() {
                box_lines.push(trimmed);
            }
        }
        j += 1;
    }
    if let Some(bid) = found_bin_id {
        if let Some((ext, data)) = bin_streams.get(&bid) {
            *img_seq += 1;
            let mime = match ext.as_str() {
                "jpg" | "jpeg" => "image/jpeg",
                "gif" => "image/gif",
                "bmp" => "image/bmp",
                _ => "image/png",
            }
            .to_string();
            return (
                Some(Block::Image(ImageBlock {
                    id: format!("hwp_img_{}", *img_seq),
                    filename: format!("image{}.{ext}", *img_seq),
                    mime_type: mime,
                    width_mm,
                    caption: box_lines.first().cloned().unwrap_or_default(),
                    bytes: data.clone(),
                    alignment: BlockAlign::Center,
                    wrap_mode: ObjectWrap::TopAndBottom,
                })),
                j,
            );
        }
    }
    if !box_lines.is_empty() {
        return (
            Some(Block::TextBox(TextBoxBlock {
                title: "글상자".to_string(),
                text: box_lines.join("\n"),
                ..Default::default()
            })),
            j,
        );
    }
    let _ = VertAlign::Middle;
    (None, j)
}

fn flush_pending_para(
    text_data: &mut Option<(String, Vec<u32>)>,
    footnote_text: &mut Option<String>,
    char_runs: &[(u32, usize)],
    doc_info: &HwpDocInfo,
    para_shape: &ParaShape,
    skip_if_blank: bool,
    blocks: &mut Vec<Block>,
) {
    if let Some((txt, wpos)) = text_data.take() {
        if skip_if_blank && txt.trim().is_empty() {
            return;
        }
        let mut p = build_paragraph_with_runs(txt, &wpos, char_runs, doc_info, para_shape);
        p.footnote = footnote_text.take();
        blocks.push(Block::Paragraph(p));
    }
}

pub(super) fn parse_section_records(
    records: &[HwpRecord<'_>],
    doc_info: &HwpDocInfo,
    bin_streams: &HashMap<u16, (String, Vec<u8>)>,
    page: &mut PageSettings,
    page_parsed: &mut bool,
    img_seq: &mut usize,
) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut idx = 0usize;

    while idx < records.len() {
        let rec = &records[idx];
        match rec.tag_id {
            HWPTAG_PAGE_DEF if !*page_parsed && rec.data.len() >= 40 => {
                apply_page_def_record(rec.data, page);
                *page_parsed = true;
                idx += 1;
            }
            HWPTAG_CTRL_HEADER if rec.data.len() >= 4 => {
                let ctrl_level = rec.level;
                let tag4 = &rec.data[..4];
                if tag4 == b" lbt" || tag4 == b"tbl " {
                    let (tbl, next_idx) = parse_table_subtree(records, idx + 1, ctrl_level, doc_info);
                    if let Some(t) = tbl {
                        blocks.push(Block::Table(t));
                    }
                    idx = next_idx;
                } else if tag4 == b" osg" || tag4 == b"gso " {
                    let (blk, next_idx) =
                        parse_gso_subtree(records, rec.data, idx + 1, ctrl_level, bin_streams, img_seq);
                    if let Some(b) = blk {
                        blocks.push(b);
                    }
                    idx = next_idx;
                } else if tag4 == b"daeh" || tag4 == b"head" {
                    let (txt, next_idx) = collect_subtree_text(records, idx + 1, ctrl_level);
                    if page.header_text.is_empty() && !txt.is_empty() {
                        page.header_text = txt;
                    }
                    idx = next_idx;
                } else if tag4 == b"toof" || tag4 == b"foot" {
                    let (txt, next_idx) = collect_subtree_text(records, idx + 1, ctrl_level);
                    if page.footer_text.is_empty() && !txt.is_empty() {
                        page.footer_text = txt;
                    }
                    idx = next_idx;
                } else if tag4 == b"dloc" || tag4 == b"cold" {
                    apply_col_def_record(rec.data, page);
                    idx += 1;
                } else {
                    idx += 1;
                }
            }
            HWPTAG_PARA_HEADER if rec.level == 0 => {
                let para_shape_id = u16_le(rec.data, 8).unwrap_or(0) as usize;
                let para_shape = doc_info.para_shapes.get(para_shape_id).cloned().unwrap_or_default();

                let mut text_data: Option<(String, Vec<u32>)> = None;
                let mut char_runs: Vec<(u32, usize)> = Vec::new();
                let mut footnote_text: Option<String> = None;
                let mut had_object_block = false;
                let mut j = idx + 1;
                while j < records.len() && records[j].level > 0 {
                    let child = &records[j];
                    match child.tag_id {
                        HWPTAG_PARA_TEXT if child.level == 1 && text_data.is_none() => {
                            text_data = Some(decode_para_text(child.data));
                            j += 1;
                        }
                        HWPTAG_PARA_CHAR_SHAPE if child.level == 1 => {
                            for pair in child.data.chunks_exact(8) {
                                let p = u32::from_le_bytes([pair[0], pair[1], pair[2], pair[3]]);
                                let cid = u32::from_le_bytes([pair[4], pair[5], pair[6], pair[7]]) as usize;
                                char_runs.push((p, cid));
                            }
                            j += 1;
                        }
                        HWPTAG_PAGE_DEF if !*page_parsed && child.data.len() >= 40 => {
                            apply_page_def_record(child.data, page);
                            *page_parsed = true;
                            j += 1;
                        }
                        HWPTAG_CTRL_HEADER if child.data.len() >= 4 => {
                            let tag4 = &child.data[..4];
                            if tag4 == b" lbt" || tag4 == b"tbl " {
                                flush_pending_para(
                                    &mut text_data, &mut footnote_text, &char_runs,
                                    doc_info, &para_shape, true, &mut blocks,
                                );
                                let (tbl, next_j) = parse_table_subtree(records, j + 1, child.level, doc_info);
                                if let Some(t) = tbl {
                                    blocks.push(Block::Table(t));
                                    had_object_block = true;
                                }
                                j = next_j;
                            } else if tag4 == b" osg" || tag4 == b"gso " {
                                flush_pending_para(
                                    &mut text_data, &mut footnote_text, &char_runs,
                                    doc_info, &para_shape, true, &mut blocks,
                                );
                                let (blk, next_j) = parse_gso_subtree(
                                    records, child.data, j + 1, child.level, bin_streams, img_seq,
                                );
                                if let Some(b) = blk {
                                    blocks.push(b);
                                    had_object_block = true;
                                }
                                j = next_j;
                            } else if tag4 == b"daeh" || tag4 == b"head" {
                                let (txt, next_j) = collect_subtree_text(records, j + 1, child.level);
                                if page.header_text.is_empty() && !txt.is_empty() {
                                    page.header_text = txt;
                                }
                                j = next_j;
                            } else if tag4 == b"toof" || tag4 == b"foot" {
                                let (txt, next_j) = collect_subtree_text(records, j + 1, child.level);
                                if page.footer_text.is_empty() && !txt.is_empty() {
                                    page.footer_text = txt;
                                }
                                j = next_j;
                            } else if tag4 == b"  nf" || tag4 == b"fn  " {
                                let (txt, next_j) = collect_subtree_text(records, j + 1, child.level);
                                if !txt.is_empty() {
                                    footnote_text = Some(txt);
                                }
                                j = next_j;
                            } else if tag4 == b"dloc" || tag4 == b"cold" {
                                apply_col_def_record(child.data, page);
                                j += 1;
                            } else {
                                j += 1;
                            }
                        }
                        _ => j += 1,
                    }
                }

                // HWP 5.0 omits HWPTAG_PARA_TEXT on empty blank-line paragraphs (nchars=1).
                if text_data.is_none() && !had_object_block {
                    text_data = Some((String::new(), Vec::new()));
                }
                flush_pending_para(
                    &mut text_data, &mut footnote_text, &char_runs,
                    doc_info, &para_shape, false, &mut blocks,
                );
                idx = j;
            }
            _ => idx += 1,
        }
    }

    blocks
}
