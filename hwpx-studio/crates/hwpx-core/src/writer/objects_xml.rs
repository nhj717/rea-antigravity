use crate::config::palette::{HANCOM_BLUE_ACCENT, TEXTBOX_DEFAULT_FILL};
use crate::model::{
    mm_to_hwpunit, Alignment, CharStyle, ColumnKind, ImageBlock, ObjectWrap, ShapeBlock,
    ShapeKind, Table, TableStylePreset, TextBoxBlock,
};

use super::styles::{custom_cell_colors, StyleRegistry};
use super::{rgb_to_owpml_bgr_hex, write_text_element, xml_escape};

pub(super) fn write_image_xml(xml: &mut String, img: &ImageBlock, obj_id: u64) {
    let w = mm_to_hwpunit(img.width_mm.clamp(20.0, 170.0));
    let h = (w as f32 * 0.65) as u32;
    let h_align = img.alignment.as_hwpx();
    let wrap = img.wrap_mode.as_hwpx();
    xml.push_str(&format!(
        r#"    <hp:run charPrIDRef="0">
      <hp:pic id="{obj_id}" zOrder="0" numberingType="PICTURE" textWrap="{wrap}" textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" href="" groupLevel="0" instid="{obj_id}" reverse="0">
        <hp:sz width="{w}" widthRelTo="ABSOLUTE" height="{h}" heightRelTo="ABSOLUTE" protect="0"/>
        <hp:pos treatAsChar="1" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="{h_align}" vertOffset="0" horzOffset="0"/>
        <hc:img binaryItemIDRef="{id}" bright="0" contrast="0" effect="REAL_PIC" alpha="0"/>
      </hp:pic>
      <hp:t>{cap}</hp:t>
    </hp:run>
"#,
        id = xml_escape(&img.id),
        cap = xml_escape(&img.caption),
    ));
}

pub(super) fn write_textbox_xml(
    xml: &mut String,
    tb: &TextBoxBlock,
    obj_id: u64,
    content_width: u32,
    registry: &mut StyleRegistry,
    next_para_id: &mut u64,
) {
    let bold_id = registry.intern_char(&CharStyle {
        bold: true,
        ..tb.text_style.clone()
    });
    let body_cid = registry.intern_char(&tb.text_style);
    let para_id = registry.intern_simple_para(tb.alignment);
    let bf_id = registry.intern_box_border_fill(&tb.border_color, &tb.fill_color);
    let h_align = match tb.alignment {
        Alignment::Center => "CENTER",
        Alignment::Right => "RIGHT",
        _ => "LEFT",
    };
    let wrap = tb.wrap_mode.as_hwpx();
    let tc_name = if tb.border_color.eq_ignore_ascii_case(HANCOM_BLUE_ACCENT)
        && tb.fill_color.eq_ignore_ascii_case(TEXTBOX_DEFAULT_FILL)
    {
        "yachae-textbox".to_string()
    } else {
        format!(
            "yachae-textbox:{}:{}",
            xml_escape(&tb.border_color),
            xml_escape(&tb.fill_color)
        )
    };
    xml.push_str(&format!(
        r#"    <hp:run charPrIDRef="0">
      <hp:tbl id="{obj_id}" zOrder="0" numberingType="NONE" textWrap="{wrap}" textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" pageBreak="CELL" repeatHeader="0" rowCnt="1" colCnt="1" cellSpacing="0" borderFillIDRef="{bf_id}" noAdjust="0">
        <hp:sz width="{content_width}" widthRelTo="ABSOLUTE" height="4200" heightRelTo="ABSOLUTE" protect="0"/>
        <hp:pos treatAsChar="1" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="{h_align}" vertOffset="0" horzOffset="0"/>
        <hp:tr>
          <hp:tc name="{tc_name}" header="0" hasMargin="0" protect="0" editable="0" dirty="0" borderFillIDRef="{bf_id}">
            <hp:subList id="" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="CENTER">
              <hp:p id="{p1}" paraPrIDRef="{para_id}" styleIDRef="0"><hp:run charPrIDRef="{bold_id}">"#,
        p1 = *next_para_id,
    ));
    *next_para_id += 1;
    write_text_element(xml, &tb.title);
    xml.push_str(&format!(
        "</hp:run></hp:p>\n              <hp:p id=\"{p2}\" paraPrIDRef=\"{para_id}\" styleIDRef=\"0\"><hp:run charPrIDRef=\"{body_cid}\">",
        p2 = *next_para_id
    ));
    *next_para_id += 1;
    write_text_element(xml, &tb.text);
    xml.push_str(&format!(
        r#"</hp:run></hp:p>
            </hp:subList>
            <hp:cellAddr colAddr="0" rowAddr="0"/>
            <hp:cellSpan colSpan="1" rowSpan="1"/>
            <hp:cellSz width="{content_width}" height="4200"/>
            <hp:cellMargin left="700" right="700" top="400" bottom="400"/>
          </hp:tc>
        </hp:tr>
      </hp:tbl>
      <hp:t/>
    </hp:run>
"#
    ));
}

pub(super) fn write_shape_xml(
    xml: &mut String,
    sh: &ShapeBlock,
    obj_id: u64,
    content_width: u32,
    registry: &mut StyleRegistry,
    next_para_id: &mut u64,
) {
    let w = mm_to_hwpunit(sh.width_mm.max(10.0)).min(content_width);
    let h = mm_to_hwpunit(sh.height_mm.max(8.0));
    let h_align = sh.alignment.as_hwpx();
    let wrap = sh.wrap_mode.as_hwpx();
    let sh_cid = registry.intern_char(&sh.text_style);
    let text_para_id = registry.intern_simple_para(sh.text_alignment);
    let stroke_col = xml_escape(&rgb_to_owpml_bgr_hex(&sh.stroke_color));
    let fill_col = xml_escape(&rgb_to_owpml_bgr_hex(&sh.fill_color));
    let p1 = *next_para_id;
    *next_para_id += 1;

    let (tag, extra_attr) = match sh.kind {
        ShapeKind::Ellipse => (
            "hp:ellipse",
            " intervalDirty=\"0\" hasArcPr=\"0\" arcType=\"NORMAL\"",
        ),
        ShapeKind::RoundedRect => ("hp:rect", " ratio=\"20\""),
        ShapeKind::Rectangle => ("hp:rect", " ratio=\"0\""),
        ShapeKind::ArrowRight => ("hp:rect", " ratio=\"0\" name=\"yachae-shape:arrow\""),
        ShapeKind::Callout => ("hp:rect", " ratio=\"15\" name=\"yachae-shape:callout\""),
    };

    xml.push_str(&format!(
        r##"    <hp:run charPrIDRef="0">
      <{tag} id="{obj_id}" zOrder="0" numberingType="PICTURE" textWrap="{wrap}" textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" href="" groupLevel="0" instid="{obj_id}"{extra_attr}>
        <hp:sz width="{w}" widthRelTo="ABSOLUTE" height="{h}" heightRelTo="ABSOLUTE" protect="0"/>
        <hp:pos treatAsChar="1" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="{h_align}" vertOffset="0" horzOffset="0"/>
        <hp:lineShape color="{stroke_col}" width="42" style="SOLID" endCap="FLAT" headStyle="NORMAL" tailStyle="NORMAL" headfill="1" tailfill="1" headSz="MEDIUM_MEDIUM" tailSz="MEDIUM_MEDIUM" outlineStyle="NORMAL" alpha="0"/>
        <hc:fillBrush><hc:winBrush faceColor="{fill_col}" hatchColor="#999999" alpha="0"/></hc:fillBrush>
        <hp:drawText lastWidth="{w}" name="" editable="0">
          <hp:subList id="" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="CENTER" linkListIDRef="0" linkListNextIDRef="0" textWidth="0" textHeight="0" hasTextRef="0" hasNumRef="0">
            <hp:p id="{p1}" paraPrIDRef="{text_para_id}" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0"><hp:run charPrIDRef="{sh_cid}">"##,
    ));
    write_text_element(xml, &sh.text);
    xml.push_str(&format!(
        r#"</hp:run></hp:p>
          </hp:subList>
        </hp:drawText>
      </{tag}>
      <hp:t/>
    </hp:run>
"#
    ));
}

pub(super) fn write_table_xml(
    xml: &mut String,
    tbl: &Table,
    tbl_id: u64,
    content_width: u32,
    registry: &mut StyleRegistry,
    next_para_id: &mut u64,
) {
    let row_cnt = tbl.row_count().max(1);
    let col_cnt = tbl.col_count().max(1);
    let weights = tbl.normalized_col_weights();
    let col_widths: Vec<u32> = weights
        .iter()
        .map(|w| ((content_width as f32 * *w).round() as u32).max(1600))
        .collect();
    let row_height: u32 = 2400;
    let _unused: Option<(ColumnKind, ObjectWrap)> = None;
    let total_height = row_height * row_cnt as u32;

    let header_border_id = match tbl.style {
        TableStylePreset::HancomBlue => 3,
        TableStylePreset::YachaeGreen => 4,
        TableStylePreset::Classic | TableStylePreset::Striped => 5,
    };

    xml.push_str(&format!(
        r#"      <hp:tbl id="{tbl_id}" zOrder="0" numberingType="TABLE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" pageBreak="CELL" repeatHeader="1" rowCnt="{row_cnt}" colCnt="{col_cnt}" cellSpacing="0" borderFillIDRef="2" noAdjust="0">
        <hp:sz width="{content_width}" widthRelTo="ABSOLUTE" height="{total_height}" heightRelTo="ABSOLUTE" protect="0"/>
        <hp:pos treatAsChar="1" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="0" horzOffset="0"/>
        <hp:outMargin left="283" right="283" top="283" bottom="283"/>
        <hp:inMargin left="510" right="510" top="141" bottom="141"/>
"#
    ));

    for (r_idx, row) in tbl.rows.iter().enumerate() {
        xml.push_str("        <hp:tr>\n");
        for (c_idx, cell) in row.cells.iter().enumerate() {
            if cell.hidden {
                continue;
            }
            let border_id = if let Some((border_rgb, fill_rgb)) =
                custom_cell_colors(tbl.style, cell)
            {
                registry.intern_box_border_fill(border_rgb, fill_rgb)
            } else if cell.is_header {
                header_border_id
            } else {
                2
            };
            let header_flag = if cell.is_header { 1 } else { 0 };
            let char_style = cell.to_char_style();
            let char_pr_id = registry.intern_char(&char_style);
            let cell_para_id = registry.intern_simple_para(cell.alignment);
            let v_align = cell.vert_align.as_hwpx();
            let span = cell.col_span.max(1) as usize;
            let cell_w: u32 = (c_idx..(c_idx + span).min(col_widths.len()))
                .map(|k| col_widths[k])
                .sum::<u32>()
                .max(1600);
            let cell_h = row_height * cell.row_span.max(1);

            xml.push_str(&format!(
                r#"          <hp:tc name="" header="{header_flag}" hasMargin="0" protect="0" editable="0" dirty="0" borderFillIDRef="{border_id}">
            <hp:subList id="" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="{v_align}" linkListIDRef="0" linkListNextIDRef="0" textWidth="0" textHeight="0" hasTextRef="0" hasNumRef="0">
              <hp:p id="{pid}" paraPrIDRef="{cell_para_id}" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0">
                <hp:run charPrIDRef="{char_pr_id}">"#,
                pid = *next_para_id,
            ));
            *next_para_id += 1;
            write_text_element(xml, &cell.text);
            xml.push_str(&format!(
                r#"</hp:run>
              </hp:p>
            </hp:subList>
            <hp:cellAddr colAddr="{c_idx}" rowAddr="{r_idx}"/>
            <hp:cellSpan colSpan="{cs}" rowSpan="{rs}"/>
            <hp:cellSz width="{cell_w}" height="{cell_h}"/>
            <hp:cellMargin left="510" right="510" top="141" bottom="141"/>
          </hp:tc>
"#,
                cs = cell.col_span.max(1),
                rs = cell.row_span.max(1),
            ));
        }
        xml.push_str("        </hp:tr>\n");
    }

    xml.push_str("      </hp:tbl>\n");
}
