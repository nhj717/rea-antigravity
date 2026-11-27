use crate::config::palette::{BLACK, HR_STROKE_GRAY, WHITE};
use crate::model::{pt_to_hwpunit, ListKind};

use super::styles::StyleRegistry;
use super::{rgb_to_owpml_bgr_hex, xml_escape};

const FONTFACE_LANGS: &[&str] = &[
    "HANGUL", "LATIN", "HANJA", "JAPANESE", "OTHER", "SYMBOL", "USER",
];

// Built-in borderFills: 1=none, 2=solid cell, 3=blue header, 4=green header, 5=gray header, 6=textbox
const BUILTIN_BORDER_FILLS: &[(usize, &str, &str, &str, Option<&str>)] = &[
    (1, "NONE", "0.1 mm", BLACK, None),
    (2, "SOLID", "0.12 mm", HR_STROKE_GRAY, Some(WHITE)),
    (3, "SOLID", "0.12 mm", "#D37C2B", Some("#FCF1E8")),
    (4, "SOLID", "0.12 mm", "#5A852F", Some("#EAF4E6")),
    (5, "SOLID", "0.12 mm", "#666666", Some("#F7F2ED")),
    (6, "SOLID", "0.25 mm", "#D37C2B", Some("#FFF7F0")),
];

fn write_border_fill(
    xml: &mut String,
    id: usize,
    border_type: &str,
    border_width: &str,
    border_color: &str,
    fill_color: Option<&str>,
) {
    xml.push_str(&format!(
        r##"      <hh:borderFill id="{id}" threeD="0" shadow="0" centerLine="NONE" breakCellSeparateLine="0">
        <hh:slash type="NONE" Crooked="0" isCounter="0"/>
        <hh:backSlash type="NONE" Crooked="0" isCounter="0"/>
        <hh:leftBorder type="{border_type}" width="{border_width}" color="{border_color}"/>
        <hh:rightBorder type="{border_type}" width="{border_width}" color="{border_color}"/>
        <hh:topBorder type="{border_type}" width="{border_width}" color="{border_color}"/>
        <hh:bottomBorder type="{border_type}" width="{border_width}" color="{border_color}"/>
        <hh:diagonal type="SOLID" width="0.1 mm" color="#000000"/>
"##
    ));
    if let Some(fill) = fill_color {
        xml.push_str(&format!(
            "        <hc:fillBrush><hc:winBrush faceColor=\"{fill}\" hatchColor=\"#999999\" alpha=\"0\"/></hc:fillBrush>\n"
        ));
    }
    xml.push_str("      </hh:borderFill>\n");
}

pub(super) fn build_header_xml(registry: &StyleRegistry) -> String {
    let mut xml = String::new();
    xml.push_str(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<hh:head xmlns:ha="http://www.hancom.co.kr/hwpml/2011/app" xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hp10="http://www.hancom.co.kr/hwpml/2016/paragraph" xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core" xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head" version="1.4" secCnt="1">
  <hh:beginNum page="1" footnote="1" endnote="1" pic="1" tbl="1" equation="1"/>
  <hh:refList>
    <hh:fontfaces itemCnt="7">
"#,
    );

    let font_cnt = registry.font_names.len();
    for lang in FONTFACE_LANGS {
        xml.push_str(&format!(
            "      <hh:fontface lang=\"{lang}\" fontCnt=\"{font_cnt}\">\n"
        ));
        for (fid, fname) in registry.font_names.iter().enumerate() {
            xml.push_str(&format!(
                "        <hh:font id=\"{fid}\" face=\"{}\" type=\"TTF\" isEmbedded=\"0\"/>\n",
                xml_escape(fname)
            ));
        }
        xml.push_str("      </hh:fontface>\n");
    }
    xml.push_str("    </hh:fontfaces>\n");

    let bf_cnt = BUILTIN_BORDER_FILLS.len() + registry.extra_border_fills.len();
    xml.push_str(&format!("    <hh:borderFills itemCnt=\"{bf_cnt}\">\n"));
    for &(id, b_type, b_w, b_col, f_col) in BUILTIN_BORDER_FILLS {
        write_border_fill(&mut xml, id, b_type, b_w, b_col, f_col);
    }
    for (idx, (border_opt, fill_rgb)) in registry.extra_border_fills.iter().enumerate() {
        let b_id = 7 + idx;
        let (b_type, b_col) = match border_opt {
            Some(rgb) => ("SOLID", xml_escape(&rgb_to_owpml_bgr_hex(rgb))),
            None => ("NONE", BLACK.to_string()),
        };
        let f_col = xml_escape(&rgb_to_owpml_bgr_hex(fill_rgb));
        write_border_fill(&mut xml, b_id, b_type, "0.25 mm", &b_col, Some(&f_col));
    }
    xml.push_str("    </hh:borderFills>\n");

    xml.push_str(&format!(
        "    <hh:charProperties itemCnt=\"{}\">\n",
        registry.char_styles.len()
    ));
    for (id, st) in registry.char_styles.iter().enumerate() {
        let height = pt_to_hwpunit(st.font_size_pt).max(100);
        let color = xml_escape(&rgb_to_owpml_bgr_hex(&st.text_color));
        let shade = st
            .highlight_color
            .as_deref()
            .map(|c| xml_escape(&rgb_to_owpml_bgr_hex(c)))
            .unwrap_or_else(|| "#FFFFFFFF".to_string());
        let fid = registry.font_id(&st.font_name);
        let lfid = st
            .latin_font_name
            .as_deref()
            .map(|n| registry.font_id(n))
            .unwrap_or(fid);
        let ratio = st.char_ratio.clamp(50, 200);
        let spacing = st.char_spacing.clamp(-50, 50);
        let rel_sz = st.rel_size_pct.clamp(10, 250);
        let offset = if st.superscript {
            30
        } else if st.subscript {
            -30
        } else {
            st.offset_pct.clamp(-100, 100)
        };
        let cbf_id = if let Some(bc) = &st.border_color {
            let fill = st
                .highlight_color
                .clone()
                .unwrap_or_else(|| WHITE.to_string());
            registry
                .extra_border_fills
                .iter()
                .position(|(eb, ef)| {
                    eb.as_deref() == Some(bc.trim().to_ascii_uppercase().as_str())
                        && ef == &fill.trim().to_ascii_uppercase()
                })
                .map(|p| 7 + p)
                .unwrap_or(1)
        } else {
            1
        };

        xml.push_str(&format!(
            r#"      <hh:charPr id="{id}" height="{height}" textColor="{color}" shadeColor="{shade}" useFontSpace="0" useKerning="0" symMark="NONE" borderFillIDRef="{cbf_id}">
        <hh:fontRef hangul="{fid}" latin="{lfid}" hanja="{fid}" japanese="{fid}" other="{fid}" symbol="{fid}" user="{fid}"/>
        <hh:ratio hangul="{ratio}" latin="{ratio}" hanja="{ratio}" japanese="{ratio}" other="{ratio}" symbol="{ratio}" user="{ratio}"/>
        <hh:spacing hangul="{spacing}" latin="{spacing}" hanja="{spacing}" japanese="{spacing}" other="{spacing}" symbol="{spacing}" user="{spacing}"/>
        <hh:relSz hangul="{rel_sz}" latin="{rel_sz}" hanja="{rel_sz}" japanese="{rel_sz}" other="{rel_sz}" symbol="{rel_sz}" user="{rel_sz}"/>
        <hh:offset hangul="{offset}" latin="{offset}" hanja="{offset}" japanese="{offset}" other="{offset}" symbol="{offset}" user="{offset}"/>
"#
        ));
        if st.bold {
            xml.push_str("        <hh:bold/>\n");
        }
        if st.italic {
            xml.push_str("        <hh:italic/>\n");
        }
        if st.underline {
            xml.push_str(&format!(
                "        <hh:underline type=\"BOTTOM\" shape=\"SOLID\" color=\"{color}\"/>\n"
            ));
        } else {
            xml.push_str("        <hh:underline type=\"NONE\" shape=\"SOLID\" color=\"#000000\"/>\n");
        }
        if st.strikethrough {
            xml.push_str(&format!(
                "        <hh:strikeout shape=\"SOLID\" color=\"{color}\"/>\n"
            ));
        }
        if st.emboss {
            xml.push_str("        <hh:emboss/>\n");
        }
        if st.engrave {
            xml.push_str("        <hh:engraver/>\n");
        }
        if st.superscript {
            xml.push_str("        <hh:suplerscript/>\n");
        }
        if st.subscript {
            xml.push_str("        <hh:subscript/>\n");
        }
        let out_t = if st.outline { "SOLID" } else { "NONE" };
        let sh_t = if st.shadow { "DROP" } else { "NONE" };
        xml.push_str(&format!(
            "        <hh:outline type=\"{out_t}\"/>\n        <hh:shadow type=\"{sh_t}\" color=\"#C0C0C0\" offsetX=\"10\" offsetY=\"10\"/>\n      </hh:charPr>\n"
        ));
    }
    xml.push_str("    </hh:charProperties>\n");

    xml.push_str(&format!(
        "    <hh:tabProperties itemCnt=\"{}\">\n",
        registry.tab_lists.len()
    ));
    for (tid, tabs) in registry.tab_lists.iter().enumerate() {
        if tabs.is_empty() {
            xml.push_str(&format!(
                "      <hh:tabPr id=\"{tid}\" autoTabLeft=\"0\" autoTabRight=\"0\"/>\n"
            ));
        } else {
            xml.push_str(&format!(
                "      <hh:tabPr id=\"{tid}\" autoTabLeft=\"0\" autoTabRight=\"0\">\n"
            ));
            for ts in tabs {
                let pos = pt_to_hwpunit(ts.pos_pt.max(0.0));
                xml.push_str(&format!(
                    "        <hh:tabItem pos=\"{pos}\" type=\"{}\" leader=\"{}\" unit=\"HWPUNIT\"/>\n",
                    ts.align.as_hwpx(),
                    ts.leader.as_hwpx(),
                ));
            }
            xml.push_str("      </hh:tabPr>\n");
        }
    }
    xml.push_str("    </hh:tabProperties>\n");
    xml.push_str(
        r#"    <hh:numberings itemCnt="3">
      <hh:numbering id="1" start="1">
        <hh:paraHead start="1" level="1" align="LEFT" useInstWidth="1" autoIndent="1" widthAdjust="0" textOffsetType="PERCENT" textOffset="50" numFormat="DIGIT" charPrIDRef="4294967295" checkable="0">^1.</hh:paraHead>
      </hh:numbering>
      <hh:numbering id="2" start="1">
        <hh:paraHead start="1" level="1" align="LEFT" useInstWidth="1" autoIndent="1" widthAdjust="0" textOffsetType="PERCENT" textOffset="50" numFormat="HANGUL_SYLLABLE" charPrIDRef="4294967295" checkable="0">^1.</hh:paraHead>
      </hh:numbering>
      <hh:numbering id="3" start="1">
        <hh:paraHead start="1" level="1" align="LEFT" useInstWidth="1" autoIndent="1" widthAdjust="0" textOffsetType="PERCENT" textOffset="50" numFormat="CIRCLED_DIGIT" charPrIDRef="4294967295" checkable="0">^1</hh:paraHead>
      </hh:numbering>
    </hh:numberings>
    <hh:bullets itemCnt="1">
      <hh:bullet id="1" char="•" useImage="0">
        <hh:paraHead level="0" align="LEFT" useInstWidth="0" autoIndent="1" widthAdjust="0" textOffsetType="PERCENT" textOffset="50" numFormat="DIGIT" charPrIDRef="4294967295" checkable="0"/>
      </hh:bullet>
    </hh:bullets>
"#,
    );

    xml.push_str(&format!(
        "    <hh:paraProperties itemCnt=\"{}\">\n",
        registry.para_styles.len()
    ));
    for (id, ps) in registry.para_styles.iter().enumerate() {
        let h_align = ps.alignment.as_hwpx();
        let grid = u8::from(ps.use_line_grid);
        let b_latin = if ps.break_latin_word { "KEEP_WORD" } else { "BREAK_WORD" };
        let b_non_latin = if ps.break_hangul_word { "KEEP_WORD" } else { "BREAK_WORD" };
        let wo = u8::from(ps.widow_orphan);
        let kwn = u8::from(ps.keep_with_next);
        let kl = u8::from(ps.keep_lines);
        let pbb = u8::from(ps.page_break_before);
        let (head_type, head_id) = match ps.list_kind {
            ListKind::None => ("NONE", 0),
            ListKind::Bullet => ("BULLET", 1),
            ListKind::Numbered => ("NUMBER", 1),
            ListKind::KoreanGanada => ("NUMBER", 2),
            ListKind::Circled => ("NUMBER", 3),
        };
        xml.push_str(&format!(
            r#"      <hh:paraPr id="{id}" tabPrIDRef="{tab_ref}" condense="0" fontLineHeight="0" snapToGrid="{grid}" suppressLineNumbers="0" checked="0">
        <hh:align horizontal="{h_align}" vertical="BASELINE"/>
        <hh:heading type="{head_type}" idRef="{head_id}" level="0"/>
        <hh:breakSetting breakLatinWord="{b_latin}" breakNonLatinWord="{b_non_latin}" widowOrphan="{wo}" keepWithNext="{kwn}" keepLines="{kl}" pageBreakBefore="{pbb}" lineWrap="BREAK"/>
        <hh:autoSpacing eAsianEng="0" eAsianNum="0"/>
        <hh:margin>
          <hc:intent value="{first_indent}" unit="HWPUNIT"/>
          <hc:left value="{left_indent}" unit="HWPUNIT"/>
          <hc:right value="{right_indent}" unit="HWPUNIT"/>
          <hc:prev value="{space_before}" unit="HWPUNIT"/>
          <hc:next value="{space_after}" unit="HWPUNIT"/>
        </hh:margin>
        <hh:lineSpacing type="{ls_type}" value="{ls}" unit="HWPUNIT"/>
        <hh:border borderFillIDRef="{bf_ref}" offsetLeft="0" offsetRight="0" offsetTop="0" offsetBottom="0" connect="0" ignoreMargin="0"/>
      </hh:paraPr>
"#,
            tab_ref = ps.tab_pr_id,
            first_indent = ps.first_indent_hu,
            left_indent = ps.left_indent_hu,
            right_indent = ps.right_indent_hu,
            space_before = ps.space_before_hu,
            space_after = ps.space_after_hu,
            ls_type = ps.line_spacing_kind.as_hwpx(),
            ls = ps.line_spacing_pct,
            bf_ref = ps.border_fill_id,
        ));
    }
    xml.push_str(
        r#"    </hh:paraProperties>
    <hh:styles itemCnt="5">
      <hh:style id="0" type="PARA" name="바탕글" engName="Normal" paraPrIDRef="0" charPrIDRef="0" nextStyleIDRef="0" langID="1042" lockForm="0"/>
      <hh:style id="1" type="PARA" name="제목 1" engName="Heading 1" paraPrIDRef="1" charPrIDRef="0" nextStyleIDRef="0" langID="1042" lockForm="0"/>
      <hh:style id="2" type="PARA" name="제목 2" engName="Heading 2" paraPrIDRef="1" charPrIDRef="0" nextStyleIDRef="0" langID="1042" lockForm="0"/>
      <hh:style id="3" type="PARA" name="제목 3" engName="Heading 3" paraPrIDRef="1" charPrIDRef="0" nextStyleIDRef="0" langID="1042" lockForm="0"/>
      <hh:style id="4" type="PARA" name="인용구" engName="Quote" paraPrIDRef="1" charPrIDRef="0" nextStyleIDRef="0" langID="1042" lockForm="0"/>
    </hh:styles>
  </hh:refList>
</hh:head>
"#,
    );

    xml
}
