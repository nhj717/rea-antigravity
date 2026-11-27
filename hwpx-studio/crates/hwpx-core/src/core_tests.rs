#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn roundtrip_korean_and_tables_and_textbox() {
        let original = Document::new_sample();
        let bytes = write_hwpx_bytes(&original).expect("write hwpx");

        let summary = inspect_hwpx_bytes(&bytes).expect("inspect hwpx");
        assert_eq!(summary.mimetype.as_deref(), Some("application/hwp+zip"));
        assert!(summary.mimetype_first_and_stored);
        assert!(summary.entries.iter().any(|e| e.name == "Contents/header.xml"));
        assert!(summary.entries.iter().any(|e| e.name == "Contents/section0.xml"));

        let parsed = read_hwpx_bytes(&bytes).expect("read hwpx");
        assert_eq!(parsed.metadata.title, original.metadata.title);
        assert_eq!(parsed.page.header_text, "야채한글 문서");
        assert_eq!(parsed.blocks.len(), original.blocks.len());

        match &parsed.blocks[0] {
            Block::Paragraph(p) => {
                assert_eq!(p.heading, HeadingLevel::H1);
                assert_eq!(p.plain_text(), "야채한글 (HWPX) 문서 편집기");
                assert!(p.primary_style().bold);
            }
            _ => panic!("Expected H1 paragraph"),
        }

        match &parsed.blocks[3] {
            Block::Table(tbl) => {
                assert_eq!(tbl.row_count(), 4);
                assert_eq!(tbl.col_count(), 3);
                assert_eq!(tbl.rows[0].cells[0].text, "구분");
                assert!(tbl.rows[0].cells[0].is_header);
            }
            _ => panic!("Expected table"),
        }

        match &parsed.blocks[4] {
            Block::TextBox(tb) => {
                assert!(tb.title.contains("안내"));
            }
            _ => panic!("Expected textbox"),
        }
    }

    #[test]
    fn pii_scan_and_mask_and_proofreading() {
        let mut doc = Document::empty();
        doc.blocks = vec![Block::Paragraph(Paragraph::new_text(
            "연락처 010-1234-5678 주민번호 900101-1234567 이메일 test@example.com  테스트",
        ))];
        let findings = scan_sensitive_info(&doc);
        assert_eq!(findings.len(), 3);
        let masked = mask_sensitive_info(&mut doc);
        assert_eq!(masked, 3);
        let text = doc.plain_text();
        assert!(text.contains("900101-*******"));
        assert!(text.contains("010-****-5678"));
        assert!(text.contains("te***@example.com"));

        let issues = check_proofreading(&doc);
        assert!(!issues.is_empty());
    }

    #[test]
    fn markdown_roundtrip_and_html_export() {
        let md = "# 제목 테스트\n\n본문 문단입니다.\n\n| 이름 | 설명 |\n| --- | --- |\n| HWPX | XML 기반 |\n";
        let doc = from_markdown(md, "테스트");
        assert_eq!(doc.blocks.len(), 3);
        let bytes = write_hwpx_bytes(&doc).expect("write");
        let parsed = read_hwpx_bytes(&bytes).expect("read");
        let md_out = to_markdown(&parsed);
        assert!(md_out.contains("# 제목 테스트"));
        assert!(md_out.contains("본문 문단입니다."));
        assert!(md_out.contains("| HWPX | XML 기반 |"));

        let html = to_html(&parsed);
        assert!(html.contains("<h1 "));
        assert!(html.contains("</h1>"));
        assert!(html.contains("<table>"));
    }

    #[test]
    fn inline_rich_spans_and_split_merge() {
        let mut p = Paragraph::new_text("안녕하세요 야채한글 문서입니다");
        // Bold only "야채한글" (chars 6..10)
        p.apply_style_to_char_range(6, 10, |st| {
            st.bold = true;
            st.text_color = "#2B7CD3".to_string();
        });
        assert_eq!(p.runs.len(), 3);
        assert_eq!(p.runs[0].text, "안녕하세요 ");
        assert!(!p.runs[0].style.bold);
        assert_eq!(p.runs[1].text, "야채한글");
        assert!(p.runs[1].style.bold);
        assert_eq!(p.runs[2].text, " 문서입니다");

        // Edit inside preserving surrounding bold run
        p.update_text_preserving_runs("안녕하세요 야채한글 2018 문서입니다");
        assert!(p.runs.iter().any(|r| r.text.contains("야채한글") && r.style.bold));

        // Split & merge roundtrip
        let (mut left, right) = p.split_at_char(10);
        assert_eq!(left.plain_text(), "안녕하세요 야채한글");
        assert_eq!(right.plain_text(), " 2018 문서입니다");
        left.append_paragraph(right);
        assert_eq!(left.plain_text(), "안녕하세요 야채한글 2018 문서입니다");
    }

    #[test]
    fn table_merge_split_and_formulas() {
        let mut tbl = Table::new(4, 3);
        tbl.rows[1].cells[1].text = "10,000".to_string();
        tbl.rows[2].cells[1].text = "25,000".to_string();
        let (sum, count) = tbl.column_numbers(1, Some(3));
        assert_eq!(count, 2);
        assert!((sum - 35000.0).abs() < 1e-6);
        assert_eq!(format_korean_number(sum), "35,000");

        assert!(tbl.merge_right(0, 0));
        assert_eq!(tbl.rows[0].cells[0].col_span, 2);
        assert!(tbl.rows[0].cells[1].hidden);

        assert!(tbl.split_cell(0, 0));
        assert_eq!(tbl.rows[0].cells[0].col_span, 1);
        assert!(!tbl.rows[0].cells[1].hidden);
    }

    #[test]
    fn detects_legacy_hwp5_magic() {
        let fake_ole2 = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1, 0x00, 0x00];
        assert_eq!(detect_format(&fake_ole2), DetectedFormat::Hwp5Ole2);
        let err = read_hwpx_bytes(&fake_ole2).unwrap_err();
        assert!(matches!(err, HwpxError::LegacyHwp5Detected(_)));
    }

    #[test]
    fn parses_real_hwp5_ole2_compressed_paragraphs_runs_and_tables() {
        use flate2::write::DeflateEncoder;
        use flate2::Compression;
        use std::io::Write;

        fn push_rec(buf: &mut Vec<u8>, tag_id: u16, level: u16, payload: &[u8]) {
            let hdr: u32 = (tag_id as u32 & 0x3FF)
                | ((level as u32 & 0x3FF) << 10)
                | ((payload.len().min(0xFFF) as u32) << 20);
            buf.extend_from_slice(&hdr.to_le_bytes());
            if payload.len() >= 0xFFF {
                buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            }
            buf.extend_from_slice(payload);
        }

        fn deflate_raw(data: &[u8]) -> Vec<u8> {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(data).unwrap();
            enc.finish().unwrap()
        }

        // 1. FileHeader (256 bytes, v5.0.3.0, compressed flag = 0x01)
        let mut fh = vec![0u8; 256];
        fh[..17].copy_from_slice(b"HWP Document File");
        fh[32..36].copy_from_slice(&0x0500_0300u32.to_le_bytes());
        fh[36..40].copy_from_slice(&0x0000_0001u32.to_le_bytes());

        // 2. DocInfo: FaceName + 2 CharShapes (normal 10.5pt black; bold 18pt #2B7CD3) + ParaShape (Center)
        let mut doc_info = Vec::new();
        let mut face = vec![0u8; 3];
        let fname_u16: Vec<u16> = "함초롬바탕".encode_utf16().collect();
        face[1..3].copy_from_slice(&(fname_u16.len() as u16).to_le_bytes());
        for u in fname_u16 {
            face.extend_from_slice(&u.to_le_bytes());
        }
        push_rec(&mut doc_info, 0x13, 0, &face);

        let make_cs = |size_hu: i32, bold: bool, colorref: u32| -> Vec<u8> {
            let mut b = vec![0u8; 72];
            b[14..21].fill(100);
            b[42..46].copy_from_slice(&size_hu.to_le_bytes());
            let attr: u32 = if bold { 0x02 } else { 0x00 };
            b[46..50].copy_from_slice(&attr.to_le_bytes());
            b[52..56].copy_from_slice(&colorref.to_le_bytes());
            b[60..64].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // no shade
            b
        };
        push_rec(&mut doc_info, 0x15, 0, &make_cs(1050, false, 0x0000_0000));
        // COLORREF for #2B7CD3 (R=0x2B, G=0x7C, B=0xD3) is 0x00D37C2B
        push_rec(&mut doc_info, 0x15, 0, &make_cs(1800, true, 0x00D3_7C2B));

        let mut ps = vec![0u8; 48];
        ps[0..4].copy_from_slice(&(3u32 << 2).to_le_bytes()); // Center alignment
        ps[44..48].copy_from_slice(&160i32.to_le_bytes());
        push_rec(&mut doc_info, 0x19, 0, &ps);

        // 3. BodyText/Section0: Paragraph with 2 runs + 2x2 Table
        let mut sec0 = Vec::new();
        let para_hdr = vec![0u8; 22];
        push_rec(&mut sec0, 0x42, 0, &para_hdr);

        // Paragraph text: "한글 5.0 야채한글" (chars 0..7 normal, 7..11 bold blue)
        let mut ptxt = Vec::new();
        for u in "한글 5.0 야채한글".encode_utf16() {
            ptxt.extend_from_slice(&u.to_le_bytes());
        }
        ptxt.extend_from_slice(&13u16.to_le_bytes()); // para end
        push_rec(&mut sec0, 0x43, 1, &ptxt);

        let mut pcs = Vec::new();
        pcs.extend_from_slice(&0u32.to_le_bytes());
        pcs.extend_from_slice(&0u32.to_le_bytes());
        pcs.extend_from_slice(&7u32.to_le_bytes());
        pcs.extend_from_slice(&1u32.to_le_bytes());
        push_rec(&mut sec0, 0x44, 1, &pcs);

        // Table (2x2) under CTRL_HEADER(" lbt")
        push_rec(&mut sec0, 0x47, 1, b" lbt");
        let mut tbl_rec = vec![0u8; 16];
        tbl_rec[4..6].copy_from_slice(&2u16.to_le_bytes());
        tbl_rec[6..8].copy_from_slice(&2u16.to_le_bytes());
        push_rec(&mut sec0, 0x4D, 2, &tbl_rec);

        for (r, c, label) in [
            (0u16, 0u16, "항목"),
            (0, 1, "내용"),
            (1, 0, "표준"),
            (1, 1, "HWP 5.0"),
        ] {
            let mut lh = vec![0u8; 16];
            lh[0..2].copy_from_slice(&1u16.to_le_bytes());
            lh[8..10].copy_from_slice(&c.to_le_bytes());
            lh[10..12].copy_from_slice(&r.to_le_bytes());
            lh[12..14].copy_from_slice(&1u16.to_le_bytes());
            push_rec(&mut sec0, 0x48, 2, &lh);
            push_rec(&mut sec0, 0x42, 3, &para_hdr);
            let mut ctxt = Vec::new();
            for u in label.encode_utf16() {
                ctxt.extend_from_slice(&u.to_le_bytes());
            }
            push_rec(&mut sec0, 0x43, 4, &ctxt);
        }

        let di_z = deflate_raw(&doc_info);
        let s0_z = deflate_raw(&sec0);
        let hwp_bytes = cfb::build_test_cfb(&[
            ("FileHeader", &fh),
            ("DocInfo", &di_z),
            ("BodyText/Section0", &s0_z),
        ]);

        let summary = inspect_hwp5_bytes(&hwp_bytes).expect("inspect hwp5");
        assert!(summary.mimetype.as_deref().unwrap_or("").contains("HWP 5.0.3.0"));
        assert_eq!(summary.entries.len(), 3);

        let doc = read_document_bytes(&hwp_bytes).expect("read hwp5");
        assert!(doc.blocks.len() >= 2);
        match &doc.blocks[0] {
            Block::Paragraph(p) => {
                assert_eq!(p.plain_text(), "한글 5.0 야채한글");
                assert_eq!(p.alignment, Alignment::Center);
                assert_eq!(p.runs.len(), 2);
                assert_eq!(p.runs[0].text, "한글 5.0 ");
                assert!(!p.runs[0].style.bold);
                assert_eq!(p.runs[1].text, "야채한글");
                assert!(p.runs[1].style.bold);
                assert_eq!(p.runs[1].style.text_color, "#2B7CD3");
            }
            other => panic!("Expected paragraph, got {other:?}"),
        }
        match &doc.blocks[1] {
            Block::Table(t) => {
                assert_eq!(t.row_count(), 2);
                assert_eq!(t.col_count(), 2);
                assert_eq!(t.rows[0].cells[0].text, "항목");
                assert_eq!(t.rows[1].cells[1].text, "HWP 5.0");
            }
            other => panic!("Expected table, got {other:?}"),
        }

        // Convert HWP 5.0 -> KS X 6101 HWPX and read back!
        let hwpx_out = write_hwpx_bytes(&doc).expect("convert hwp5 -> hwpx");
        let reparsed = read_hwpx_bytes(&hwpx_out).expect("reparse hwpx");
        assert_eq!(reparsed.plain_text().contains("한글 5.0 야채한글"), true);
        assert_eq!(reparsed.plain_text().contains("HWP 5.0"), true);
    }

    #[test]
    fn paragraph_alignment_and_margin_roundtrip() {
        let mut doc = Document::empty();
        let mut p_left = Paragraph::new_text("왼쪽 정렬 문단");
        p_left.alignment = Alignment::Left;
        p_left.first_line_indent_pt = 16.0;
        p_left.indent_level = 2;
        p_left.space_before_pt = 8.0;
        p_left.space_after_pt = 12.0;

        let mut p_center = Paragraph::new_text("가운데 정렬 문단");
        p_center.alignment = Alignment::Center;

        let mut p_right = Paragraph::new_text("오른쪽 정렬 문단");
        p_right.alignment = Alignment::Right;

        let mut p_justify = Paragraph::new_text("양쪽 정렬 문단입니다. 긴 본문 줄 맞춤 테스트.");
        p_justify.alignment = Alignment::Justify;

        doc.blocks = vec![
            Block::Paragraph(p_left),
            Block::Paragraph(p_center),
            Block::Paragraph(p_right),
            Block::Paragraph(p_justify),
        ];

        let bytes = write_hwpx_bytes(&doc).expect("write hwpx");
        let parsed = read_hwpx_bytes(&bytes).expect("read hwpx");
        assert_eq!(parsed.blocks.len(), 4);

        match &parsed.blocks[0] {
            Block::Paragraph(p) => {
                assert_eq!(p.alignment, Alignment::Left);
                assert_eq!(p.indent_level, 2);
                assert!((p.first_line_indent_pt - 16.0).abs() < 0.2);
                assert!((p.space_before_pt - 8.0).abs() < 0.2);
                assert!((p.space_after_pt - 12.0).abs() < 0.2);
            }
            _ => panic!("Expected left para"),
        }
        match &parsed.blocks[1] {
            Block::Paragraph(p) => assert_eq!(p.alignment, Alignment::Center),
            _ => panic!("Expected center para"),
        }
        match &parsed.blocks[2] {
            Block::Paragraph(p) => assert_eq!(p.alignment, Alignment::Right),
            _ => panic!("Expected right para"),
        }
        match &parsed.blocks[3] {
            Block::Paragraph(p) => assert_eq!(p.alignment, Alignment::Justify),
            _ => panic!("Expected justify para"),
        }
    }

    #[test]
    fn hwpunit_zero_and_negative_hanging_and_right_indent_roundtrip() {
        assert_eq!(pt_to_hwpunit(0.0), 0);
        assert_eq!(pt_to_hwpunit(-5.0), 0);
        assert_eq!(pt_to_hwpunit(10.5), 1050);
        assert_eq!(pt_to_hwpunit_signed(-15.0), -1500);
        assert_eq!(pt_to_hwpunit_signed(0.0), 0);
        assert!((hwpunit_to_pt_signed(-1500) - (-15.0)).abs() < 1e-4);

        let mut doc = Document::empty();
        let mut p_hang = Paragraph::new_text("내어쓰기 및 오른쪽 여백 문단");
        p_hang.first_line_indent_pt = -15.0;
        p_hang.right_indent_pt = 24.0;
        p_hang.indent_level = 1;
        doc.blocks = vec![Block::Paragraph(p_hang), Block::Paragraph(Paragraph::new_text("기본 문단"))];

        let parts = build_package_parts(&doc);
        assert!(!parts.header_xml.contains("HwpUnitChar"));
        assert!(parts.header_xml.contains("<hc:intent value=\"-1500\" unit=\"HWPUNIT\"/>"));
        assert!(parts.header_xml.contains("<hc:right value=\"2400\" unit=\"HWPUNIT\"/>"));
        assert!(parts.header_xml.contains("<hc:intent value=\"0\" unit=\"HWPUNIT\"/>"));

        let bytes = write_hwpx_bytes(&doc).expect("write hwpx");
        let parsed = read_hwpx_bytes(&bytes).expect("read hwpx");
        match &parsed.blocks[0] {
            Block::Paragraph(p) => {
                assert!((p.first_line_indent_pt - (-15.0)).abs() < 0.1);
                assert!((p.right_indent_pt - 24.0).abs() < 0.1);
                assert_eq!(p.indent_level, 1);
            }
            other => panic!("Expected paragraph, got {other:?}"),
        }
        match &parsed.blocks[1] {
            Block::Paragraph(p) => {
                assert!(p.first_line_indent_pt.abs() < 0.01);
                assert!(p.right_indent_pt.abs() < 0.01);
            }
            other => panic!("Expected paragraph, got {other:?}"),
        }
    }

    #[test]
    fn all_six_alignments_and_split_preserve_roundtrip() {
        let variants = [
            Alignment::Justify,
            Alignment::Left,
            Alignment::Center,
            Alignment::Right,
            Alignment::Distribute,
            Alignment::Divide,
        ];
        let mut doc = Document::empty();
        doc.blocks = variants
            .iter()
            .map(|&a| {
                let mut p = Paragraph::new_text(format!("{} 테스트", a.label()));
                p.alignment = a;
                Block::Paragraph(p)
            })
            .collect();

        let parts = build_package_parts(&doc);
        assert!(parts.header_xml.contains("horizontal=\"DISTRIBUTE\""));
        assert!(parts.header_xml.contains("horizontal=\"DISTRIBUTE_SPACE\""));

        let bytes = write_hwpx_bytes(&doc).expect("write hwpx");
        let parsed = read_hwpx_bytes(&bytes).expect("read hwpx");
        assert_eq!(parsed.blocks.len(), variants.len());
        for (idx, &expected) in variants.iter().enumerate() {
            match &parsed.blocks[idx] {
                Block::Paragraph(p) => assert_eq!(p.alignment, expected),
                other => panic!("Expected paragraph at {idx}, got {other:?}"),
            }
        }

        // Body paragraph split_at_char preserves alignment (including at end)
        let mut body_center = Paragraph::new_text("가운데 문단");
        body_center.alignment = Alignment::Distribute;
        let (left, right) = body_center.split_at_char(6);
        assert_eq!(left.alignment, Alignment::Distribute);
        assert_eq!(right.alignment, Alignment::Distribute);
    }

    #[test]
    fn table_cell_and_object_alignments_roundtrip() {
        let mut tbl = Table::new(3, 3);
        assert_eq!(tbl.rows[0].cells[0].alignment, Alignment::Center);
        assert_eq!(tbl.rows[0].cells[0].vert_align, VertAlign::Middle);
        assert_eq!(tbl.rows[1].cells[0].alignment, Alignment::Left);

        tbl.rows[1].cells[0].text = "좌상".to_string();
        tbl.rows[1].cells[0].alignment = Alignment::Left;
        tbl.rows[1].cells[0].vert_align = VertAlign::Top;

        tbl.rows[1].cells[1].text = "중중".to_string();
        tbl.rows[1].cells[1].alignment = Alignment::Center;
        tbl.rows[1].cells[1].vert_align = VertAlign::Middle;

        tbl.rows[1].cells[2].text = "우하".to_string();
        tbl.rows[1].cells[2].alignment = Alignment::Right;
        tbl.rows[1].cells[2].vert_align = VertAlign::Bottom;

        tbl.rows[2].cells[0].text = "배분".to_string();
        tbl.rows[2].cells[0].alignment = Alignment::Distribute;
        tbl.rows[2].cells[0].vert_align = VertAlign::Bottom;

        tbl.rows[2].cells[1].text = "나눔".to_string();
        tbl.rows[2].cells[1].alignment = Alignment::Divide;
        tbl.rows[2].cells[1].vert_align = VertAlign::Top;

        let img = ImageBlock {
            id: "image1".to_string(),
            filename: "image1.png".to_string(),
            mime_type: "image/png".to_string(),
            width_mm: 88.0,
            caption: "우측 정렬 그림".to_string(),
            bytes: vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A],
            alignment: BlockAlign::Right,
            wrap_mode: ObjectWrap::TopAndBottom,
        };

        let tb = TextBoxBlock {
            title: "중앙 글상자".to_string(),
            text: "글상자 본문".to_string(),
            border_color: "#15803D".to_string(),
            fill_color: "#F4FBF6".to_string(),
            alignment: Alignment::Center,
            ..Default::default()
        };

        let mut sh = ShapeBlock::new(ShapeKind::RoundedRect, "도형 내부 텍스트");
        sh.alignment = BlockAlign::Left;
        sh.text_alignment = Alignment::Right;
        sh.width_mm = 95.0;
        sh.height_mm = 32.0;

        let mut doc = Document::empty();
        doc.blocks = vec![
            Block::Table(tbl),
            Block::Image(img),
            Block::TextBox(tb),
            Block::Shape(sh),
        ];

        let bytes = write_hwpx_bytes(&doc).expect("write hwpx");
        let parsed = read_hwpx_bytes(&bytes).expect("read hwpx");
        assert_eq!(parsed.blocks.len(), 4);

        match &parsed.blocks[0] {
            Block::Table(t) => {
                assert_eq!(t.rows[0].cells[0].alignment, Alignment::Center);
                assert_eq!(t.rows[1].cells[0].alignment, Alignment::Left);
                assert_eq!(t.rows[1].cells[0].vert_align, VertAlign::Top);
                assert_eq!(t.rows[1].cells[1].alignment, Alignment::Center);
                assert_eq!(t.rows[1].cells[1].vert_align, VertAlign::Middle);
                assert_eq!(t.rows[1].cells[2].alignment, Alignment::Right);
                assert_eq!(t.rows[1].cells[2].vert_align, VertAlign::Bottom);
                assert_eq!(t.rows[2].cells[0].alignment, Alignment::Distribute);
                assert_eq!(t.rows[2].cells[0].vert_align, VertAlign::Bottom);
                assert_eq!(t.rows[2].cells[1].alignment, Alignment::Divide);
                assert_eq!(t.rows[2].cells[1].vert_align, VertAlign::Top);
            }
            other => panic!("Expected table, got {other:?}"),
        }

        match &parsed.blocks[1] {
            Block::Image(i) => {
                assert_eq!(i.alignment, BlockAlign::Right);
                assert_eq!(i.caption, "우측 정렬 그림");
                assert!((i.width_mm - 88.0).abs() < 0.2);
            }
            other => panic!("Expected image, got {other:?}"),
        }

        match &parsed.blocks[2] {
            Block::TextBox(t) => {
                assert_eq!(t.alignment, Alignment::Center);
                assert_eq!(t.title, "중앙 글상자");
                assert_eq!(t.text, "글상자 본문");
                assert_eq!(t.border_color, "#15803D");
            }
            other => panic!("Expected textbox, got {other:?}"),
        }

        match &parsed.blocks[3] {
            Block::Shape(s) => {
                assert_eq!(s.kind, ShapeKind::RoundedRect);
                assert_eq!(s.alignment, BlockAlign::Left);
                assert_eq!(s.text_alignment, Alignment::Right);
                assert_eq!(s.text, "도형 내부 텍스트");
                assert!((s.width_mm - 95.0).abs() < 0.2);
            }
            other => panic!("Expected shape, got {other:?}"),
        }
    }

    #[test]
    fn hwp2018_colors_shade_strikeout_and_borderfill_fidelity() {
        assert_eq!(rgb_to_owpml_bgr_hex("#1B4F72"), "#724F1B");
        assert_eq!(rgb_to_owpml_bgr_hex("#2B7CD3"), "#D37C2B");
        assert_eq!(rgb_to_owpml_bgr_hex("#FEF08A"), "#8AF0FE");
        assert_eq!(rgb_to_owpml_bgr_hex("#E8F1FC"), "#FCF1E8");
        assert_eq!(rgb_to_owpml_bgr_hex("#FFFFFFFF"), "#FFFFFFFF");

        let sample = Document::new_sample();
        let parts = build_package_parts(&sample);
        assert!(parts.version_xml.contains("application=\"YachaeHangul-HWP2018\""));
        assert!(parts.header_xml.contains("shadeColor=\"#FFFFFFFF\""));
        assert!(!parts.header_xml.contains("shadeColor=\"none\""));
        assert!(parts.header_xml.contains("textColor=\"#724F1B\""));
        assert!(parts.header_xml.contains("shadeColor=\"#8AF0FE\""));
        assert!(parts.header_xml.contains("<hc:winBrush faceColor=\"#FFFFFF\" hatchColor=\"#999999\" alpha=\"0\"/>"));
        // Sample has zero strikethrough runs -> no <hh:strikeout tag emitted at all
        assert!(!parts.header_xml.contains("<hh:strikeout"));

        let bytes = write_hwpx_bytes(&sample).expect("write sample");
        let parsed = read_hwpx_bytes(&bytes).expect("read sample");
        match &parsed.blocks[0] {
            Block::Paragraph(p) => {
                assert_eq!(p.runs[0].style.text_color, "#1B4F72");
                assert_eq!(p.runs[0].style.highlight_color, None);
                assert!(!p.runs[0].style.strikethrough);
            }
            other => panic!("Expected H1 paragraph, got {other:?}"),
        }
        match &parsed.blocks[1] {
            Block::Paragraph(p) => {
                assert_eq!(p.runs[1].style.text_color, "#2B7CD3");
                assert_eq!(p.runs[3].style.highlight_color.as_deref(), Some("#FEF08A"));
            }
            other => panic!("Expected body paragraph, got {other:?}"),
        }

        // Strikethrough ON emits <hh:strikeout shape="SOLID".../> and round-trips
        let mut strike_doc = Document::empty();
        let mut sp = Paragraph::new_text("취소선 텍스트");
        sp.runs[0].style.strikethrough = true;
        sp.runs[0].style.text_color = "#DC2626".to_string();
        strike_doc.blocks = vec![Block::Paragraph(sp)];
        let sp_parts = build_package_parts(&strike_doc);
        assert!(sp_parts.header_xml.contains("<hh:strikeout shape=\"SOLID\" color=\"#2626DC\"/>"));
        let sp_parsed = read_hwpx_bytes(&write_hwpx_bytes(&strike_doc).unwrap()).unwrap();
        match &sp_parsed.blocks[0] {
            Block::Paragraph(p) => {
                assert!(p.runs[0].style.strikethrough);
                assert_eq!(p.runs[0].style.text_color, "#DC2626");
            }
            other => panic!("Expected strike paragraph, got {other:?}"),
        }
    }

    #[test]
    fn korean_sort_blocks_and_table_rows() {
        let mut doc = Document::empty();
        doc.blocks = vec![
            Block::Paragraph(Paragraph::new_text("제목 고정")),
            Block::Paragraph(Paragraph::new_text("하늘")),
            Block::Paragraph(Paragraph::new_text("가방")),
            Block::Paragraph(Paragraph::new_text("다람쥐")),
            Block::Paragraph(Paragraph::new_text("나비")),
        ];
        assert_eq!(doc.sort_blocks_range(1, 4, true), 4);
        let texts_asc: Vec<String> = doc.blocks[1..=4]
            .iter()
            .map(|b| match b {
                Block::Paragraph(p) => p.plain_text(),
                _ => String::new(),
            })
            .collect();
        assert_eq!(texts_asc, vec!["가방", "나비", "다람쥐", "하늘"]);

        assert_eq!(doc.sort_blocks_range(1, 4, false), 4);
        let texts_desc: Vec<String> = doc.blocks[1..=4]
            .iter()
            .map(|b| match b {
                Block::Paragraph(p) => p.plain_text(),
                _ => String::new(),
            })
            .collect();
        assert_eq!(texts_desc, vec!["하늘", "다람쥐", "나비", "가방"]);

        let mut tbl = Table::new(4, 2);
        tbl.rows[0].cells[0].text = "이름".to_string();
        tbl.rows[1].cells[0].text = "차세대".to_string();
        tbl.rows[2].cells[0].text = "가나다".to_string();
        tbl.rows[3].cells[0].text = "마바사".to_string();
        assert_eq!(tbl.sort_rows_by_col(0, true), 3);
        assert_eq!(tbl.rows[0].cells[0].text, "이름"); // header row 0 preserved!
        assert_eq!(tbl.rows[1].cells[0].text, "가나다");
        assert_eq!(tbl.rows[2].cells[0].text, "마바사");
        assert_eq!(tbl.rows[3].cells[0].text, "차세대");

        assert_eq!(tbl.sort_rows_by_col(0, false), 3);
        assert_eq!(tbl.rows[0].cells[0].text, "이름");
        assert_eq!(tbl.rows[1].cells[0].text, "차세대");
        assert_eq!(tbl.rows[2].cells[0].text, "마바사");
        assert_eq!(tbl.rows[3].cells[0].text, "가나다");
    }

    #[test]
    fn external_standard_rgb_hwpx_and_shade_none_compatibility() {
        use std::io::{Cursor, Write};
        use zip::write::SimpleFileOptions;
        use zip::{CompressionMethod, ZipWriter};

        let mut doc = Document::empty();
        let mut p = Paragraph::new_text("외부 표준 RGB 문서");
        p.runs[0].style.text_color = "#1B4F72".to_string();
        doc.blocks = vec![Block::Paragraph(p)];
        let parts = build_package_parts(&doc);

        // Simulate a third-party KS X 6101 HWPX using standard #RRGGBB and shadeColor="none"
        let ext_version = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?><hv:HCFVersion xmlns:hv="http://www.hancom.co.kr/hwpml/2011/version" tagetApplication="WORDPROCESSOR" major="5" minor="1" micro="0" buildNumber="0" os="1" xmlVersion="1.5" application="ExternalStandardWriter" appVersion="1, 0, 0, 0"/>"#;
        let ext_header = parts
            .header_xml
            .replace("textColor=\"#724F1B\"", "textColor=\"#1B4F72\"")
            .replace("shadeColor=\"#FFFFFFFF\"", "shadeColor=\"none\"");

        let mut cur = Cursor::new(Vec::new());
        {
            let mut z = ZipWriter::new(&mut cur);
            let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            let deflated =
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            z.start_file("mimetype", stored).unwrap();
            z.write_all(parts.mimetype.as_bytes()).unwrap();
            for (name, data) in [
                ("version.xml", ext_version.as_bytes()),
                ("Contents/content.hpf", parts.content_hpf.as_bytes()),
                ("Contents/header.xml", ext_header.as_bytes()),
                ("Contents/section0.xml", parts.section0_xml.as_bytes()),
            ] {
                z.start_file(name, deflated).unwrap();
                z.write_all(data).unwrap();
            }
            z.finish().unwrap();
        }

        let parsed = read_hwpx_bytes(&cur.into_inner()).expect("read external rgb hwpx");
        match &parsed.blocks[0] {
            Block::Paragraph(rp) => {
                assert_eq!(rp.runs[0].style.text_color, "#1B4F72");
                assert_eq!(rp.runs[0].style.highlight_color, None);
            }
            other => panic!("Expected paragraph, got {other:?}"),
        }
    }

    fn assert_table_grid_valid(tbl: &Table) {
        let rows = tbl.rows.len();
        assert!(rows > 0, "table must have >= 1 row");
        let cols = tbl.col_count();
        assert!(cols > 0, "table must have >= 1 col");
        let mut covered = vec![vec![0usize; cols]; rows];
        for (r, row) in tbl.rows.iter().enumerate() {
            assert_eq!(row.cells.len(), cols, "row {r} length mismatch");
            for (c, cell) in row.cells.iter().enumerate() {
                if cell.hidden {
                    assert_eq!(cell.row_span, 1, "hidden cell ({r},{c}) row_span != 1");
                    assert_eq!(cell.col_span, 1, "hidden cell ({r},{c}) col_span != 1");
                } else {
                    let rs = cell.row_span.max(1) as usize;
                    let cs = cell.col_span.max(1) as usize;
                    assert!(r + rs <= rows, "anchor ({r},{c}) row_span overflows");
                    assert!(c + cs <= cols, "anchor ({r},{c}) col_span overflows");
                    for rr in r..(r + rs) {
                        for cc in c..(c + cs) {
                            covered[rr][cc] += 1;
                            if rr != r || cc != c {
                                assert!(
                                    tbl.rows[rr].cells[cc].hidden,
                                    "cell ({rr},{cc}) covered by ({r},{c}) must be hidden"
                                );
                            }
                        }
                    }
                }
            }
        }
        for (r, row_cov) in covered.iter().enumerate() {
            for (c, &cnt) in row_cov.iter().enumerate() {
                assert_eq!(cnt, 1, "cell ({r},{c}) coverage count must be 1, got {cnt}");
            }
        }
    }

    #[test]
    fn paragraph_rich_range_ops_and_para_shape() {
        let mut bold_blue = CharStyle::default();
        bold_blue.bold = true;
        bold_blue.text_color = "#2B7CD3".to_string();

        let mut italic_red = CharStyle::default();
        italic_red.italic = true;
        italic_red.text_color = "#DC2626".to_string();

        let mut p = Paragraph::new_text("");
        p.runs = vec![
            Run::new("가나"),
            Run::styled("다라마", bold_blue.clone()),
            Run::styled("바사", italic_red.clone()),
        ];

        // extract_runs_range across all 3 runs + clamping
        let extracted = p.extract_runs_range(1, 6);
        assert_eq!(extracted.len(), 3);
        assert_eq!(extracted[0], Run::new("나"));
        assert_eq!(extracted[1], Run::styled("다라마", bold_blue.clone()));
        assert_eq!(extracted[2], Run::styled("바", italic_red.clone()));
        assert!(p.extract_runs_range(5, 5).is_empty());
        assert!(p.extract_runs_range(6, 2).is_empty());
        assert_eq!(p.extract_runs_range(0, 999).len(), 3);

        // delete_char_range removes [1..6) preserving surrounding styles
        let removed = p.delete_char_range(1, 6);
        assert_eq!(removed, extracted);
        assert_eq!(p.plain_text(), "가사");
        assert_eq!(p.runs.len(), 2);
        assert_eq!(p.runs[0], Run::new("가"));
        assert_eq!(p.runs[1], Run::styled("사", italic_red.clone()));

        // insert_runs_at splits run and coalesces matching styles
        p.insert_runs_at(1, &removed);
        assert_eq!(p.plain_text(), "가나다라마바사");
        assert_eq!(p.runs.len(), 3);
        assert_eq!(p.runs[0], Run::new("가나"));
        assert_eq!(p.runs[1], Run::styled("다라마", bold_blue.clone()));
        assert_eq!(p.runs[2], Run::styled("바사", italic_red.clone()));

        // insert_plain_at inherits style at char_idx
        p.insert_plain_at(3, "★");
        assert_eq!(p.plain_text(), "가나다★라마바사");
        assert_eq!(p.runs.len(), 3);
        assert_eq!(p.runs[1], Run::styled("다★라마", bold_blue.clone()));

        // Deleting entire styled paragraph retains 1 empty run with style at start_char
        let mut styled_only = Paragraph::new_text("");
        styled_only.runs = vec![Run::styled("한글", bold_blue.clone())];
        let all_removed = styled_only.delete_char_range(0, 10);
        assert_eq!(all_removed, vec![Run::styled("한글", bold_blue.clone())]);
        assert_eq!(styled_only.plain_text(), "");
        assert_eq!(styled_only.runs.len(), 1);
        assert_eq!(styled_only.runs[0].style, bold_blue);

        // insert_plain_at into emptied paragraph inherits preserved style
        styled_only.insert_plain_at(0, "새글");
        assert_eq!(styled_only.runs, vec![Run::styled("새글", bold_blue)]);

        // ParaShape snapshot capture & apply
        let mut src = Paragraph::new_text("원본 문단");
        src.alignment = Alignment::Right;
        src.line_spacing_pct = 200;
        src.indent_level = 2;
        src.first_line_indent_pt = -12.0;
        src.right_indent_pt = 16.0;
        src.space_before_pt = 6.0;
        src.space_after_pt = 10.0;
        src.list_kind = ListKind::Numbered;
        let shape = src.para_shape();

        let mut dst = Paragraph::new_text("대상 문단");
        dst.apply_para_shape(&shape);
        assert_eq!(dst.para_shape(), shape);
        assert_eq!(dst.alignment, Alignment::Right);
        assert_eq!(dst.line_spacing_pct, 200);
        assert_eq!(dst.indent_level, 2);
        assert_eq!(dst.first_line_indent_pt, -12.0);
        assert_eq!(dst.right_indent_pt, 16.0);
        assert_eq!(dst.space_before_pt, 6.0);
        assert_eq!(dst.space_after_pt, 10.0);
        assert_eq!(dst.list_kind, ListKind::Numbered);
    }

    #[test]
    fn table_2d_merge_split_and_active_cell_row_col_ops() {
        let mut tbl = Table::new(4, 4);
        tbl.rows[1].cells[1].text = "A".to_string();
        tbl.rows[1].cells[2].text = "B".to_string();
        tbl.rows[2].cells[1].text = "C".to_string();
        tbl.rows[2].cells[2].text = "D".to_string();
        tbl.rows[1].cells[1].bg_color = Some("#FEF08A".to_string());

        // Reject single-cell or out-of-bounds merge
        assert!(!tbl.merge_rect(1, 1, 1, 1));
        assert!(!tbl.merge_rect(0, 0, 5, 1));

        // 2x2 merge using reversed coordinates
        assert!(tbl.merge_rect(2, 2, 1, 1));
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[1].cells[1].row_span, 2);
        assert_eq!(tbl.rows[1].cells[1].col_span, 2);
        assert_eq!(tbl.rows[1].cells[1].text, "A\nB\nC\nD");
        assert!(tbl.rows[1].cells[2].hidden);
        assert!(tbl.rows[2].cells[1].hidden);
        assert!(tbl.rows[2].cells[2].hidden);

        // Reject partial overlap with the 2x2 span
        assert!(!tbl.merge_rect(0, 1, 1, 2));
        assert!(!tbl.merge_rect(1, 0, 2, 1));

        // Vertical 2x1 merge_down on col 0
        tbl.rows[1].cells[0].text = "상".to_string();
        tbl.rows[2].cells[0].text = "하".to_string();
        assert!(tbl.merge_down(1, 0));
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[1].cells[0].row_span, 2);
        assert_eq!(tbl.rows[1].cells[0].text, "상\n하");
        assert!(tbl.rows[2].cells[0].hidden);

        // insert_row_below(1) crosses both spans -> row_span expands to 3, new row cells hidden
        assert!(tbl.insert_row_below(1));
        assert_eq!(tbl.row_count(), 5);
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[1].cells[1].row_span, 3);
        assert_eq!(tbl.rows[1].cells[0].row_span, 3);
        assert!(tbl.rows[2].cells[1].hidden);
        assert!(tbl.rows[2].cells[2].hidden);
        assert!(!tbl.rows[2].cells[3].hidden);

        // insert_row_above(1) does not cross spans
        assert!(tbl.insert_row_above(1));
        assert_eq!(tbl.row_count(), 6);
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[2].cells[1].row_span, 3);

        // delete_row_at on interior row 3 shrinks vertical spans from 3 -> 2
        assert!(tbl.delete_row_at(3));
        assert_eq!(tbl.row_count(), 5);
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[2].cells[1].row_span, 2);
        assert_eq!(tbl.rows[2].cells[0].row_span, 2);

        // delete_row_at on anchor row 2 relocates anchors down to row 3 with row_span - 1!
        assert!(tbl.delete_row_at(2));
        assert_eq!(tbl.row_count(), 4);
        assert_table_grid_valid(&tbl);
        assert!(!tbl.rows[2].cells[1].hidden);
        assert_eq!(tbl.rows[2].cells[1].row_span, 1);
        assert_eq!(tbl.rows[2].cells[1].col_span, 2);
        assert_eq!(tbl.rows[2].cells[1].text, "A\nB\nC\nD");
        assert_eq!(tbl.rows[2].cells[1].bg_color.as_deref(), Some("#FEF08A"));
        assert!(!tbl.rows[2].cells[0].hidden);
        assert_eq!(tbl.rows[2].cells[0].row_span, 1);

        // Re-merge 2x2 at (2,1)..=(3,2), then test insert_col_right(1) across 2D span
        assert!(tbl.merge_rect(2, 1, 3, 2));
        assert_table_grid_valid(&tbl);
        assert!(tbl.insert_col_right(1));
        assert_eq!(tbl.col_count(), 5);
        assert_eq!(tbl.col_weights.len(), 5);
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[2].cells[1].col_span, 3);
        assert!(tbl.rows[0].cells[2].is_header); // row 0 header flag preserved
        assert!(tbl.rows[2].cells[2].hidden);
        assert!(tbl.rows[3].cells[2].hidden);

        // insert_col_left(1) does not cross span
        assert!(tbl.insert_col_left(1));
        assert_eq!(tbl.col_count(), 6);
        assert_eq!(tbl.col_weights.len(), 6);
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[2].cells[2].col_span, 3);

        // delete_col_at on anchor col 2 relocates anchor right with col_span 2
        assert!(tbl.delete_col_at(2));
        assert_eq!(tbl.col_count(), 5);
        assert_eq!(tbl.col_weights.len(), 5);
        assert_table_grid_valid(&tbl);
        assert!(!tbl.rows[2].cells[2].hidden);
        assert_eq!(tbl.rows[2].cells[2].col_span, 2);
        assert_eq!(tbl.rows[2].cells[2].row_span, 2);

        // delete_col_at on interior col 3 shrinks col_span to 1
        assert!(tbl.delete_col_at(3));
        assert_eq!(tbl.col_count(), 4);
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[2].cells[2].col_span, 1);
        assert_eq!(tbl.rows[2].cells[2].row_span, 2);

        // 2D split_cell restores row_span > 1 cell
        assert!(tbl.split_cell(2, 2));
        assert_table_grid_valid(&tbl);
        assert_eq!(tbl.rows[2].cells[2].row_span, 1);
        assert!(!tbl.rows[3].cells[2].hidden);

        // Refuse deleting last row or last col
        let mut tiny = Table::new(1, 1);
        assert!(!tiny.delete_row_at(0));
        assert!(!tiny.delete_col_at(0));
    }

    #[test]
    fn hwpx_roundtrip_table_2d_spans_and_custom_cell_colors() {
        let mut doc = Document::empty();
        let mut tbl = Table::new(3, 3);
        tbl.rows[0].cells[0].text = "병합제목".to_string();
        tbl.rows[0].cells[1].text = "우측".to_string();
        tbl.rows[1].cells[0].text = "하단".to_string();
        tbl.rows[1].cells[1].text = "대각".to_string();
        tbl.rows[0].cells[2].text = "기본헤더".to_string();
        tbl.rows[1].cells[2].text = "세로1".to_string();
        tbl.rows[2].cells[2].text = "세로2".to_string();
        tbl.rows[2].cells[0].text = "일반셀".to_string();

        assert!(tbl.merge_rect(0, 0, 1, 1));
        tbl.rows[0].cells[0].bg_color = Some("#FEF08A".to_string());
        tbl.rows[0].cells[0].border_color = Some("#2B7CD3".to_string());

        assert!(tbl.merge_down(1, 2));
        tbl.rows[1].cells[2].bg_color = Some("#DCFCE7".to_string());
        assert_table_grid_valid(&tbl);

        doc.blocks = vec![Block::Table(tbl)];

        // Verify XML contains HWP 2018 #BBGGRR dynamic borderFill + 2D spans
        let parts = build_package_parts(&doc);
        assert!(parts.header_xml.contains("<hh:borderFill id=\"7\""));
        assert!(parts.header_xml.contains("color=\"#D37C2B\"")); // #2B7CD3 -> #D37C2B
        assert!(parts.header_xml.contains("faceColor=\"#8AF0FE\"")); // #FEF08A -> #8AF0FE
        assert!(parts.header_xml.contains("faceColor=\"#E7FCDC\"")); // #DCFCE7 -> #E7FCDC
        assert!(parts.section0_xml.contains("borderFillIDRef=\"7\""));
        assert!(parts.section0_xml.contains("colSpan=\"2\" rowSpan=\"2\""));
        assert!(parts.section0_xml.contains("colSpan=\"1\" rowSpan=\"2\""));

        // Round-trip through full ZIP HWPX encode & decode
        let bytes = write_hwpx_bytes(&doc).expect("write hwpx");
        let parsed = read_hwpx_bytes(&bytes).expect("read hwpx");
        let Block::Table(ptbl) = &parsed.blocks[0] else {
            panic!("expected table block, got {:?}", parsed.blocks[0]);
        };

        assert_eq!(ptbl.row_count(), 3);
        assert_eq!(ptbl.col_count(), 3);
        assert_table_grid_valid(ptbl);

        let c00 = &ptbl.rows[0].cells[0];
        assert!(!c00.hidden);
        assert_eq!(c00.row_span, 2);
        assert_eq!(c00.col_span, 2);
        assert_eq!(c00.text, "병합제목\n우측\n하단\n대각");
        assert_eq!(c00.bg_color.as_deref(), Some("#FEF08A"));
        assert_eq!(c00.border_color.as_deref(), Some("#2B7CD3"));
        assert!(ptbl.rows[0].cells[1].hidden);
        assert!(ptbl.rows[1].cells[0].hidden);
        assert!(ptbl.rows[1].cells[1].hidden);

        let c12 = &ptbl.rows[1].cells[2];
        assert!(!c12.hidden);
        assert_eq!(c12.row_span, 2);
        assert_eq!(c12.col_span, 1);
        assert_eq!(c12.text, "세로1\n세로2");
        assert_eq!(c12.bg_color.as_deref(), Some("#DCFCE7"));
        assert_eq!(c12.border_color.as_deref(), Some("#718096"));
        assert!(ptbl.rows[2].cells[2].hidden);

        // Unstyled cells keep preset borderFills (None custom colors)
        assert_eq!(ptbl.rows[0].cells[2].bg_color, None);
        assert_eq!(ptbl.rows[0].cells[2].border_color, None);
        assert_eq!(ptbl.rows[2].cells[0].bg_color, None);
        assert_eq!(ptbl.rows[2].cells[0].border_color, None);
    }

    #[test]
    fn quick_fixes_pii_styles_cards_cross_run_replace_and_lcs_diff() {
        // 1. PII mask styles + credit card & bank account detection + selective options
        let mut doc = Document::empty();
        doc.blocks = vec![Block::Paragraph(Paragraph::new_text(
            "카드 1234-5678-9012-3456 계좌 110-234-567890 연락처 010-1234-5678",
        ))];
        let card_only = PiiOptions {
            rrn: false,
            phone: false,
            email: false,
            card_or_account: true,
        };
        let found = scan_sensitive_info_with_options(&doc, card_only);
        assert_eq!(found.len(), 2);
        let masked = mask_sensitive_info_with_options(&mut doc, card_only, PiiMaskStyle::LetterX);
        assert_eq!(masked, 2);
        let txt = doc.plain_text();
        assert!(txt.contains("1234-XXXX-XXXX-3456"));
        assert!(txt.contains("110-XXX-XXXXXX"));
        assert!(txt.contains("010-1234-5678")); // phone untouched when option false!

        // 2. Cross-run case-insensitive replace preserves styles & handles multi-run matches
        let mut bold = CharStyle::default();
        bold.bold = true;
        let mut p = Paragraph::new_text("");
        p.runs = vec![
            Run::new("안녕 "),
            Run::styled("한글", bold.clone()),
            Run::new("문서 Hello"),
        ];
        let mut rdoc = Document::empty();
        rdoc.blocks = vec![Block::Paragraph(p)];
        assert_eq!(replace_in_document(&mut rdoc, "한글문서", "HWPX문서", true), 1);
        assert_eq!(replace_in_document(&mut rdoc, "hello", "월드", false), 1);
        assert_eq!(rdoc.plain_text().trim(), "안녕 HWPX문서 월드");

        // 3. LCS diff inserts single Added line instead of replacing entire rest of document
        let mut d1 = Document::empty();
        d1.blocks = vec![
            Block::Paragraph(Paragraph::new_text("첫째 줄")),
            Block::Paragraph(Paragraph::new_text("둘째 줄")),
            Block::Paragraph(Paragraph::new_text("셋째 줄")),
        ];
        let mut d2 = Document::empty();
        d2.blocks = vec![
            Block::Paragraph(Paragraph::new_text("머리 줄")),
            Block::Paragraph(Paragraph::new_text("첫째 줄")),
            Block::Paragraph(Paragraph::new_text("둘째 줄")),
            Block::Paragraph(Paragraph::new_text("셋째 줄")),
        ];
        let diff = diff_documents(&d1, &d2);
        let added = diff.iter().filter(|d| matches!(d, DiffLine::Added(_))).count();
        let removed = diff.iter().filter(|d| matches!(d, DiffLine::Removed(_))).count();
        let same = diff.iter().filter(|d| matches!(d, DiffLine::Same(_))).count();
        assert_eq!((added, removed, same), (1, 0, 3));
    }

    #[test]
    fn quick_fixes_html_images_spans_and_hwpx_metadata_roundtrip() {
        let mut doc = Document::empty();
        doc.page.landscape = true;
        doc.page.page_border = true;
        doc.page.paper_tint = "#FFFDF5".to_string();
        doc.page.page_number_pos = PageNumberPos::BottomRight;

        let mut p = Paragraph::new_text("본문 링크 및 각주");
        p.footnote = Some("각주 설명입니다".to_string());
        p.memo = Some("검토 메모입니다".to_string());
        p.hyperlink = Some("https://standard.go.kr".to_string());

        let mut tbl = Table::new(2, 3);
        tbl.style = TableStylePreset::YachaeGreen;
        tbl.col_weights = vec![0.5, 1.5, 1.0];
        tbl.rows[0].cells[0].text = "병합".to_string();
        tbl.rows[0].cells[1].text = "셀".to_string();
        assert!(tbl.merge_right(0, 0));
        tbl.rows[1].cells[2].bg_color = Some("#FEF08A".to_string());

        let img = ImageBlock {
            id: "image1".to_string(),
            filename: "image1.png".to_string(),
            mime_type: "image/png".to_string(),
            width_mm: 80.0,
            caption: "샘플 그림".to_string(),
            bytes: vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A],
            alignment: BlockAlign::Center,
            wrap_mode: ObjectWrap::TopAndBottom,
        };

        doc.blocks = vec![Block::Paragraph(p), Block::Table(tbl), Block::Image(img)];

        // HTML export includes embedded base64 <img>, colspan, bg_color, and landscape dimensions
        let html = to_html(&doc);
        assert!(html.contains("data:image/png;base64,iVBORw0K"));
        assert!(html.contains("colspan=\"2\""));
        assert!(html.contains("background-color:#FEF08A"));
        assert!(html.contains("size: 297mm 210mm"));

        // HWPX XML emits breakNonLatinWord="BREAK_WORD" and round-trips footnote/memo/hyperlink/pageNum/tint/col_weights/style
        let parts = build_package_parts(&doc);
        assert!(parts.header_xml.contains("breakNonLatinWord=\"BREAK_WORD\""));
        assert!(parts.section0_xml.contains("<hp:pageNum pos=\"BOTTOM_RIGHT\""));

        let bytes = write_hwpx_bytes(&doc).expect("write hwpx");
        let parsed = read_hwpx_bytes(&bytes).expect("read hwpx");
        assert!(parsed.page.landscape);
        assert!(parsed.page.page_border);
        assert_eq!(parsed.page.paper_tint, "#FFFDF5");
        assert_eq!(parsed.page.page_number_pos, PageNumberPos::BottomRight);

        let Block::Paragraph(rp) = &parsed.blocks[0] else {
            panic!("expected paragraph");
        };
        assert_eq!(rp.plain_text(), "본문 링크 및 각주");
        assert_eq!(rp.footnote.as_deref(), Some("각주 설명입니다"));
        assert_eq!(rp.memo.as_deref(), Some("검토 메모입니다"));
        assert_eq!(rp.hyperlink.as_deref(), Some("https://standard.go.kr"));

        let Block::Table(rtbl) = &parsed.blocks[1] else {
            panic!("expected table");
        };
        assert_eq!(rtbl.style, TableStylePreset::YachaeGreen);
        // Column 1 is ~3x wider than column 0 (0.5 vs 1.5 -> ratio ~3.0)
        assert!(rtbl.col_weights[1] > rtbl.col_weights[0] * 2.2);
    }

    #[test]
    fn phase4_d1_native_owpml_shapes_lines_and_lists_roundtrip() {
        let mut doc = Document::empty();
        let mut p_bullet = Paragraph::new_text("글머리 항목");
        p_bullet.list_kind = ListKind::Bullet;
        let mut p_num = Paragraph::new_text("숫자 항목");
        p_num.list_kind = ListKind::Numbered;
        let mut p_kor = Paragraph::new_text("가나다 항목");
        p_kor.list_kind = ListKind::KoreanGanada;
        let mut p_cir = Paragraph::new_text("원문자 항목");
        p_cir.list_kind = ListKind::Circled;

        let rect = ShapeBlock {
            kind: ShapeKind::RoundedRect,
            text: "둥근 사각형".to_string(),
            width_mm: 85.0,
            height_mm: 24.0,
            fill_color: "#E8F1FC".to_string(),
            stroke_color: "#2B7CD3".to_string(),
            alignment: BlockAlign::Center,
            text_alignment: Alignment::Center,
            wrap_mode: ObjectWrap::TopAndBottom,
            text_style: CharStyle::default(),
        };
        let ellipse = ShapeBlock {
            kind: ShapeKind::Ellipse,
            text: "타원 도형".to_string(),
            width_mm: 60.0,
            height_mm: 30.0,
            fill_color: "#FEF3C7".to_string(),
            stroke_color: "#D97706".to_string(),
            alignment: BlockAlign::Right,
            text_alignment: Alignment::Left,
            wrap_mode: ObjectWrap::TopAndBottom,
            text_style: CharStyle::default(),
        };

        doc.blocks = vec![
            Block::Paragraph(p_bullet),
            Block::Paragraph(p_num),
            Block::Paragraph(p_kor),
            Block::Paragraph(p_cir),
            Block::HorizontalRule,
            Block::Shape(rect),
            Block::Shape(ellipse),
        ];

        let parts = build_package_parts(&doc);
        assert!(parts.header_xml.contains("<hh:numberings itemCnt=\"3\">"));
        assert!(parts.header_xml.contains("<hh:bullets itemCnt=\"1\">"));
        assert!(parts.header_xml.contains("<hh:heading type=\"BULLET\""));
        assert!(parts.header_xml.contains("<hh:heading type=\"NUMBER\""));
        assert!(parts.section0_xml.contains("<hp:rect "));
        assert!(parts.section0_xml.contains("<hp:ellipse "));
        assert!(parts.section0_xml.contains("<hp:line "));
        assert!(parts.section0_xml.contains("<hp:drawText"));
        // List prefixes must NOT be baked into <hp:t>
        assert!(parts.section0_xml.contains("<hp:t>글머리 항목</hp:t>"));
        assert!(parts.section0_xml.contains("<hp:t>숫자 항목</hp:t>"));

        let bytes = write_hwpx_bytes(&doc).expect("write hwpx");
        let parsed = read_hwpx_bytes(&bytes).expect("read hwpx");
        assert_eq!(parsed.blocks.len(), 7);
        match &parsed.blocks[0] {
            Block::Paragraph(p) => {
                assert_eq!(p.list_kind, ListKind::Bullet);
                assert_eq!(p.plain_text(), "글머리 항목");
            }
            _ => panic!("expected bullet paragraph"),
        }
        match &parsed.blocks[1] {
            Block::Paragraph(p) => assert_eq!(p.list_kind, ListKind::Numbered),
            _ => panic!("expected numbered paragraph"),
        }
        match &parsed.blocks[2] {
            Block::Paragraph(p) => assert_eq!(p.list_kind, ListKind::KoreanGanada),
            _ => panic!("expected korean list paragraph"),
        }
        match &parsed.blocks[3] {
            Block::Paragraph(p) => assert_eq!(p.list_kind, ListKind::Circled),
            _ => panic!("expected circled list paragraph"),
        }
        assert!(matches!(parsed.blocks[4], Block::HorizontalRule));
        match &parsed.blocks[5] {
            Block::Shape(sh) => {
                assert_eq!(sh.kind, ShapeKind::RoundedRect);
                assert_eq!(sh.text, "둥근 사각형");
                assert_eq!(sh.fill_color, "#E8F1FC");
                assert_eq!(sh.stroke_color, "#2B7CD3");
                assert_eq!(sh.alignment, BlockAlign::Center);
                assert_eq!(sh.text_alignment, Alignment::Center);
            }
            _ => panic!("expected rounded rect"),
        }
        match &parsed.blocks[6] {
            Block::Shape(sh) => {
                assert_eq!(sh.kind, ShapeKind::Ellipse);
                assert_eq!(sh.text, "타원 도형");
                assert_eq!(sh.fill_color, "#FEF3C7");
                assert_eq!(sh.stroke_color, "#D97706");
                assert_eq!(sh.alignment, BlockAlign::Right);
                assert_eq!(sh.text_alignment, Alignment::Left);
            }
            _ => panic!("expected ellipse"),
        }
    }

    #[test]
    fn phase5_c4_table_transpose_and_formula_engine() {
        let mut tbl = Table::new(2, 3);
        tbl.rows[0].cells[0].text = "10".to_string();
        tbl.rows[0].cells[1].text = "20".to_string();
        tbl.rows[0].cells[2].text = "30".to_string();
        tbl.rows[1].cells[0].text = "40".to_string();
        tbl.rows[1].cells[1].text = "50".to_string();
        tbl.rows[1].cells[2].text = "60".to_string();

        assert_eq!(tbl.eval_formula("SUM(A1:C1)"), Some(60.0));
        assert_eq!(tbl.eval_formula("=AVG(A1:C2)"), Some(35.0));
        assert_eq!(tbl.eval_formula("MIN(A1:C2)"), Some(10.0));
        assert_eq!(tbl.eval_formula("MAX(A1:C2)"), Some(60.0));
        assert_eq!(tbl.eval_formula("PROD(A1:B1)"), Some(200.0));

        tbl.transpose();
        assert_eq!(tbl.row_count(), 3);
        assert_eq!(tbl.col_count(), 2);
        assert_eq!(tbl.rows[0].cells[1].text, "40");
        assert_eq!(tbl.rows[2].cells[0].text, "30");
    }

    #[test]
    fn phase7_d2_d3_pdf_export_and_hwp5_summary_info() {
        // 1. Pure-Rust PDF 1.4 export produces valid multi-page Korean PDF
        let mut doc = Document::new_sample();
        doc.blocks.push(Block::PageBreak);
        doc.blocks.push(Block::Paragraph(Paragraph::new_text("두 번째 쪽 본문입니다.")));
        let pdf = write_pdf_bytes(&doc);
        let pdf_str = String::from_utf8_lossy(&pdf);
        assert!(pdf.starts_with(b"%PDF-1.4\n"));
        assert!(pdf_str.contains("/Type /Catalog"));
        assert!(pdf_str.contains("/Count 2"));
        assert!(pdf_str.contains("/Encoding /UniKS-UTF16-H"));
        assert!(pdf_str.contains("xref"));
        assert!(pdf_str.contains("%%EOF"));

        // 2. OLE2 Property Set (\x05HwpSummaryInformation) parser extracts UTF-16LE Title & Author
        let mut buf = vec![0u8; 48];
        let sec_off: u32 = 48;
        buf[44..48].copy_from_slice(&sec_off.to_le_bytes());
        // Section header: size(4) + prop_cnt=2(4) + 2 entries (16 bytes) -> values start at rel_off 24
        let mut sec = Vec::new();
        sec.extend_from_slice(&0u32.to_le_bytes()); // size placeholder
        sec.extend_from_slice(&2u32.to_le_bytes()); // 2 properties
        let title_u16: Vec<u16> = "한글 보고서\0".encode_utf16().collect();
        let author_u16: Vec<u16> = "홍길동\0".encode_utf16().collect();
        let rel1: u32 = 24;
        let rel2: u32 = 24 + 8 + (title_u16.len() * 2) as u32;
        sec.extend_from_slice(&2u32.to_le_bytes()); // PID 2 = Title
        sec.extend_from_slice(&rel1.to_le_bytes());
        sec.extend_from_slice(&4u32.to_le_bytes()); // PID 4 = Author
        sec.extend_from_slice(&rel2.to_le_bytes());
        // Value 1: VT_LPWSTR (31)
        sec.extend_from_slice(&31u32.to_le_bytes());
        sec.extend_from_slice(&(title_u16.len() as u32).to_le_bytes());
        for u in &title_u16 {
            sec.extend_from_slice(&u.to_le_bytes());
        }
        // Value 2: VT_LPWSTR (31)
        sec.extend_from_slice(&31u32.to_le_bytes());
        sec.extend_from_slice(&(author_u16.len() as u32).to_le_bytes());
        for u in &author_u16 {
            sec.extend_from_slice(&u.to_le_bytes());
        }
        buf.extend_from_slice(&sec);

        let mut meta = Metadata::default();
        hwp5::parse_hwp_summary_info(&buf, &mut meta);
        assert_eq!(meta.title, "한글 보고서");
        assert_eq!(meta.creator, "홍길동");
    }

    #[test]
    fn p0_p1_p2_core_upgrades_roundtrip_tools_pdf_and_hwp5_crypto() {
        // 1. ArrowRight OWPML round-trip & extended page/para/char/tab/column/revision features
        let mut doc = Document::empty();
        doc.page = PageSettings::a3();
        doc.page.columns = 2;
        doc.page.col_divider_line = true;
        doc.page.gutter_mm = 10.0;
        doc.page.page_number_pos = PageNumberPos::InsideTop;
        doc.page.page_num_format = PageNumberFormat::RomanUpper;
        doc.page.page_num_dash = true;
        doc.metadata.description = "요약 설명".to_string();
        doc.metadata.password_hash = Some(hash_doc_password("secret123"));
        assert!(verify_doc_password("secret123", doc.metadata.password_hash.as_deref().unwrap()));
        assert!(!verify_doc_password("wrong", doc.metadata.password_hash.as_deref().unwrap()));

        let mut p = Paragraph::new_text("하이퍼링크 테스트 맞춤법 되요");
        p.left_indent_pt = 12.0;
        p.tab_stops.push(TabStop {
            pos_pt: 72.0,
            align: TabAlign::Right,
            leader: TabLeader::Dot,
        });
        p.border_color = Some("#2B7CD3".to_string());
        p.hyperlink = Some("https://example.org".to_string());
        p.hyperlink_label = Some("공식 사이트".to_string());
        p.footnote = Some("바닥 각주 내용".to_string());
        p.runs[0].style.latin_font_name = Some("Calibri".to_string());
        p.runs[0].style.outline = true;
        p.runs[0].style.border_color = Some("#DC2626".to_string());

        let mut tbl = Table::new(2, 2);
        tbl.rows[0].cells[0].text = "분할".to_string();
        let mut st = CharStyle::default();
        st.bold = true;
        st.italic = true;
        st.underline = true;
        st.strikethrough = true;
        st.text_color = "#1D4ED8".to_string();
        tbl.rows[0].cells[0].apply_char_style(&st);
        assert!(tbl.rows[0].cells[0].to_char_style().italic);
        assert!(tbl.split_cell_grid(0, 0, 2, 2));
        assert_eq!(tbl.row_count(), 3);
        assert_eq!(tbl.col_count(), 3);

        let arrow = ShapeBlock::new(ShapeKind::ArrowRight, "진행");
        // Tiny valid 1x1 RGB PNG (IHDR + IDAT + IEND)
        let png_bytes: Vec<u8> = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,
            0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D', b'R',
            0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00,
            0x90, 0x77, 0x53, 0xDE,
            0x00, 0x00, 0x00, 0x0C, b'I', b'D', b'A', b'T',
            0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00,
            0x18, 0xDD, 0x8D, 0xB0,
            0x00, 0x00, 0x00, 0x00, b'I', b'E', b'N', b'D',
            0xAE, 0x42, 0x60, 0x82,
        ];
        let img = ImageBlock {
            id: "pic1".to_string(),
            filename: "pic1.png".to_string(),
            mime_type: "image/png".to_string(),
            width_mm: 40.0,
            caption: "PNG 이미지".to_string(),
            bytes: png_bytes,
            alignment: BlockAlign::Center,
            wrap_mode: ObjectWrap::Square,
        };

        doc.blocks = vec![
            Block::Paragraph(p),
            Block::ColumnBreak,
            Block::Table(tbl),
            Block::Shape(arrow),
            Block::Image(img),
        ];

        // 2. Tools search options + proofreading fix
        let opts = SearchOptions {
            case_sensitive: false,
            whole_word: true,
            ignore_spaces: false,
            use_regex: false,
            direction: SearchDirection::Down,
        };
        let hits = find_in_document_with_options(&doc, "테스트", opts);
        assert_eq!(hits.len(), 1);
        assert!(find_next_hit(&hits, 0, 0, true).is_some());
        let issues = check_proofreading(&doc);
        assert!(!issues.is_empty());

        // 3. HWPX round-trip verifies ArrowRight, ColumnBreak, PageNumberPos, TabStop
        let hwpx = write_hwpx_bytes(&doc).expect("write hwpx");
        let parsed = read_hwpx_bytes(&hwpx).expect("read hwpx");
        assert_eq!(parsed.page.columns, 2);
        assert_eq!(parsed.page.page_number_pos, PageNumberPos::InsideTop);
        assert!(matches!(parsed.blocks[1], Block::ColumnBreak));
        assert!(matches!(&parsed.blocks[3], Block::Shape(s) if s.kind == ShapeKind::ArrowRight));
        if let Block::Paragraph(rp) = &parsed.blocks[0] {
            assert_eq!(rp.tab_stops.len(), 1);
            assert_eq!(rp.tab_stops[0].align, TabAlign::Right);
            assert_eq!(rp.hyperlink_label.as_deref(), Some("공식 사이트"));
        } else {
            panic!("expected paragraph");
        }

        // 4. Rich PDF export embeds PNG /XObject & handles columns/shapes/footnotes
        let pdf = write_pdf_bytes(&doc);
        let pdf_s = String::from_utf8_lossy(&pdf);
        assert!(pdf_s.contains("/Subtype /Image"));
        assert!(pdf_s.contains("/Im1"));
    }

    #[test]
    fn hwp5_cold_bitshift_subst_font_ls_old_and_blank_paras() {
        use flate2::write::DeflateEncoder;
        use flate2::Compression;
        use std::io::Write;

        fn push_rec(buf: &mut Vec<u8>, tag_id: u16, level: u16, payload: &[u8]) {
            let hdr: u32 = (tag_id as u32 & 0x3FF)
                | ((level as u32 & 0x3FF) << 10)
                | ((payload.len().min(0xFFF) as u32) << 20);
            buf.extend_from_slice(&hdr.to_le_bytes());
            if payload.len() >= 0xFFF {
                buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            }
            buf.extend_from_slice(payload);
        }
        fn deflate_raw(data: &[u8]) -> Vec<u8> {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(data).unwrap();
            enc.finish().unwrap()
        }

        let mut fh = vec![0u8; 256];
        fh[..17].copy_from_slice(b"HWP Document File");
        fh[32..36].copy_from_slice(&0x0501_0001u32.to_le_bytes());
        fh[36..40].copy_from_slice(&0x0000_0001u32.to_le_bytes());

        let mut doc_info = Vec::new();
        // ID_MAPPINGS (tag 0x11): hangul_cnt=2, latin_cnt=2
        let mut idm = vec![0u8; 72];
        idm[4..8].copy_from_slice(&2i32.to_le_bytes());
        idm[8..12].copy_from_slice(&2i32.to_le_bytes());
        push_rec(&mut doc_info, 0x11, 0, &idm);

        // Hangul[0] = 함초롬돋움, Hangul[1] = "Google" with substitute "한컴바탕"
        let make_face = |name: &str, subst: Option<&str>| -> Vec<u8> {
            let u: Vec<u16> = name.encode_utf16().collect();
            let mut b = vec![if subst.is_some() { 0x81 } else { 0x01 }];
            b.extend_from_slice(&(u.len() as u16).to_le_bytes());
            for c in u { b.extend_from_slice(&c.to_le_bytes()); }
            if let Some(s) = subst {
                let su: Vec<u16> = s.encode_utf16().collect();
                b.push(1);
                b.extend_from_slice(&(su.len() as u16).to_le_bytes());
                for c in su { b.extend_from_slice(&c.to_le_bytes()); }
            }
            b
        };
        push_rec(&mut doc_info, 0x13, 0, &make_face("함초롬돋움", None));
        push_rec(&mut doc_info, 0x13, 0, &make_face("Google", Some("한컴바탕")));
        push_rec(&mut doc_info, 0x13, 0, &make_face("Calibri", None));
        push_rec(&mut doc_info, 0x13, 0, &make_face("Google", Some("한컴바탕")));

        let mut cs = vec![0u8; 72];
        cs[0..2].copy_from_slice(&1u16.to_le_bytes()); // Hangul[1] -> Google -> 한컴바탕
        cs[2..4].copy_from_slice(&0u16.to_le_bytes()); // Latin[0] -> Calibri
        cs[14..21].fill(100);
        cs[42..46].copy_from_slice(&1100i32.to_le_bytes());
        cs[60..64].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        push_rec(&mut doc_info, 0x15, 0, &cs);

        // ParaShape with ls_old=130 and ls_new=0
        let mut ps = vec![0u8; 48];
        ps[0..4].copy_from_slice(&0x0000_0180u32.to_le_bytes()); // char wrap (bit 7 = 1)
        ps[24..28].copy_from_slice(&130i32.to_le_bytes());
        ps[44..48].copy_from_slice(&0i32.to_le_bytes());
        push_rec(&mut doc_info, 0x19, 0, &ps);

        let mut sec0 = Vec::new();
        let para_hdr = vec![0u8; 24];
        push_rec(&mut sec0, 0x42, 0, &para_hdr);
        let mut ptxt = Vec::new();
        for u in "첫 문단".encode_utf16() { ptxt.extend_from_slice(&u.to_le_bytes()); }
        ptxt.extend_from_slice(&13u16.to_le_bytes());
        push_rec(&mut sec0, 0x43, 1, &ptxt);
        push_rec(&mut sec0, 0x44, 1, &[0u8; 8]);
        // cold 0x1004 => colCount = (0x1004 >> 2) & 0xFF = 1 (NOT 3!)
        let mut cold = vec![0u8; 16];
        cold[0..4].copy_from_slice(b"dloc");
        cold[4..6].copy_from_slice(&0x1004u16.to_le_bytes());
        push_rec(&mut sec0, 0x47, 1, &cold);

        // Blank paragraph with NO HWPTAG_PARA_TEXT
        push_rec(&mut sec0, 0x42, 0, &para_hdr);
        push_rec(&mut sec0, 0x44, 1, &[0u8; 8]);

        // Third paragraph
        push_rec(&mut sec0, 0x42, 0, &para_hdr);
        let mut ptxt2 = Vec::new();
        for u in "둘째 문단".encode_utf16() { ptxt2.extend_from_slice(&u.to_le_bytes()); }
        push_rec(&mut sec0, 0x43, 1, &ptxt2);

        let hwp = cfb::build_test_cfb(&[
            ("FileHeader", &fh),
            ("DocInfo", &deflate_raw(&doc_info)),
            ("BodyText/Section0", &deflate_raw(&sec0)),
        ]);
        let doc = read_document_bytes(&hwp).expect("parse hwp5");
        assert_eq!(doc.page.columns, 1);
        assert_eq!(doc.blocks.len(), 3);
        let Block::Paragraph(p0) = &doc.blocks[0] else { panic!() };
        assert_eq!(p0.runs[0].style.font_name, "한컴바탕");
        assert_eq!(p0.runs[0].style.latin_font_name.as_deref(), Some("Calibri"));
        assert_eq!(p0.line_spacing_pct, 130);
        assert!(!p0.break_hangul_word);
        let Block::Paragraph(blank) = &doc.blocks[1] else { panic!() };
        assert_eq!(blank.plain_text(), "");
    }
}
