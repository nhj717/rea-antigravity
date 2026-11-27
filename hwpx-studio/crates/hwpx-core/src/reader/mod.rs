mod header;
mod header_tags;
mod section;
mod section_state;
mod table_grid;
mod xml_utils;

use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

use zip::CompressionMethod;
use zip::ZipArchive;

use crate::error::{HwpxError, Result};
use crate::hwp5::{
    check_not_legacy_hwp5, detect_format, inspect_hwp5_bytes, read_hwp5_bytes, read_hwp5_file,
    DetectedFormat,
};
use crate::model::{
    ArchiveEntryInfo, Block, Document, Metadata, PackageSummary, PageSettings, Paragraph,
};

use header::parse_header_xml;
use section::parse_section_xml;
use xml_utils::{
    detect_hwp2018_bgr_version, parse_content_hpf, read_zip_text, ParsedHeader,
};

/// Unified document reader: automatically detects and reads both KS X 6101 (`.hwpx`)
/// and legacy Hancom HWP 5.0 OLE2 binary (`.hwp`) files.
pub fn read_document_file(path: impl AsRef<Path>) -> Result<Document> {
    let mut bytes = Vec::new();
    File::open(path.as_ref())?.read_to_end(&mut bytes)?;
    match detect_format(&bytes) {
        DetectedFormat::Hwp5Ole2 => read_hwp5_file(path),
        _ => read_hwpx_bytes(&bytes),
    }
}

/// Unified in-memory document reader for both `.hwpx` (ZIP) and `.hwp` 5.0 (OLE2/CFB).
pub fn read_document_bytes(bytes: &[u8]) -> Result<Document> {
    match detect_format(bytes) {
        DetectedFormat::Hwp5Ole2 => read_hwp5_bytes(bytes),
        _ => read_hwpx_bytes(bytes),
    }
}

/// Unified package inspector for both `.hwpx` (ZIP) and `.hwp` 5.0 (OLE2/CFB).
pub fn inspect_document_file(path: impl AsRef<Path>) -> Result<PackageSummary> {
    let mut bytes = Vec::new();
    File::open(path)?.read_to_end(&mut bytes)?;
    match detect_format(&bytes) {
        DetectedFormat::Hwp5Ole2 => inspect_hwp5_bytes(&bytes),
        _ => inspect_hwpx_bytes(&bytes),
    }
}

pub fn read_hwpx_file(path: impl AsRef<Path>) -> Result<Document> {
    let mut bytes = Vec::new();
    File::open(path)?.read_to_end(&mut bytes)?;
    read_hwpx_bytes(&bytes)
}

pub fn read_hwpx_bytes(bytes: &[u8]) -> Result<Document> {
    check_not_legacy_hwp5(bytes)?;
    let cursor = Cursor::new(bytes);
    read_hwpx_reader(cursor)
}

pub fn inspect_hwpx_file(path: impl AsRef<Path>) -> Result<PackageSummary> {
    let mut bytes = Vec::new();
    File::open(path)?.read_to_end(&mut bytes)?;
    inspect_hwpx_bytes(&bytes)
}

pub fn inspect_hwpx_bytes(bytes: &[u8]) -> Result<PackageSummary> {
    check_not_legacy_hwp5(bytes)?;
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let mut entries = Vec::with_capacity(archive.len());
    let mut mimetype = None;
    let mut mimetype_first_and_stored = false;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        let method = entry.compression();
        let compression = match method {
            CompressionMethod::Stored => "Stored".to_string(),
            CompressionMethod::Deflated => "Deflated".to_string(),
            other => format!("{other:?}"),
        };
        let compressed_size = entry.compressed_size();
        let uncompressed_size = entry.size();

        if name == "mimetype" {
            let mut text = String::new();
            let _ = entry.read_to_string(&mut text);
            mimetype = Some(text.trim().to_string());
            if i == 0 && method == CompressionMethod::Stored {
                mimetype_first_and_stored = true;
            }
        }

        entries.push(ArchiveEntryInfo {
            name,
            compression,
            compressed_size,
            uncompressed_size,
        });
    }

    Ok(PackageSummary {
        mimetype,
        mimetype_first_and_stored,
        entries,
    })
}

pub fn read_hwpx_reader<R: Read + Seek>(reader: R) -> Result<Document> {
    let mut archive = ZipArchive::new(reader)?;
    let mut warnings = Vec::new();

    if let Ok(mut mt) = archive.by_name("mimetype") {
        let mut content = String::new();
        mt.read_to_string(&mut content)?;
        if content.trim() != "application/hwp+zip" {
            warnings.push(format!("Unexpected mimetype: {}", content.trim()));
        }
    } else {
        warnings.push("Missing 'mimetype' entry in archive".to_string());
    }

    let (metadata, section_paths, header_path, bin_manifest) =
        match read_zip_text(&mut archive, "Contents/content.hpf") {
            Ok(xml) => parse_content_hpf(&xml)?,
            Err(_) => {
                warnings.push(
                    "Missing Contents/content.hpf; falling back to section discovery".to_string(),
                );
                (
                    Metadata::default(),
                    Vec::new(),
                    "Contents/header.xml".to_string(),
                    HashMap::new(),
                )
            }
        };

    let mut bin_bytes: HashMap<String, (String, String, Vec<u8>)> = HashMap::new();
    for (id, (href, mime)) in &bin_manifest {
        if let Ok(mut f) = archive.by_name(href) {
            let mut data = Vec::new();
            if f.read_to_end(&mut data).is_ok() {
                let filename = href.rsplit('/').next().unwrap_or(href).to_string();
                bin_bytes.insert(id.clone(), (filename, mime.clone(), data));
            }
        }
    }

    let bgr_colors = read_zip_text(&mut archive, "version.xml")
        .map(|vxml| detect_hwp2018_bgr_version(&vxml))
        .unwrap_or(false);

    let header = match read_zip_text(&mut archive, &header_path) {
        Ok(xml) => parse_header_xml(&xml, bgr_colors)?,
        Err(_) => {
            warnings.push(format!("Missing {header_path}; using default styles"));
            ParsedHeader::default()
        }
    };

    let section_paths = if section_paths.is_empty() {
        let mut found: Vec<String> = (0..archive.len())
            .filter_map(|i| archive.by_index(i).ok().map(|f| f.name().to_string()))
            .filter(|n| n.starts_with("Contents/section") && n.ends_with(".xml"))
            .collect();
        found.sort();
        found
    } else {
        section_paths
    };

    if section_paths.is_empty() {
        return Err(HwpxError::InvalidPackage(
            "No Contents/section*.xml found in HWPX archive".to_string(),
        ));
    }

    let mut page = PageSettings::a4();
    let mut blocks = Vec::new();
    let mut page_parsed = false;

    for (sec_i, sec_path) in section_paths.iter().enumerate() {
        let xml = read_zip_text(&mut archive, sec_path)?;
        let (sec_page, mut sec_blocks) = parse_section_xml(&xml, &header, &bin_bytes)?;
        if let Some(p) = sec_page {
            if !page_parsed {
                page = p;
                page_parsed = true;
            }
        }
        if sec_i > 0 && !blocks.is_empty() && !sec_blocks.is_empty() {
            blocks.push(Block::PageBreak);
        }
        blocks.append(&mut sec_blocks);
    }

    if blocks.is_empty() {
        blocks.push(Block::Paragraph(Paragraph::new_text("")));
    }

    Ok(Document {
        metadata,
        page,
        blocks,
        revisions: Vec::new(),
        styles: Document::default_styles(),
        warnings,
    })
}
