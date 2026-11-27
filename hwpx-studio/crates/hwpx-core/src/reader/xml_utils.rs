use std::collections::HashMap;
use std::io::{Read, Seek};
use std::str::FromStr;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use zip::ZipArchive;

use crate::error::Result;
use crate::model::{
    Alignment, CharStyle, HeadingLevel, LineSpacingKind, ListKind, Metadata, TabStop,
};
use crate::writer::rgb_to_owpml_bgr_hex;

#[derive(Debug, Default)]
pub(super) struct ParsedHeader {
    pub(super) char_styles: HashMap<usize, CharStyle>,
    pub(super) para_alignments: HashMap<usize, Alignment>,
    pub(super) para_line_spacings: HashMap<usize, u16>,
    pub(super) para_ls_kinds: HashMap<usize, LineSpacingKind>,
    pub(super) para_indent_levels: HashMap<usize, u8>,
    pub(super) para_left_indents_pt: HashMap<usize, f32>,
    pub(super) para_first_indents: HashMap<usize, f32>,
    pub(super) para_right_indents: HashMap<usize, f32>,
    pub(super) para_space_before: HashMap<usize, f32>,
    pub(super) para_space_after: HashMap<usize, f32>,
    pub(super) para_list_kinds: HashMap<usize, ListKind>,
    pub(super) para_use_grid: HashMap<usize, bool>,
    pub(super) para_break_hangul: HashMap<usize, bool>,
    pub(super) para_break_latin: HashMap<usize, bool>,
    pub(super) para_widow_orphan: HashMap<usize, bool>,
    pub(super) para_keep_with_next: HashMap<usize, bool>,
    pub(super) para_keep_lines: HashMap<usize, bool>,
    pub(super) para_page_break_before: HashMap<usize, bool>,
    pub(super) para_tab_refs: HashMap<usize, usize>,
    pub(super) para_border_fills: HashMap<usize, usize>,
    pub(super) tab_defs: HashMap<usize, Vec<TabStop>>,
    pub(super) style_headings: HashMap<usize, HeadingLevel>,
    pub(super) border_fills: HashMap<usize, (Option<String>, Option<String>)>,
    pub(super) bgr_colors: bool,
}

pub(super) fn read_zip_text<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    name: &str,
) -> Result<String> {
    let mut entry = archive.by_name(name)?;
    let mut text = String::new();
    entry.read_to_string(&mut text)?;
    Ok(text)
}

pub(super) fn local_name(raw: &[u8]) -> &[u8] {
    match raw.iter().rposition(|&b| b == b':') {
        Some(pos) => &raw[pos + 1..],
        None => raw,
    }
}

pub(super) fn get_attr(e: &BytesStart<'_>, target: &[u8]) -> Option<String> {
    for attr in e.attributes().flatten() {
        if local_name(attr.key.as_ref()) == target {
            if let Ok(val) = attr.unescape_value() {
                return Some(val.into_owned());
            }
        }
    }
    None
}

pub(super) fn parse_attr<T: FromStr>(e: &BytesStart<'_>, target: &[u8]) -> Option<T> {
    get_attr(e, target).and_then(|s| s.parse::<T>().ok())
}

pub(super) type HpfResult = (Metadata, Vec<String>, String, HashMap<String, (String, String)>);

pub(super) fn parse_content_hpf(xml: &str) -> Result<HpfResult> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut metadata = Metadata::default();
    let mut manifest: HashMap<String, String> = HashMap::new();
    let mut bin_manifest: HashMap<String, (String, String)> = HashMap::new();
    let mut spine_ids: Vec<String> = Vec::new();
    let mut current_tag: Option<String> = None;
    let mut current_meta_name: Option<String> = None;

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(ref e) => {
                let qname = e.name();
                let name = String::from_utf8_lossy(local_name(qname.as_ref())).to_string();
                if name == "meta" {
                    current_meta_name = get_attr(e, b"name");
                }
                current_tag = Some(name);
            }
            Event::Empty(ref e) => {
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if name == b"item" {
                    if let (Some(id), Some(href)) = (get_attr(e, b"id"), get_attr(e, b"href")) {
                        if href.starts_with("BinData/") {
                            let mime = get_attr(e, b"media-type")
                                .unwrap_or_else(|| "image/png".to_string());
                            bin_manifest.insert(id.clone(), (href.clone(), mime));
                        }
                        manifest.insert(id, href);
                    }
                } else if name == b"itemref" {
                    if let Some(idref) = get_attr(e, b"idref") {
                        spine_ids.push(idref);
                    }
                }
            }
            Event::Text(e) => {
                let text = e.unescape().map(|c| c.into_owned()).unwrap_or_default();
                if let Some(tag) = current_tag.as_deref() {
                    match tag {
                        "title" if !text.is_empty() => metadata.title = text,
                        "language" if !text.is_empty() => metadata.language = text,
                        "meta" => match current_meta_name.as_deref() {
                            Some("creator") if !text.is_empty() => metadata.creator = text,
                            Some("subject") if !text.is_empty() => metadata.subject = text,
                            Some("keyword") if !text.is_empty() => metadata.keywords = text,
                            Some("CreatedDate") if !text.is_empty() => metadata.created_date = text,
                            Some("ModifiedDate") if !text.is_empty() => metadata.modified_date = text,
                            Some("ReadOnly") => metadata.read_only = text == "1" || text == "true",
                            Some("description") if !text.is_empty() => metadata.description = text,
                            Some("PasswordHash") if !text.is_empty() => {
                                metadata.password_hash = Some(text)
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                }
            }
            Event::End(_) => {
                current_tag = None;
                current_meta_name = None;
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    let mut header_path = "Contents/header.xml".to_string();
    let mut sections = Vec::new();
    for id in &spine_ids {
        if let Some(href) = manifest.get(id) {
            if href.contains("header") {
                header_path = href.clone();
            } else if href.contains("section") {
                sections.push(href.clone());
            }
        }
    }
    if sections.is_empty() {
        let mut fallback: Vec<String> = manifest
            .values()
            .filter(|v| v.contains("section") && v.ends_with(".xml"))
            .cloned()
            .collect();
        fallback.sort();
        sections = fallback;
    }

    Ok((metadata, sections, header_path, bin_manifest))
}

pub(super) fn detect_hwp2018_bgr_version(xml: &str) -> bool {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                if local_name(e.name().as_ref()) == b"HCFVersion" {
                    let app = get_attr(e, b"application").unwrap_or_default();
                    if app.contains("YachaeHangul-HWP2018") {
                        return true;
                    }
                    let app_lc = app.to_ascii_lowercase();
                    let major = get_attr(e, b"major").unwrap_or_default();
                    let minor = get_attr(e, b"minor").unwrap_or_default();
                    let xml_ver = get_attr(e, b"xmlVersion").unwrap_or_default();
                    if (app_lc.contains("hancom")
                        || app_lc.contains("hwp")
                        || app_lc.contains("wordprocessor"))
                        && ((major == "5" && minor == "0") || xml_ver == "1.4")
                    {
                        return true;
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    false
}

pub(super) fn normalize_owpml_color(raw: &str, bgr_colors: bool) -> String {
    if bgr_colors {
        rgb_to_owpml_bgr_hex(raw)
    } else {
        let s = raw.trim();
        if s.len() == 7 && s.as_bytes()[0] == b'#' && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
            s.to_ascii_uppercase()
        } else {
            s.to_string()
        }
    }
}

pub(super) fn parse_optional_color(
    e: &BytesStart<'_>,
    attr: &[u8],
    bgr_colors: bool,
) -> Option<String> {
    get_attr(e, attr)
        .filter(|s| {
            let t = s.trim();
            !t.is_empty()
                && !t.eq_ignore_ascii_case("none")
                && !t.eq_ignore_ascii_case("#ffffffff")
                && t != "4294967295"
                && t != "-1"
        })
        .map(|s| normalize_owpml_color(&s, bgr_colors))
}

pub(super) fn parse_shade_color(e: &BytesStart<'_>, bgr_colors: bool) -> Option<String> {
    parse_optional_color(e, b"shadeColor", bgr_colors)
}
