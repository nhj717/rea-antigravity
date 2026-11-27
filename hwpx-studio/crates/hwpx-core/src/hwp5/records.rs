use std::io::Read;

use flate2::read::DeflateDecoder;

use crate::error::{HwpxError, Result};
use crate::model::Metadata;

use super::Hwp5Header;

// Public HWP 5.0 Record Tag IDs (HWPTAG_BEGIN = 0x10)
pub(super) const HWPTAG_ID_MAPPINGS: u16 = 0x11;
pub(super) const HWPTAG_BIN_DATA: u16 = 0x12;
pub(super) const HWPTAG_FACE_NAME: u16 = 0x13;
pub(super) const HWPTAG_BORDER_FILL: u16 = 0x14;
pub(super) const HWPTAG_CHAR_SHAPE: u16 = 0x15;
pub(super) const HWPTAG_PARA_SHAPE: u16 = 0x19;

pub(super) const HWPTAG_PARA_HEADER: u16 = 0x42;
pub(super) const HWPTAG_PARA_TEXT: u16 = 0x43;
pub(super) const HWPTAG_PARA_CHAR_SHAPE: u16 = 0x44;
pub(super) const HWPTAG_CTRL_HEADER: u16 = 0x47;
pub(super) const HWPTAG_LIST_HEADER: u16 = 0x48;
pub(super) const HWPTAG_PAGE_DEF: u16 = 0x49;
pub(super) const HWPTAG_TABLE: u16 = 0x4D;
pub(super) const HWPTAG_SHAPE_COMPONENT_PICTURE: u16 = 0x55;

#[derive(Debug, Clone)]
pub(super) struct HwpRecord<'a> {
    pub(super) tag_id: u16,
    pub(super) level: u16,
    pub(super) data: &'a [u8],
}

pub(super) fn u16_le(b: &[u8], off: usize) -> Option<u16> {
    let s = b.get(off..off + 2)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

pub(super) fn u32_le(b: &[u8], off: usize) -> Option<u32> {
    let s = b.get(off..off + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

pub(super) fn i32_le(b: &[u8], off: usize) -> Option<i32> {
    let s = b.get(off..off + 4)?;
    Some(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Parses OLE2 Property Set stream (`\x05HwpSummaryInformation`) for Title/Subject/Author/Keywords.
pub(crate) fn parse_hwp_summary_info(data: &[u8], meta: &mut Metadata) {
    // PropertySetStream header is 28 bytes + at least 1 FormatID/Offset pair (20 bytes)
    if data.len() < 48 {
        return;
    }
    let sec_off = u32_le(data, 44).unwrap_or(0) as usize;
    if sec_off + 8 > data.len() {
        return;
    }
    let prop_cnt = u32_le(data, sec_off + 4).unwrap_or(0) as usize;
    for i in 0..prop_cnt.min(64) {
        let entry_off = sec_off + 8 + i * 8;
        let Some(pid) = u32_le(data, entry_off) else { break };
        let Some(rel_off) = u32_le(data, entry_off + 4) else { break };
        let val_off = sec_off + rel_off as usize;
        if val_off + 8 > data.len() {
            continue;
        }
        let vt = u32_le(data, val_off).unwrap_or(0);
        let text = if vt == 31 {
            // VT_LPWSTR (UTF-16LE character count including null)
            let cnt = u32_le(data, val_off + 4).unwrap_or(0) as usize;
            let byte_len = cnt.saturating_mul(2);
            if val_off + 8 + byte_len <= data.len() {
                decode_utf16le(&data[val_off + 8..val_off + 8 + byte_len])
                    .trim_end_matches('\0')
                    .trim()
                    .to_string()
            } else {
                String::new()
            }
        } else if vt == 30 {
            // VT_LPSTR (UTF-8 / ASCII byte count)
            let cnt = u32_le(data, val_off + 4).unwrap_or(0) as usize;
            if val_off + 8 + cnt <= data.len() {
                String::from_utf8_lossy(&data[val_off + 8..val_off + 8 + cnt])
                    .trim_end_matches('\0')
                    .trim()
                    .to_string()
            } else {
                String::new()
            }
        } else {
            String::new()
        };
        if text.is_empty() {
            continue;
        }
        match pid {
            2 => meta.title = text,
            3 => meta.subject = text,
            4 => meta.creator = text,
            5 => meta.keywords = text,
            _ => {}
        }
    }
}

pub(super) fn colorref_to_hex(cr: u32) -> String {
    let r = cr & 0xFF;
    let g = (cr >> 8) & 0xFF;
    let b = (cr >> 16) & 0xFF;
    format!("#{r:02X}{g:02X}{b:02X}")
}

pub(super) fn parse_file_header(data: &[u8]) -> Result<Hwp5Header> {
    if data.len() < 40 || &data[..17] != b"HWP Document File" {
        return Err(HwpxError::InvalidPackage(
            "Invalid HWP 5.0 FileHeader stream (missing 'HWP Document File' signature)".to_string(),
        ));
    }
    let ver = u32_le(data, 32).unwrap_or(0);
    let flags = u32_le(data, 36).unwrap_or(0);
    Ok(Hwp5Header {
        version: (
            ((ver >> 24) & 0xFF) as u8,
            ((ver >> 16) & 0xFF) as u8,
            ((ver >> 8) & 0xFF) as u8,
            (ver & 0xFF) as u8,
        ),
        compressed: (flags & 0x01) != 0,
        encrypted: (flags & 0x02) != 0,
        distribution: (flags & 0x04) != 0,
        drm: (flags & 0x10) != 0,
    })
}

pub(super) fn maybe_decompress(raw: &[u8], compressed: bool) -> Result<Vec<u8>> {
    if !compressed {
        return Ok(raw.to_vec());
    }
    let mut dec = DeflateDecoder::new(raw);
    let mut out = Vec::new();
    dec.read_to_end(&mut out).map_err(|e| {
        HwpxError::InvalidPackage(format!("HWP 5.0 deflate decompression failed: {e}"))
    })?;
    Ok(out)
}

pub(super) fn parse_records(bytes: &[u8]) -> Vec<HwpRecord<'_>> {
    let mut records = Vec::new();
    let mut pos = 0usize;
    while pos + 4 <= bytes.len() {
        let hdr = u32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]);
        pos += 4;
        let tag_id = (hdr & 0x3FF) as u16;
        let level = ((hdr >> 10) & 0x3FF) as u16;
        let mut size = ((hdr >> 20) & 0xFFF) as usize;
        if size == 0xFFF {
            let Some(ext) = u32_le(bytes, pos) else {
                break;
            };
            pos += 4;
            size = ext as usize;
        }
        if pos + size > bytes.len() {
            break;
        }
        records.push(HwpRecord {
            tag_id,
            level,
            data: &bytes[pos..pos + size],
        });
        pos += size;
    }
    records
}

pub(super) fn decode_utf16le(bytes: &[u8]) -> String {
    let mut units = Vec::with_capacity(bytes.len() / 2);
    for ch in bytes.chunks_exact(2) {
        let u = u16::from_le_bytes([ch[0], ch[1]]);
        if u == 0 {
            break;
        }
        units.push(u);
    }
    String::from_utf16_lossy(&units)
}
