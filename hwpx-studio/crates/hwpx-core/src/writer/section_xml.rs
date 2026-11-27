use crate::config::palette::WHITE;
use crate::model::{mm_to_hwpunit, Alignment, Block, Document};

use super::objects_xml::{write_image_xml, write_shape_xml, write_table_xml, write_textbox_xml};
use super::styles::StyleRegistry;
use super::{write_text_element, xml_escape};

fn open_section_para(
    xml: &mut String,
    next_para_id: &mut u64,
    para_pr_id: usize,
    style_id: usize,
    pending_page_break: &mut bool,
    pending_col_break: &mut bool,
    emitted_sec_pr: &mut bool,
    sec_pr_xml: &str,
) {
    let pb = u8::from(*pending_page_break);
    let cb = u8::from(*pending_col_break);
    *pending_page_break = false;
    *pending_col_break = false;
    xml.push_str(&format!(
        "  <hp:p id=\"{}\" paraPrIDRef=\"{para_pr_id}\" styleIDRef=\"{style_id}\" pageBreak=\"{pb}\" columnBreak=\"{cb}\" merged=\"0\">\n",
        *next_para_id
    ));
    *next_para_id += 1;
    if !*emitted_sec_pr {
        xml.push_str(sec_pr_xml);
        *emitted_sec_pr = true;
    }
}

pub(super) fn build_section0_xml(doc: &Document, registry: &mut StyleRegistry) -> String {
    let mut xml = String::new();
    xml.push_str(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<hs:sec xmlns:ha="http://www.hancom.co.kr/hwpml/2011/app" xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hp10="http://www.hancom.co.kr/hwpml/2016/paragraph" xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core" xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
"#,
    );

    let sec_pr_xml = build_sec_pr_xml(doc, registry);
    let mut emitted_sec_pr = false;
    let mut next_para_id: u64 = 1000001;
    let mut next_obj_id: u64 = 2000001;
    let mut next_field_id: u64 = 3000001;
    let content_width = doc.page.content_width_hwpunit();
    let mut pending_page_break = false;
    let mut pending_col_break = false;

    if doc.blocks.is_empty() {
        open_section_para(
            &mut xml,
            &mut next_para_id,
            0,
            0,
            &mut pending_page_break,
            &mut pending_col_break,
            &mut emitted_sec_pr,
            &sec_pr_xml,
        );
        xml.push_str("    <hp:run charPrIDRef=\"0\"><hp:t/></hp:run>\n");
        xml.push_str("  </hp:p>\n");
    } else {
        for block in &doc.blocks {
            match block {
                Block::PageBreak => pending_page_break = true,
                Block::ColumnBreak => pending_col_break = true,
                Block::HorizontalRule => {
                    open_section_para(
                        &mut xml, &mut next_para_id, 1, 0,
                        &mut pending_page_break, &mut pending_col_break,
                        &mut emitted_sec_pr, &sec_pr_xml,
                    );
                    xml.push_str(&format!(
                        r##"    <hp:run charPrIDRef="0">
      <hp:line id="{next_obj_id}" zOrder="0" numberingType="PICTURE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" href="" groupLevel="0" instid="{next_obj_id}" isReverseHV="0">
        <hp:sz width="{content_width}" widthRelTo="ABSOLUTE" height="100" heightRelTo="ABSOLUTE" protect="0"/>
        <hp:pos treatAsChar="1" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="0" horzOffset="0"/>
        <hp:lineShape color="#968071" width="28" style="SOLID" endCap="FLAT" headStyle="NORMAL" tailStyle="NORMAL" headfill="1" tailfill="1" headSz="MEDIUM_MEDIUM" tailSz="MEDIUM_MEDIUM" outlineStyle="NORMAL" alpha="0"/>
        <hp:startPt x="0" y="0"/>
        <hp:endPt x="{content_width}" y="0"/>
      </hp:line>
      <hp:t/>
    </hp:run>
"##
                    ));
                    next_obj_id += 1;
                    xml.push_str("  </hp:p>\n");
                }
                Block::Paragraph(p) => {
                    let para_pr_id = registry.intern_paragraph(p);
                    let style_id = p.heading.style_id();
                    open_section_para(
                        &mut xml, &mut next_para_id, para_pr_id, style_id,
                        &mut pending_page_break, &mut pending_col_break,
                        &mut emitted_sec_pr, &sec_pr_xml,
                    );

                    if p.runs.is_empty() {
                        xml.push_str("    <hp:run charPrIDRef=\"0\"><hp:t/></hp:run>\n");
                    } else {
                        for run in &p.runs {
                            let char_pr_id = registry.intern_char(&run.style);
                            xml.push_str(&format!("    <hp:run charPrIDRef=\"{char_pr_id}\">"));
                            write_text_element(&mut xml, &run.text);
                            xml.push_str("</hp:run>\n");
                        }
                    }

                    if let Some(fn_text) = p.footnote.as_deref().filter(|s| !s.is_empty()) {
                        xml.push_str(&format!(
                            "    <hp:run charPrIDRef=\"0\"><hp:ctrl><hp:footNote><hp:subList><hp:p id=\"{}\" paraPrIDRef=\"1\" styleIDRef=\"0\"><hp:run charPrIDRef=\"0\">",
                            next_para_id
                        ));
                        next_para_id += 1;
                        write_text_element(&mut xml, fn_text);
                        xml.push_str("</hp:run></hp:p></hp:subList></hp:footNote></hp:ctrl></hp:run>\n");
                    }

                    if let Some(url) = p.hyperlink.as_deref().filter(|s| !s.is_empty()) {
                        let fid = next_field_id;
                        next_field_id += 1;
                        let esc_url = xml_escape(url);
                        let name_attr = xml_escape(p.hyperlink_label.as_deref().unwrap_or(""));
                        xml.push_str(&format!(
                            "    <hp:run charPrIDRef=\"0\"><hp:ctrl><hp:fieldBegin id=\"{fid}\" type=\"HYPERLINK\" name=\"{name_attr}\" editable=\"0\" dirty=\"0\" zorder=\"-1\" fieldid=\"{fid}\"><hp:parameters cnt=\"1\" name=\"\"><hp:stringParam name=\"Path\">{esc_url}</hp:stringParam></hp:parameters></hp:fieldBegin></hp:ctrl><hp:ctrl><hp:fieldEnd beginIDRef=\"{fid}\" fieldid=\"{fid}\"/></hp:ctrl></hp:run>\n"
                        ));
                    }

                    if let Some(memo_txt) = p.memo.as_deref().filter(|s| !s.is_empty()) {
                        let fid = next_field_id;
                        next_field_id += 1;
                        let esc_memo = xml_escape(memo_txt);
                        xml.push_str(&format!(
                            "    <hp:run charPrIDRef=\"0\"><hp:ctrl><hp:fieldBegin id=\"{fid}\" type=\"USER_INFO\" name=\"yachae-memo\" editable=\"0\" dirty=\"0\" zorder=\"-1\" fieldid=\"{fid}\"><hp:parameters cnt=\"1\" name=\"\"><hp:stringParam name=\"Memo\">{esc_memo}</hp:stringParam></hp:parameters></hp:fieldBegin></hp:ctrl><hp:ctrl><hp:fieldEnd beginIDRef=\"{fid}\" fieldid=\"{fid}\"/></hp:ctrl></hp:run>\n"
                        ));
                    }

                    xml.push_str("  </hp:p>\n");
                }
                Block::Table(tbl) => {
                    let left_para_id = registry.intern_simple_para(Alignment::Left);
                    open_section_para(
                        &mut xml, &mut next_para_id, left_para_id, 0,
                        &mut pending_page_break, &mut pending_col_break,
                        &mut emitted_sec_pr, &sec_pr_xml,
                    );
                    xml.push_str("    <hp:run charPrIDRef=\"0\">\n");
                    write_table_xml(
                        &mut xml, tbl, next_obj_id, content_width, registry, &mut next_para_id,
                    );
                    next_obj_id += 1;
                    xml.push_str("      <hp:t/>\n");
                    xml.push_str("    </hp:run>\n");
                    xml.push_str("  </hp:p>\n");
                }
                Block::Image(img) => {
                    let align_id = registry.intern_simple_para(img.alignment.to_alignment());
                    open_section_para(
                        &mut xml, &mut next_para_id, align_id, 0,
                        &mut pending_page_break, &mut pending_col_break,
                        &mut emitted_sec_pr, &sec_pr_xml,
                    );
                    write_image_xml(&mut xml, img, next_obj_id);
                    next_obj_id += 1;
                    xml.push_str("  </hp:p>\n");
                }
                Block::TextBox(tb) => {
                    let tb_para_id = registry.intern_simple_para(tb.alignment);
                    open_section_para(
                        &mut xml, &mut next_para_id, tb_para_id, 0,
                        &mut pending_page_break, &mut pending_col_break,
                        &mut emitted_sec_pr, &sec_pr_xml,
                    );
                    write_textbox_xml(
                        &mut xml, tb, next_obj_id, content_width, registry, &mut next_para_id,
                    );
                    next_obj_id += 1;
                    xml.push_str("  </hp:p>\n");
                }
                Block::Shape(sh) => {
                    let wrap_id = registry.intern_simple_para(sh.alignment.to_alignment());
                    open_section_para(
                        &mut xml, &mut next_para_id, wrap_id, 0,
                        &mut pending_page_break, &mut pending_col_break,
                        &mut emitted_sec_pr, &sec_pr_xml,
                    );
                    write_shape_xml(
                        &mut xml, sh, next_obj_id, content_width, registry, &mut next_para_id,
                    );
                    next_obj_id += 1;
                    xml.push_str("  </hp:p>\n");
                }
            }
        }
    }

    xml.push_str("</hs:sec>\n");
    xml
}

fn build_sec_pr_xml(doc: &Document, registry: &mut StyleRegistry) -> String {
    let p = &doc.page;
    let width = mm_to_hwpunit(p.width_mm);
    let height = mm_to_hwpunit(p.height_mm);
    let left = mm_to_hwpunit(p.margin_left_mm);
    let right = mm_to_hwpunit(p.margin_right_mm);
    let top = mm_to_hwpunit(p.margin_top_mm);
    let bottom = mm_to_hwpunit(p.margin_bottom_mm);
    let header = mm_to_hwpunit(p.header_mm);
    let footer = mm_to_hwpunit(p.footer_mm);
    let gutter = mm_to_hwpunit(p.gutter_mm.max(0.0));
    let gutter_type = p.gutter_side.as_hwpx();
    let landscape = if p.landscape { "NARROWLY" } else { "WIDELY" };
    let col_count = p.columns.clamp(1, 3);
    let col_kind = p.col_kind.as_hwpx();
    let col_gap_hu = mm_to_hwpunit(p.col_gap_mm.clamp(0.0, 40.0));
    let col_line = if p.col_divider_line {
        "<hp:colLine type=\"SOLID\" width=\"0.12 mm\" color=\"#94A3B8\"/>"
    } else {
        ""
    };
    let line_grid = p.line_grid;
    let char_grid = p.char_grid;
    let start_page = p.page_num_start.max(1);
    let trimmed_tint = p.paper_tint.trim();
    let has_tint = !trimmed_tint.is_empty() && !trimmed_tint.eq_ignore_ascii_case(WHITE);
    let border_ref = if has_tint {
        let b_opt = p.page_border.then(|| "#475569".to_string());
        registry.intern_custom_border_fill(b_opt, p.paper_tint.clone())
    } else if p.page_border {
        2
    } else {
        1
    };

    let mut extra_ctrl = String::new();
    if !p.header_text.is_empty() {
        extra_ctrl.push_str(&format!(
            "      <hp:ctrl><hp:header id=\"\" applyPageType=\"BOTH\"><hp:subList><hp:p id=\"900001\" paraPrIDRef=\"1\" styleIDRef=\"0\"><hp:run charPrIDRef=\"0\"><hp:t>{}</hp:t></hp:run></hp:p></hp:subList></hp:header></hp:ctrl>\n",
            xml_escape(&p.header_text)
        ));
    }
    if !p.footer_text.is_empty() {
        extra_ctrl.push_str(&format!(
            "      <hp:ctrl><hp:footer id=\"\" applyPageType=\"BOTH\"><hp:subList><hp:p id=\"900002\" paraPrIDRef=\"2\" styleIDRef=\"0\"><hp:run charPrIDRef=\"0\"><hp:t>{}</hp:t></hp:run></hp:p></hp:subList></hp:footer></hp:ctrl>\n",
            xml_escape(&p.footer_text)
        ));
    }
    if let Some(pos_attr) = p.page_number_pos.as_hwpx() {
        let fmt_attr = p.page_num_format.as_hwpx();
        let side = if p.page_num_dash { "-" } else { "" };
        extra_ctrl.push_str(&format!(
            "      <hp:ctrl><hp:pageNum pos=\"{pos_attr}\" formatType=\"{fmt_attr}\" sideChar=\"{side}\"/></hp:ctrl>\n"
        ));
    }

    format!(
        r#"    <hp:run charPrIDRef="0">
      <hp:secPr id="" textDirection="HORIZONTAL" spaceColumns="1134" tabStop="8000" tabStopVal="4000" tabStopUnit="HWPUNIT" outlineShapeIDRef="1" memoShapeIDRef="0" textVerticalWidthHead="0" masterPageCnt="0">
        <hp:grid lineGrid="{line_grid}" charGrid="{char_grid}" wonggojiFormat="0"/>
        <hp:startNum pageStartsOn="BOTH" page="{start_page}" pic="0" tbl="0" equation="0"/>
        <hp:visibility hideFirstHeader="0" hideFirstFooter="0" hideFirstMasterPage="0" border="SHOW_ALL" fill="SHOW_ALL" hideFirstPageNum="0" hideFirstEmptyLine="0" showLineNumber="0"/>
        <hp:lineNumberShape restartType="0" countBy="0" distance="0" startNumber="0"/>
        <hp:pagePr landscape="{landscape}" width="{width}" height="{height}" gutterType="{gutter_type}">
          <hp:margin header="{header}" footer="{footer}" gutter="{gutter}" left="{left}" right="{right}" top="{top}" bottom="{bottom}"/>
        </hp:pagePr>
        <hp:pageBorderFill type="BOTH" borderFillIDRef="{border_ref}" textBorder="PAPER" headerInside="0" footerInside="0" fillArea="PAPER">
          <hp:offset left="1417" right="1417" top="1417" bottom="1417"/>
        </hp:pageBorderFill>
      </hp:secPr>
      <hp:ctrl>
        <hp:colPr id="" type="{col_kind}" layout="LEFT" colCount="{col_count}" sameSz="1" sameGap="{col_gap_hu}">{col_line}</hp:colPr>
      </hp:ctrl>
{extra_ctrl}    </hp:run>
"#
    )
}
