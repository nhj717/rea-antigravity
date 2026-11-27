use crate::config::{fonts::DEFAULT_FONT, palette::BLACK};
use crate::model::{hwpunit_to_pt, hwpunit_to_pt_signed, Alignment, CharStyle, LineSpacingKind, ParaShape};

use super::records::{
    colorref_to_hex, decode_utf16le, i32_le, u16_le, u32_le, HwpRecord, HWPTAG_BIN_DATA,
    HWPTAG_BORDER_FILL, HWPTAG_CHAR_SHAPE, HWPTAG_FACE_NAME, HWPTAG_ID_MAPPINGS, HWPTAG_PARA_SHAPE,
};

#[derive(Debug, Clone, Default)]
pub(super) struct HwpBorderFill {
    pub(super) bg_color: Option<String>,
    pub(super) border_color: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct HwpDocInfo {
    pub(super) fonts: Vec<String>,
    pub(super) lang_font_counts: [usize; 7],
    pub(super) lang_fonts: [Vec<String>; 7],
    pub(super) bin_items: Vec<(u16, String)>,
    pub(super) border_fills: Vec<HwpBorderFill>,
    pub(super) char_shapes: Vec<CharStyle>,
    pub(super) para_shapes: Vec<ParaShape>,
}

pub(super) fn parse_doc_info(records: &[HwpRecord<'_>]) -> HwpDocInfo {
    let mut info = HwpDocInfo::default();
    for rec in records {
        match rec.tag_id {
            HWPTAG_ID_MAPPINGS => parse_id_mappings(rec.data, &mut info),
            HWPTAG_BIN_DATA => parse_bin_data(rec.data, &mut info),
            HWPTAG_BORDER_FILL => info.border_fills.push(parse_border_fill(rec.data)),
            HWPTAG_FACE_NAME => parse_face_name(rec.data, &mut info),
            HWPTAG_CHAR_SHAPE => {
                if let Some(cs) = parse_char_shape(rec.data, &info) {
                    info.char_shapes.push(cs);
                }
            }
            HWPTAG_PARA_SHAPE => {
                if let Some(ps) = parse_para_shape(rec.data, &info.border_fills) {
                    info.para_shapes.push(ps);
                }
            }
            _ => {}
        }
    }
    info
}

fn parse_id_mappings(data: &[u8], info: &mut HwpDocInfo) {
    // ID_MAPPINGS INT32 table: [0]=BinData, [1..=7]=FaceName counts for Hangul..User
    for (slot, dst) in info.lang_font_counts.iter_mut().enumerate() {
        let off = (slot + 1) * 4;
        if let Some(cnt) = i32_le(data, off) {
            *dst = cnt.max(0) as usize;
        }
    }
}

fn parse_bin_data(data: &[u8], info: &mut HwpDocInfo) {
    if data.len() < 6 {
        return;
    }
    let flags = u16_le(data, 0).unwrap_or(0);
    let kind = flags & 0x0F;
    if kind != 1 && kind != 2 {
        return;
    }
    let bin_id = u16_le(data, 2).unwrap_or(0);
    let ext_len = u16_le(data, 4).unwrap_or(0) as usize;
    let ext_bytes = ext_len.saturating_mul(2);
    let ext = if 6 + ext_bytes <= data.len() && ext_len > 0 {
        decode_utf16le(&data[6..6 + ext_bytes])
            .trim()
            .to_ascii_lowercase()
    } else {
        "png".to_string()
    };
    if bin_id > 0 {
        info.bin_items.push((bin_id, ext));
    }
}

fn parse_border_fill(data: &[u8]) -> HwpBorderFill {
    let mut bf = HwpBorderFill::default();
    if data.len() >= 14 {
        let border_type = data[2];
        let border_cr = u32_le(data, 10).unwrap_or(0);
        if border_type != 0 && border_cr != 0xFFFF_FFFF && border_cr != 0 {
            bf.border_color = Some(colorref_to_hex(border_cr));
        }
    }
    if data.len() >= 40 {
        let fill_type = u32_le(data, 32).unwrap_or(0);
        if (fill_type & 0x01) != 0 {
            let bg_cr = u32_le(data, 36).unwrap_or(0xFFFF_FFFF);
            if bg_cr != 0xFFFF_FFFF && bg_cr != 0x00FF_FFFF {
                bf.bg_color = Some(colorref_to_hex(bg_cr));
            }
        }
    }
    bf
}

fn is_known_standard_font(name: &str) -> bool {
    matches!(
        name.trim(),
        "함초롬바탕" | "함초롬돋움" | "한컴바탕" | "한컴돋움" | "맑은 고딕"
            | "바탕" | "바탕체" | "돋움" | "돋움체" | "굴림" | "굴림체" | "궁서" | "궁서체"
            | "신명조" | "휴먼명조" | "나눔고딕" | "나눔명조" | "Calibri" | "Arial"
            | "Times New Roman" | "Consolas" | "Malgun Gothic" | "Batang" | "Dotum" | "Gulim"
            | "HCR Batang" | "HCR Dotum"
    )
}

fn parse_face_name(data: &[u8], info: &mut HwpDocInfo) {
    let Some(&flags) = data.first() else { return };
    let Some(len) = u16_le(data, 1) else { return };
    let mut pos = 3 + (len as usize) * 2;
    if pos > data.len() {
        return;
    }
    let primary = decode_utf16le(&data[3..pos]).trim().to_string();
    let mut subst = String::new();
    if (flags & 0x80) != 0 && pos + 3 <= data.len() {
        let slen = u16_le(data, pos + 1).unwrap_or(0) as usize;
        let s_end = pos + 3 + slen * 2;
        if s_end <= data.len() {
            subst = decode_utf16le(&data[pos + 3..s_end]).trim().to_string();
            pos = s_end;
        }
    }
    if (flags & 0x40) != 0 {
        pos = pos.saturating_add(10);
    }
    let mut default_font = String::new();
    if (flags & 0x20) != 0 && pos + 2 <= data.len() {
        let dlen = u16_le(data, pos).unwrap_or(0) as usize;
        let d_end = pos + 2 + dlen * 2;
        if d_end <= data.len() {
            default_font = decode_utf16le(&data[pos + 2..d_end]).trim().to_string();
        }
    }
    let resolved = if !subst.is_empty() && !is_known_standard_font(&primary) {
        subst
    } else if !primary.is_empty() {
        primary
    } else {
        default_font
    };
    let idx = info.fonts.len();
    info.fonts.push(resolved.clone());
    let mut base = 0usize;
    for (slot, &cnt) in info.lang_font_counts.iter().enumerate() {
        if idx < base + cnt {
            info.lang_fonts[slot].push(resolved);
            return;
        }
        base += cnt;
    }
}

fn lookup_lang_font(info: &HwpDocInfo, lang_slot: usize, fid: usize) -> Option<String> {
    info.lang_fonts
        .get(lang_slot)
        .and_then(|v| v.get(fid))
        .or_else(|| info.fonts.get(fid))
        .cloned()
        .filter(|s| !s.is_empty())
}

fn parse_char_shape(data: &[u8], info: &HwpDocInfo) -> Option<CharStyle> {
    if data.len() < 64 {
        return None;
    }
    let hangul_fid = u16_le(data, 0).unwrap_or(0) as usize;
    let latin_fid = u16_le(data, 2).unwrap_or(0) as usize;
    let font_name = lookup_lang_font(info, 0, hangul_fid).unwrap_or_else(|| DEFAULT_FONT.to_string());
    let latin_font_name = lookup_lang_font(info, 1, latin_fid).filter(|s| s != &font_name);

    let char_ratio = (data[14] as u16).clamp(50, 200);
    let char_spacing = (data[21] as i8) as i16;
    let rel_size_pct = (data[28] as u16).clamp(10, 250);
    let offset_pct = (data[35] as i8 as i16).clamp(-100, 100);
    let base_size = i32_le(data, 42).unwrap_or(1050).max(500) as u32;
    let attr = u32_le(data, 46).unwrap_or(0);
    let text_cr = u32_le(data, 52).unwrap_or(0);
    let shade_cr = u32_le(data, 60).unwrap_or(0xFFFF_FFFF);

    let text_color = if text_cr == 0xFFFF_FFFF {
        BLACK.to_string()
    } else {
        colorref_to_hex(text_cr)
    };
    let highlight_color = (shade_cr != 0xFFFF_FFFF).then(|| colorref_to_hex(shade_cr));

    Some(CharStyle {
        font_name,
        latin_font_name,
        font_size_pt: hwpunit_to_pt(base_size),
        rel_size_pct,
        offset_pct,
        char_ratio,
        char_spacing,
        bold: (attr & 0x02) != 0,
        italic: (attr & 0x01) != 0,
        underline: ((attr >> 2) & 0x03) != 0,
        strikethrough: ((attr >> 18) & 0x07) != 0,
        outline: ((attr >> 8) & 0x07) != 0,
        shadow: ((attr >> 11) & 0x03) != 0,
        emboss: (attr & (1 << 13)) != 0,
        engrave: (attr & (1 << 14)) != 0,
        superscript: (attr & (1 << 15)) != 0,
        subscript: (attr & (1 << 16)) != 0,
        text_color,
        highlight_color,
        border_color: None,
    })
}

fn parse_para_shape(data: &[u8], border_fills: &[HwpBorderFill]) -> Option<ParaShape> {
    if data.len() < 28 {
        return None;
    }
    let attr1 = u32_le(data, 0).unwrap_or(0);
    let align = match (attr1 >> 2) & 0x07 {
        1 => Alignment::Left,
        2 => Alignment::Right,
        3 => Alignment::Center,
        4 => Alignment::Distribute,
        5 => Alignment::Divide,
        _ => Alignment::Justify,
    };
    let ls_old = i32_le(data, 24).unwrap_or(160);
    let ls_new = if data.len() >= 48 { i32_le(data, 44).unwrap_or(0) } else { 0 };
    let ls_raw = if ls_new > 0 { ls_new } else { ls_old };
    let attr3 = if data.len() >= 44 {
        u32_le(data, 40).unwrap_or(0)
    } else {
        attr1
    };
    let line_spacing_kind = match attr3 & 0x03 {
        1 => LineSpacingKind::FixedPt,
        2 => LineSpacingKind::AtLeastPt,
        _ => LineSpacingKind::Percent,
    };
    let line_spacing_pct = if line_spacing_kind == LineSpacingKind::Percent {
        if (80..=400).contains(&ls_raw) { ls_raw as u16 } else { 160 }
    } else {
        ((ls_raw as f32 / 100.0).round() as i32).clamp(8, 120) as u16
    };
    let bf_id = u16_le(data, 34).unwrap_or(0) as usize;
    let bf = bf_id.checked_sub(1).and_then(|i| border_fills.get(i));

    let half_pt_clamped = |off: usize, lo: f32, hi: f32| {
        (hwpunit_to_pt_signed(i32_le(data, off).unwrap_or(0)) * 0.5).clamp(lo, hi)
    };

    Some(ParaShape {
        alignment: align,
        line_spacing_pct,
        line_spacing_kind,
        left_indent_pt: half_pt_clamped(4, 0.0, 200.0),
        right_indent_pt: half_pt_clamped(8, 0.0, 200.0),
        first_line_indent_pt: half_pt_clamped(12, -120.0, 120.0),
        space_before_pt: half_pt_clamped(16, 0.0, 100.0),
        space_after_pt: half_pt_clamped(20, 0.0, 100.0),
        use_line_grid: (attr1 & (1 << 8)) != 0,
        break_latin_word: ((attr1 >> 5) & 0x03) == 0,
        break_hangul_word: (attr1 & (1 << 7)) == 0,
        keep_with_next: (attr1 & (1 << 16)) != 0,
        keep_lines: (attr1 & (1 << 17)) != 0,
        page_break_before: (attr1 & (1 << 18)) != 0,
        widow_orphan: (attr1 & (1 << 19)) != 0,
        border_color: bf.and_then(|b| b.border_color.clone()),
        bg_color: bf.and_then(|b| b.bg_color.clone()),
        ..ParaShape::default()
    })
}
