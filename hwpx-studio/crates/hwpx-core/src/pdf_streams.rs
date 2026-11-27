use std::io::{Read, Write};

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;

pub struct PdfImageXObj {
    pub width: u32,
    pub height: u32,
    pub color_space: &'static str,
    pub filter: &'static str,
    pub data: Vec<u8>,
}

pub fn decode_image_for_pdf(bytes: &[u8]) -> Option<PdfImageXObj> {
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        decode_png_to_pdf_xobj(bytes)
    } else if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        decode_jpeg_to_pdf_xobj(bytes)
    } else {
        None
    }
}

fn decode_jpeg_to_pdf_xobj(bytes: &[u8]) -> Option<PdfImageXObj> {
    let mut i = 2usize;
    while i + 4 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD8 || marker == 0xD9 || marker == 0x00 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if matches!(marker, 0xC0 | 0xC1 | 0xC2 | 0xC3 | 0xC5 | 0xC6 | 0xC7 | 0xC9 | 0xCA | 0xCB)
            && i + 7 <= bytes.len()
        {
            let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]) as u32;
            let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
            let comp = *bytes.get(i + 7).unwrap_or(&3);
            let cs = if comp == 1 { "/DeviceGray" } else if comp == 4 { "/DeviceCMYK" } else { "/DeviceRGB" };
            if w > 0 && h > 0 {
                return Some(PdfImageXObj {
                    width: w,
                    height: h,
                    color_space: cs,
                    filter: "/DCTDecode",
                    data: bytes.to_vec(),
                });
            }
        }
        if seg_len < 2 {
            break;
        }
        i += seg_len;
    }
    None
}

fn decode_png_to_pdf_xobj(bytes: &[u8]) -> Option<PdfImageXObj> {
    let mut pos = 8usize;
    let (mut w, mut h, mut bit_depth, mut color_type) = (0u32, 0u32, 0u8, 0u8);
    let mut idat = Vec::new();
    let mut palette: Vec<[u8; 3]> = Vec::new();

    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]) as usize;
        let kind = &bytes[pos + 4..pos + 8];
        let data_end = pos + 8 + len;
        if data_end + 4 > bytes.len() {
            break;
        }
        let chunk = &bytes[pos + 8..data_end];
        if kind == b"IHDR" && chunk.len() >= 13 {
            w = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            h = u32::from_be_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
            bit_depth = chunk[8];
            color_type = chunk[9];
        } else if kind == b"PLTE" {
            for c in chunk.chunks_exact(3) {
                palette.push([c[0], c[1], c[2]]);
            }
        } else if kind == b"IDAT" {
            idat.extend_from_slice(chunk);
        } else if kind == b"IEND" {
            break;
        }
        pos = data_end + 4;
    }
    if w == 0 || h == 0 || bit_depth != 8 || idat.is_empty() {
        return None;
    }
    let bpp: usize = match color_type {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => return None,
    };
    let mut dec = ZlibDecoder::new(idat.as_slice());
    let mut raw = Vec::new();
    dec.read_to_end(&mut raw).ok()?;
    let stride = (w as usize) * bpp;
    let row_bytes = stride + 1;
    if raw.len() < row_bytes * (h as usize) {
        return None;
    }

    let mut rgb = Vec::with_capacity((w as usize) * (h as usize) * 3);
    let mut prev_row = vec![0u8; stride];
    let mut cur_row = vec![0u8; stride];
    for y in 0..h as usize {
        let off = y * row_bytes;
        let filter = raw[off];
        let src = &raw[off + 1..off + 1 + stride];
        for x in 0..stride {
            let a = if x >= bpp { cur_row[x - bpp] } else { 0 };
            let b = prev_row[x];
            let c = if x >= bpp { prev_row[x - bpp] } else { 0 };
            cur_row[x] = match filter {
                0 => src[x],
                1 => src[x].wrapping_add(a),
                2 => src[x].wrapping_add(b),
                3 => src[x].wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => src[x].wrapping_add(paeth(a, b, c)),
                _ => src[x],
            };
        }
        match color_type {
            0 => {
                for &g in &cur_row {
                    rgb.extend_from_slice(&[g, g, g]);
                }
            }
            2 => rgb.extend_from_slice(&cur_row),
            3 => {
                for &idx in &cur_row {
                    let c = palette.get(idx as usize).copied().unwrap_or([255, 255, 255]);
                    rgb.extend_from_slice(&c);
                }
            }
            4 => {
                for px in cur_row.chunks_exact(2) {
                    let g = blend_white(px[0], px[1]);
                    rgb.extend_from_slice(&[g, g, g]);
                }
            }
            6 => {
                for px in cur_row.chunks_exact(4) {
                    rgb.push(blend_white(px[0], px[3]));
                    rgb.push(blend_white(px[1], px[3]));
                    rgb.push(blend_white(px[2], px[3]));
                }
            }
            _ => {}
        }
        prev_row.copy_from_slice(&cur_row);
    }

    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(&rgb).ok()?;
    let compressed = enc.finish().ok()?;
    Some(PdfImageXObj {
        width: w,
        height: h,
        color_space: "/DeviceRGB",
        filter: "/FlateDecode",
        data: compressed,
    })
}

fn blend_white(fg: u8, alpha: u8) -> u8 {
    let a = alpha as u16;
    ((fg as u16 * a + 255 * (255 - a) + 127) / 255) as u8
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let (ai, bi, ci) = (a as i16, b as i16, c as i16);
    let p = ai + bi - ci;
    let (pa, pb, pc) = ((p - ai).abs(), (p - bi).abs(), (p - ci).abs());
    if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c }
}

pub fn assemble_pdf_with_images(
    page_streams: &[String],
    images: &[PdfImageXObj],
    page_w: f32,
    page_h: f32,
) -> Vec<u8> {
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets: Vec<usize> = vec![0];

    let push_obj = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        offsets.push(out.len());
        out.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };

    let n_pages = page_streams.len();
    let first_img_id = 5usize;
    let first_page_id = first_img_id + images.len();
    let kids: String = (0..n_pages).map(|i| format!("{} 0 R", first_page_id + i * 2)).collect::<Vec<_>>().join(" ");

    push_obj(&mut out, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    push_obj(&mut out, &mut offsets, 2, format!("<< /Type /Pages /Kids [ {kids} ] /Count {n_pages} >>").as_bytes());
    push_obj(&mut out, &mut offsets, 3, b"<< /Type /Font /Subtype /Type0 /BaseFont /HYGoThic-Medium /Encoding /UniKS-UTF16-H /DescendantFonts [4 0 R] >>");
    push_obj(&mut out, &mut offsets, 4, b"<< /Type /Font /Subtype /CIDFontType0 /BaseFont /HYGoThic-Medium /CIDSystemInfo << /Registry (Adobe) /Ordering (Korea1) /Supplement 2 >> /DW 1000 >>");

    let mut xobj_entries = String::new();
    for (idx, img) in images.iter().enumerate() {
        let obj_id = first_img_id + idx;
        xobj_entries.push_str(&format!("/Im{} {} 0 R ", idx + 1, obj_id));
        let mut body = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace {} /BitsPerComponent 8 /Filter {} /Length {} >>\nstream\n",
            img.width, img.height, img.color_space, img.filter, img.data.len()
        ).into_bytes();
        body.extend_from_slice(&img.data);
        body.extend_from_slice(b"\nendstream");
        push_obj(&mut out, &mut offsets, obj_id, &body);
    }
    let xobj_dict = if xobj_entries.is_empty() {
        String::new()
    } else {
        format!(" /XObject << {xobj_entries}>>")
    };

    for (i, stream) in page_streams.iter().enumerate() {
        let page_id = first_page_id + i * 2;
        let content_id = page_id + 1;
        let pbody = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << /F1 3 0 R >>{xobj_dict} >> /Contents {content_id} 0 R >>",
            page_w, page_h
        );
        push_obj(&mut out, &mut offsets, page_id, pbody.as_bytes());
        let cbody = format!("<< /Length {} >>\nstream\n{stream}endstream", stream.len());
        push_obj(&mut out, &mut offsets, content_id, cbody.as_bytes());
    }

    let xref_pos = out.len();
    let total_objs = offsets.len();
    out.extend_from_slice(format!("xref\n0 {total_objs}\n0000000000 65535 f \n").as_bytes());
    for &off in &offsets[1..] {
        out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {total_objs} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n").as_bytes());
    out
}

pub fn encode_utf16be_hex(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 4 + 2);
    out.push('<');
    for u in s.encode_utf16() {
        out.push_str(&format!("{u:04X}"));
    }
    out.push('>');
    out
}

pub fn parse_rgb(hex: &str) -> (f32, f32, f32) {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
        }
    }
    (0.0, 0.0, 0.0)
}
