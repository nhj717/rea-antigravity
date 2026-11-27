mod header_xml;
mod objects_xml;
mod package_xml;
mod section_xml;
mod styles;

use std::fs::File;
use std::io::{Cursor, Seek, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::error::Result;
use crate::model::{Block, CharStyle, Document};

use header_xml::build_header_xml;
use package_xml::{
    build_container_rdf, build_container_xml, build_content_hpf, build_manifest_xml,
    build_settings_xml, build_version_xml,
};
use section_xml::build_section0_xml;
use styles::{custom_cell_colors, StyleRegistry};

/// Converts a 6-digit `#RRGGBB` color string into HWP 2018 OWPML 1.4 `COLORREF` `#BBGGRR` hex order.
/// Leaves `#FFFFFFFF`, `"none"`, or non-6-digit strings unchanged.
pub fn rgb_to_owpml_bgr_hex(color: &str) -> String {
    let s = color.trim();
    if s.len() == 7 && s.as_bytes()[0] == b'#' && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        let rr = &s[1..3];
        let gg = &s[3..5];
        let bb = &s[5..7];
        format!(
            "#{}{}{}",
            bb.to_ascii_uppercase(),
            gg.to_ascii_uppercase(),
            rr.to_ascii_uppercase()
        )
    } else {
        s.to_string()
    }
}

/// All generated XML / text parts of a KS X 6101 HWPX package.
#[derive(Debug, Clone)]
pub struct HwpxPackageParts {
    pub mimetype: String,
    pub version_xml: String,
    pub container_xml: String,
    pub manifest_xml: String,
    pub container_rdf: String,
    pub settings_xml: String,
    pub content_hpf: String,
    pub header_xml: String,
    pub section0_xml: String,
    pub preview_text: String,
    pub bin_data: Vec<(String, Vec<u8>)>,
}

pub fn build_package_parts(doc: &Document) -> HwpxPackageParts {
    let mut registry = StyleRegistry::new();
    let mut bin_data: Vec<(String, Vec<u8>)> = Vec::new();
    let mut image_manifest_entries: Vec<(String, String, String)> = Vec::new();

    for block in &doc.blocks {
        match block {
            Block::Paragraph(p) => {
                registry.intern_paragraph(p);
                for run in &p.runs {
                    registry.intern_char(&run.style);
                }
            }
            Block::Table(tbl) => {
                for row in &tbl.rows {
                    for cell in &row.cells {
                        if cell.hidden {
                            continue;
                        }
                        registry.intern_simple_para(cell.alignment);
                        registry.intern_char(&cell.to_char_style());
                        if let Some((border_rgb, fill_rgb)) = custom_cell_colors(tbl.style, cell) {
                            registry.intern_box_border_fill(border_rgb, fill_rgb);
                        }
                    }
                }
            }
            Block::Image(img) => {
                registry.intern_simple_para(img.alignment.to_alignment());
                let path = format!("BinData/{}", img.filename);
                if !bin_data.iter().any(|(p, _)| p == &path) {
                    bin_data.push((path.clone(), img.bytes.clone()));
                    image_manifest_entries.push((img.id.clone(), path, img.mime_type.clone()));
                }
            }
            Block::TextBox(tb) => {
                registry.intern_simple_para(tb.alignment);
                registry.intern_box_border_fill(&tb.border_color, &tb.fill_color);
                registry.intern_char(&CharStyle {
                    bold: true,
                    ..tb.text_style.clone()
                });
                registry.intern_char(&tb.text_style);
            }
            Block::Shape(sh) => {
                registry.intern_simple_para(sh.alignment.to_alignment());
                registry.intern_simple_para(sh.text_alignment);
                registry.intern_char(&sh.text_style);
            }
            Block::HorizontalRule | Block::PageBreak | Block::ColumnBreak => {}
        }
    }

    let mimetype = "application/hwp+zip".to_string();
    let version_xml = build_version_xml();
    let container_xml = build_container_xml();
    let manifest_xml = build_manifest_xml();
    let container_rdf = build_container_rdf();
    let settings_xml = build_settings_xml();
    let content_hpf = build_content_hpf(doc, &image_manifest_entries);
    let section0_xml = build_section0_xml(doc, &mut registry);
    let header_xml = build_header_xml(&registry);
    let preview_text = doc.plain_text();

    HwpxPackageParts {
        mimetype,
        version_xml,
        container_xml,
        manifest_xml,
        container_rdf,
        settings_xml,
        content_hpf,
        header_xml,
        section0_xml,
        preview_text,
        bin_data,
    }
}

pub fn write_hwpx_file(doc: &Document, path: impl AsRef<Path>) -> Result<()> {
    let file = File::create(path)?;
    write_hwpx_writer(doc, file)
}

pub fn write_hwpx_bytes(doc: &Document) -> Result<Vec<u8>> {
    let mut cursor = Cursor::new(Vec::new());
    write_hwpx_writer(doc, &mut cursor)?;
    Ok(cursor.into_inner())
}

pub fn write_hwpx_writer<W: Write + Seek>(doc: &Document, writer: W) -> Result<()> {
    let parts = build_package_parts(doc);
    let mut zip = ZipWriter::new(writer);

    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    // KS X 6101 / OCF requirement: `mimetype` MUST be first and Stored (uncompressed)
    zip.start_file("mimetype", stored)?;
    zip.write_all(parts.mimetype.as_bytes())?;

    let files = [
        ("version.xml", parts.version_xml.as_bytes()),
        ("META-INF/container.xml", parts.container_xml.as_bytes()),
        ("META-INF/manifest.xml", parts.manifest_xml.as_bytes()),
        ("META-INF/container.rdf", parts.container_rdf.as_bytes()),
        ("settings.xml", parts.settings_xml.as_bytes()),
        ("Contents/content.hpf", parts.content_hpf.as_bytes()),
        ("Contents/header.xml", parts.header_xml.as_bytes()),
        ("Contents/section0.xml", parts.section0_xml.as_bytes()),
        ("Preview/PrvText.txt", parts.preview_text.as_bytes()),
    ];

    for (name, bytes) in files {
        zip.start_file(name, deflated)?;
        zip.write_all(bytes)?;
    }

    for (bin_path, data) in &parts.bin_data {
        zip.start_file(bin_path, stored)?;
        zip.write_all(data)?;
    }

    zip.finish()?;
    Ok(())
}

pub(super) fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub(super) fn write_text_element(xml: &mut String, text: &str) {
    if text.is_empty() {
        xml.push_str("<hp:t/>");
        return;
    }
    xml.push_str("<hp:t>");
    for (idx, line) in text.split('\n').enumerate() {
        if idx > 0 {
            xml.push_str("<hp:lineBreak/>");
        }
        xml.push_str(&xml_escape(line));
    }
    xml.push_str("</hp:t>");
}
