//! Clean-room pure-Rust HWP 5.0 (OLE2/CFB binary) document reader.
//! Implemented strictly from Hancom's publicly published HWP 5.0 File Format Specification.

mod doc_info;
mod records;
mod section;
mod table;

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::cfb::{CfbArchive, CFB_SIGNATURE};
use crate::error::{HwpxError, Result};
use crate::hwp5_crypto::decrypt_hwp5_viewtext;
use crate::model::{
    ArchiveEntryInfo, Block, Document, Metadata, PackageSummary, PageSettings, Paragraph,
};

use doc_info::{parse_doc_info, HwpDocInfo};
use records::{decode_utf16le, maybe_decompress, parse_file_header, parse_records};
use section::parse_section_records;

pub(crate) use records::parse_hwp_summary_info;

/// Standard OLE2 Compound File Binary Format magic header used by legacy `.hwp` (HWP 5.0).
pub const OLE2_MAGIC: [u8; 8] = CFB_SIGNATURE;

/// Standard ZIP local file header magic used by `.hwpx` (KS X 6101 / OWPML).
pub const ZIP_MAGIC: [u8; 4] = [0x50, 0x4B, 0x03, 0x04];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedFormat {
    HwpxZip,
    Hwp5Ole2,
    Unknown,
}

pub fn detect_format(bytes: &[u8]) -> DetectedFormat {
    if bytes.len() >= 4 && bytes[..4] == ZIP_MAGIC {
        DetectedFormat::HwpxZip
    } else if bytes.len() >= 8 && bytes[..8] == OLE2_MAGIC {
        DetectedFormat::Hwp5Ole2
    } else {
        DetectedFormat::Unknown
    }
}

pub fn check_not_legacy_hwp5(bytes: &[u8]) -> Result<()> {
    if detect_format(bytes) == DetectedFormat::Hwp5Ole2 {
        return Err(HwpxError::LegacyHwp5Detected(
            "Use read_hwp5_bytes / read_document_bytes to parse legacy HWP 5.0 (.hwp) files."
                .to_string(),
        ));
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct Hwp5Header {
    pub version: (u8, u8, u8, u8),
    pub compressed: bool,
    pub encrypted: bool,
    pub distribution: bool,
    pub drm: bool,
}

/// Inspects a legacy `.hwp` (HWP 5.0 OLE2) file and returns its stream layout as a `PackageSummary`.
pub fn inspect_hwp5_bytes(bytes: &[u8]) -> Result<PackageSummary> {
    let cfb = CfbArchive::parse(bytes)?;
    let hdr_info = cfb
        .read_stream("FileHeader")
        .and_then(|b| parse_file_header(&b).ok());

    let mime_desc = match hdr_info {
        Some(h) => format!(
            "application/x-hwp (HWP {}.{}.{}.{}{})",
            h.version.0,
            h.version.1,
            h.version.2,
            h.version.3,
            if h.compressed { ", compressed" } else { "" }
        ),
        None => "application/x-hwp (OLE2)".to_string(),
    };

    let entries = cfb
        .entries()
        .iter()
        .filter(|e| e.is_stream)
        .map(|e| ArchiveEntryInfo {
            name: e.path.clone(),
            compression: "OLE2".to_string(),
            compressed_size: e.size as u64,
            uncompressed_size: e.size as u64,
        })
        .collect();

    Ok(PackageSummary {
        mimetype: Some(mime_desc),
        mimetype_first_and_stored: false,
        entries,
    })
}

/// Reads a legacy `.hwp` 5.0 file from disk into our unified `Document` model.
pub fn read_hwp5_file(path: impl AsRef<Path>) -> Result<Document> {
    let mut bytes = Vec::new();
    File::open(path.as_ref())?.read_to_end(&mut bytes)?;
    let mut doc = read_hwp5_bytes(&bytes)?;
    if doc.metadata.title.trim().is_empty() || doc.metadata.title == "제목 없음" {
        if let Some(stem) = path.as_ref().file_stem().and_then(|s| s.to_str()) {
            doc.metadata.title = stem.to_string();
        }
    }
    Ok(doc)
}

fn collect_bin_streams(
    cfb: &CfbArchive,
    compressed: bool,
    doc_info: &HwpDocInfo,
) -> HashMap<u16, (String, Vec<u8>)> {
    let mut map = HashMap::new();
    for entry in cfb.entries() {
        if !entry.is_stream {
            continue;
        }
        let lower = entry.path.to_ascii_lowercase();
        let Some(rest) = lower.strip_prefix("bindata/") else {
            continue;
        };
        let (stem, ext) = rest.split_once('.').unwrap_or((rest, "png"));
        let Ok(bid) = u16::from_str_radix(stem.trim_start_matches("bin"), 16) else {
            continue;
        };
        let Some(raw) = cfb.read_stream(&entry.path) else {
            continue;
        };
        let is_raw_img = raw.starts_with(b"\x89PNG") || raw.starts_with(b"\xFF\xD8");
        let data = if compressed && !is_raw_img {
            maybe_decompress(&raw, true).unwrap_or(raw)
        } else {
            raw
        };
        let final_ext = doc_info
            .bin_items
            .iter()
            .find(|(id, _)| *id == bid)
            .map(|(_, e)| e.clone())
            .unwrap_or_else(|| ext.to_string());
        map.insert(bid, (final_ext, data));
    }
    map
}

fn parse_numbered_sections(
    cfb: &CfbArchive,
    prefix: &str,
    decrypt_viewtext: bool,
    hdr: &Hwp5Header,
    doc_info: &HwpDocInfo,
    bin_streams: &HashMap<u16, (String, Vec<u8>)>,
    page: &mut PageSettings,
    page_parsed: &mut bool,
    img_seq: &mut usize,
    blocks: &mut Vec<Block>,
    warnings: &mut Vec<String>,
) {
    let mut sections: Vec<(usize, String)> = cfb
        .entries()
        .iter()
        .filter(|e| e.is_stream && e.path.starts_with(prefix))
        .filter_map(|e| {
            let num = e.path.trim_start_matches(prefix).parse::<usize>().ok()?;
            Some((num, e.path.clone()))
        })
        .collect();
    sections.sort_by_key(|(n, _)| *n);

    for (_, sec_path) in sections {
        let Some(raw) = cfb.read_stream(&sec_path) else {
            continue;
        };
        let source = if decrypt_viewtext {
            let Some(dec) = decrypt_hwp5_viewtext(&raw) else {
                continue;
            };
            dec
        } else {
            raw
        };
        match maybe_decompress(&source, hdr.compressed) {
            Ok(plain) => {
                let recs = parse_records(&plain);
                let mut sec_blocks = parse_section_records(
                    &recs, doc_info, bin_streams, page, page_parsed, img_seq,
                );
                blocks.append(&mut sec_blocks);
            }
            Err(e) if !decrypt_viewtext => {
                warnings.push(format!("{sec_path} 압축 해제 실패: {e}"));
            }
            Err(_) => {}
        }
    }
}

/// Reads a legacy `.hwp` 5.0 binary buffer (OLE2/CFB) into our unified `Document` model.
pub fn read_hwp5_bytes(bytes: &[u8]) -> Result<Document> {
    let cfb = CfbArchive::parse(bytes)?;
    let mut warnings = Vec::new();

    let header_stream = cfb.read_stream("FileHeader").ok_or_else(|| {
        HwpxError::InvalidPackage("Missing 'FileHeader' stream in HWP 5.0 OLE2 archive".to_string())
    })?;
    let hdr = parse_file_header(&header_stream)?;

    let mut metadata = Metadata::default();
    let mut page = PageSettings::a4();
    let mut page_parsed = false;
    let mut blocks: Vec<Block> = Vec::new();
    let mut img_seq = 0usize;

    if let Some(sum_raw) = cfb.read_stream("\u{0005}HwpSummaryInformation") {
        parse_hwp_summary_info(&sum_raw, &mut metadata);
    }
    if hdr.encrypted || hdr.drm {
        warnings.push(
            "암호화 또는 DRM 보호된 HWP 5.0 문서입니다. 미리보기 텍스트(PrvText)만 복구합니다."
                .to_string(),
        );
    } else {
        let doc_info = match cfb.read_stream("DocInfo") {
            Some(raw) => match maybe_decompress(&raw, hdr.compressed) {
                Ok(plain) => parse_doc_info(&parse_records(&plain)),
                Err(e) => {
                    warnings.push(format!("DocInfo 압축 해제 실패: {e}"));
                    HwpDocInfo::default()
                }
            },
            None => {
                if !hdr.distribution {
                    warnings.push("DocInfo 스트림을 찾을 수 없어 기본 서식을 사용합니다.".to_string());
                }
                HwpDocInfo::default()
            }
        };
        let bin_streams = collect_bin_streams(&cfb, hdr.compressed, &doc_info);

        if hdr.distribution {
            parse_numbered_sections(
                &cfb, "ViewText/Section", true, &hdr, &doc_info, &bin_streams,
                &mut page, &mut page_parsed, &mut img_seq, &mut blocks, &mut warnings,
            );
            if blocks.is_empty() {
                warnings.push(
                    "배포용 HWP 5.0 문서(ViewText 복호화 실패) — 미리보기 텍스트(PrvText)를 복구합니다."
                        .to_string(),
                );
            } else {
                warnings.push("배포용 HWP 5.0 문서(ViewText 복호화)에서 본문을 복원했습니다.".to_string());
            }
        } else {
            parse_numbered_sections(
                &cfb, "BodyText/Section", false, &hdr, &doc_info, &bin_streams,
                &mut page, &mut page_parsed, &mut img_seq, &mut blocks, &mut warnings,
            );
        }
    }

    if blocks.is_empty() {
        if let Some(prv) = cfb.read_stream("PrvText") {
            for line in decode_utf16le(&prv).lines() {
                blocks.push(Block::Paragraph(Paragraph::new_text(line)));
            }
        }
    }
    if blocks.is_empty() {
        blocks.push(Block::Paragraph(Paragraph::new_text("")));
    }

    if metadata.title.trim().is_empty() || metadata.title == "새 문서" {
        if let Some(first_title) = blocks.iter().find_map(|b| match b {
            Block::Paragraph(p) => {
                let t = p.plain_text();
                let trimmed = t.trim();
                (!trimmed.is_empty()).then(|| trimmed.chars().take(48).collect::<String>())
            }
            _ => None,
        }) {
            metadata.title = first_title;
        }
    }

    warnings.push(format!(
        "HWP 5.0 ({}.{}.{}.{})에서 가져옴 — 저장 시 KS X 6101 (.hwpx) 표준 형식으로 저장됩니다.",
        hdr.version.0, hdr.version.1, hdr.version.2, hdr.version.3
    ));

    Ok(Document {
        metadata,
        page,
        blocks,
        revisions: Vec::new(),
        styles: Document::default_styles(),
        warnings,
    })
}
