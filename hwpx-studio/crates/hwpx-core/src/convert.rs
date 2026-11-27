use crate::model::{
    Alignment, Block, CharStyle, Document, HeadingLevel, ListKind, Metadata, PageSettings, Paragraph,
    Run, Table, TableCell, TableRow, TableStylePreset,
};

pub fn to_markdown(doc: &Document) -> String {
    let mut out = String::new();
    for (idx, block) in doc.blocks.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        match block {
            Block::Paragraph(p) => {
                match p.heading {
                    HeadingLevel::H1 => out.push_str("# "),
                    HeadingLevel::H2 => out.push_str("## "),
                    HeadingLevel::H3 => out.push_str("### "),
                    HeadingLevel::Quote => out.push_str("> "),
                    HeadingLevel::Body => {
                        if p.list_kind == ListKind::Bullet {
                            out.push_str("- ");
                        } else if p.list_kind == ListKind::Numbered {
                            out.push_str("1. ");
                        }
                    }
                }
                for run in &p.runs {
                    let mut text = run.text.clone();
                    if p.heading == HeadingLevel::Body && !text.trim().is_empty() {
                        if run.style.bold && run.style.italic {
                            text = format!("***{text}***");
                        } else if run.style.bold {
                            text = format!("**{text}**");
                        } else if run.style.italic {
                            text = format!("*{text}*");
                        }
                        if run.style.strikethrough {
                            text = format!("~~{text}~~");
                        }
                    }
                    out.push_str(&text);
                }
                out.push('\n');
            }
            Block::Table(tbl) => {
                for (r_idx, row) in tbl.rows.iter().enumerate() {
                    out.push('|');
                    for cell in &row.cells {
                        let clean = cell.text.replace('\n', " ").replace('|', "\\|");
                        out.push_str(&format!(" {clean} |"));
                    }
                    out.push('\n');
                    if r_idx == 0 {
                        out.push('|');
                        for _ in &row.cells {
                            out.push_str(" --- |");
                        }
                        out.push('\n');
                    }
                }
            }
            Block::Image(img) => {
                out.push_str(&format!("![{}]({})\n", img.caption, img.filename));
            }
            Block::TextBox(tb) => {
                out.push_str(&format!("> **{}**\n> {}\n", tb.title, tb.text));
            }
            Block::Shape(sh) => {
                out.push_str(&format!("> [{}] {}\n", sh.kind.label(), sh.text));
            }
            Block::HorizontalRule => out.push_str("---\n"),
            Block::PageBreak | Block::ColumnBreak => out.push_str("\n---\n"),
        }
    }
    out
}

pub fn from_markdown(md: &str, title: impl Into<String>) -> Document {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = md.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim_end();
        if line.trim().is_empty() {
            i += 1;
            continue;
        }

        if line.trim() == "---" || line.trim() == "***" {
            blocks.push(Block::HorizontalRule);
            i += 1;
            continue;
        }

        if line.trim_start().starts_with('|') && line.trim_end().ends_with('|') {
            let mut rows = Vec::new();
            let mut row_idx = 0usize;
            while i < lines.len() {
                let l = lines[i].trim();
                if !(l.starts_with('|') && l.ends_with('|')) {
                    break;
                }
                let inner = &l[1..l.len() - 1];
                let parts: Vec<&str> = inner.split('|').map(|s| s.trim()).collect();
                let is_sep = parts
                    .iter()
                    .all(|p| !p.is_empty() && p.chars().all(|c| c == '-' || c == ':'));
                if !is_sep {
                    let cells = parts
                        .into_iter()
                        .map(|text| {
                            if row_idx == 0 {
                                TableCell::header(text)
                            } else {
                                TableCell::text(text)
                            }
                        })
                        .collect();
                    rows.push(TableRow { cells });
                    row_idx += 1;
                }
                i += 1;
            }
            if !rows.is_empty() {
                let cols = rows.iter().map(|r| r.cells.len()).max().unwrap_or(1);
                blocks.push(Block::Table(Table {
                    style: TableStylePreset::HancomBlue,
                    col_weights: vec![1.0; cols],
                    rows,
                }));
            }
            continue;
        }

        if let Some(rest) = line.strip_prefix("### ") {
            blocks.push(Block::Paragraph(Paragraph::new_heading(
                HeadingLevel::H3,
                rest.trim(),
            )));
        } else if let Some(rest) = line.strip_prefix("## ") {
            blocks.push(Block::Paragraph(Paragraph::new_heading(
                HeadingLevel::H2,
                rest.trim(),
            )));
        } else if let Some(rest) = line.strip_prefix("# ") {
            blocks.push(Block::Paragraph(Paragraph::new_heading(
                HeadingLevel::H1,
                rest.trim(),
            )));
        } else if let Some(rest) = line.strip_prefix("> ") {
            blocks.push(Block::Paragraph(Paragraph::new_heading(
                HeadingLevel::Quote,
                rest.trim(),
            )));
        } else if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            blocks.push(Block::Paragraph(Paragraph {
                list_kind: ListKind::Bullet,
                ..Paragraph::new_text(rest.trim())
            }));
        } else {
            blocks.push(Block::Paragraph(Paragraph {
                heading: HeadingLevel::Body,
                alignment: Alignment::Justify,
                runs: vec![Run::styled(line, CharStyle::default())],
                ..Paragraph::new_text("")
            }));
        }
        i += 1;
    }

    if blocks.is_empty() {
        blocks.push(Block::Paragraph(Paragraph::new_text("")));
    }

    Document {
        metadata: Metadata {
            title: title.into(),
            ..Metadata::default()
        },
        page: PageSettings::a4(),
        blocks,
        revisions: Vec::new(),
        styles: Document::default_styles(),
        warnings: Vec::new(),
    }
}

pub fn to_html(doc: &Document) -> String {
    let mut out = String::new();
    out.push_str("<!DOCTYPE html>\n<html lang=\"ko\">\n<head>\n<meta charset=\"UTF-8\">\n");
    out.push_str(&format!("<title>{}</title>\n", html_escape(&doc.metadata.title)));
    let border_css = if doc.page.page_border {
        "border: 1px solid #334155;"
    } else {
        ""
    };
    let cols = doc.page.columns.clamp(1, 3);
    let (page_w, page_h) = if doc.page.landscape {
        (doc.page.height_mm, doc.page.width_mm)
    } else {
        (doc.page.width_mm, doc.page.height_mm)
    };
    out.push_str(&format!(
        "<style>
@page {{ size: {page_w}mm {page_h}mm; margin: 0; }}
body {{ font-family: 'HCR Batang', 'Malgun Gothic', 'Apple SD Gothic Neo', sans-serif; background: #e5e8ee; margin: 0; padding: 2rem; color: #111827; }}
.page {{ background: {}; max-width: {page_w}mm; min-height: {page_h}mm; margin: 0 auto; padding: {}mm {}mm {}mm {}mm; box-shadow: 0 4px 20px rgba(0,0,0,0.1); box-sizing: border-box; {border_css} column-count: {cols}; }}
table {{ border-collapse: collapse; width: 100%; margin: 1rem 0; break-inside: avoid; table-layout: fixed; }}
th, td {{ border: 1px solid #94a3b8; padding: 6px 10px; text-align: left; word-break: break-word; }}
th {{ background: #e8f1fc; font-weight: 700; }}
.textbox {{ border: 1.5px solid #2b7cd3; background: #f0f7ff; padding: 12px 16px; margin: 1rem 0; border-radius: 4px; }}
.page-break {{ page-break-before: always; border-top: 1px dashed #94a3b8; margin: 2rem 0; }}
.footnote-note {{ font-size: 8.5pt; color: #64748b; margin-top: 2px; }}
header.doc-header {{ font-size: 9pt; color: #64748b; border-bottom: 1px solid #e2e8f0; padding-bottom: 4px; margin-bottom: 1rem; }}
footer.doc-footer {{ font-size: 9pt; color: #64748b; border-top: 1px solid #e2e8f0; padding-top: 4px; margin-top: 2rem; text-align: center; }}
@media print {{ body {{ background: white; padding: 0; }} .page {{ box-shadow: none; }} }}
</style>\n</head>\n<body>\n<main class=\"page\">\n",
        doc.page.paper_tint,
        doc.page.margin_top_mm,
        doc.page.margin_right_mm,
        doc.page.margin_bottom_mm,
        doc.page.margin_left_mm,
    ));

    if !doc.page.header_text.is_empty() {
        out.push_str(&format!(
            "<header class=\"doc-header\">{}</header>\n",
            html_escape(&doc.page.header_text)
        ));
    }

    let mut list_counter: usize = 0;
    let mut prev_list_kind = ListKind::None;

    for block in &doc.blocks {
        match block {
            Block::Paragraph(p) => {
                if p.list_kind != ListKind::None && p.list_kind == prev_list_kind {
                    list_counter += 1;
                } else {
                    list_counter = 0;
                }
                prev_list_kind = p.list_kind;
                let prefix = p.list_kind.marker(list_counter);

                let tag = match p.heading {
                    HeadingLevel::H1 => "h1",
                    HeadingLevel::H2 => "h2",
                    HeadingLevel::H3 => "h3",
                    HeadingLevel::Quote => "blockquote",
                    HeadingLevel::Body => "p",
                };
                let align = match p.alignment {
                    Alignment::Left => "left",
                    Alignment::Center => "center",
                    Alignment::Right => "right",
                    Alignment::Justify | Alignment::Distribute | Alignment::Divide => "justify",
                };
                let indent = p.indent_level as usize * 24;
                let lh = p.line_spacing_pct as f32 / 100.0;
                let mut p_css = format!(
                    "text-align:{align};margin-left:{indent}px;margin-right:{}pt;margin-top:{}pt;margin-bottom:{}pt;line-height:{lh};",
                    p.right_indent_pt.max(0.0),
                    p.space_before_pt.max(0.0),
                    p.space_after_pt.max(0.0),
                );
                if p.first_line_indent_pt.abs() > 0.05 {
                    p_css.push_str(&format!("text-indent:{}pt;", p.first_line_indent_pt));
                }
                out.push_str(&format!("<{tag} style=\"{p_css}\">"));
                if !prefix.is_empty() {
                    out.push_str(&html_escape(&prefix));
                }
                for run in &p.runs {
                    let mut css = format!(
                        "font-size:{}pt;color:{};",
                        run.style.font_size_pt, run.style.text_color
                    );
                    if run.style.bold {
                        css.push_str("font-weight:bold;");
                    }
                    if run.style.italic {
                        css.push_str("font-style:italic;");
                    }
                    if run.style.underline && run.style.strikethrough {
                        css.push_str("text-decoration:underline line-through;");
                    } else if run.style.underline {
                        css.push_str("text-decoration:underline;");
                    } else if run.style.strikethrough {
                        css.push_str("text-decoration:line-through;");
                    }
                    if let Some(bg) = &run.style.highlight_color {
                        css.push_str(&format!("background-color:{bg};"));
                    }
                    let escaped = html_escape(&run.text).replace('\n', "<br>");
                    out.push_str(&format!("<span style=\"{css}\">{escaped}</span>"));
                }
                if let Some(link) = &p.hyperlink {
                    let esc = html_escape(link);
                    let disp = p.hyperlink_label.as_deref().filter(|s| !s.is_empty()).unwrap_or(link);
                    out.push_str(&format!(" <a href=\"{esc}\">{}</a>", html_escape(disp)));
                }
                out.push_str(&format!("</{tag}>\n"));
                if let Some(fn_txt) = &p.footnote {
                    out.push_str(&format!(
                        "<div class=\"footnote-note\">※ 각주: {}</div>\n",
                        html_escape(fn_txt)
                    ));
                }
            }
            Block::Table(tbl) => {
                prev_list_kind = ListKind::None;
                out.push_str("<table>\n");
                let weights = tbl.normalized_col_weights();
                if !weights.is_empty() {
                    out.push_str("  <colgroup>\n");
                    for w in weights {
                        out.push_str(&format!("    <col style=\"width:{:.2}%;\">\n", w * 100.0));
                    }
                    out.push_str("  </colgroup>\n");
                }
                for row in &tbl.rows {
                    out.push_str("  <tr>\n");
                    for cell in &row.cells {
                        if cell.hidden {
                            continue;
                        }
                        let tag = if cell.is_header { "th" } else { "td" };
                        let mut attrs = String::new();
                        if cell.col_span > 1 {
                            attrs.push_str(&format!(" colspan=\"{}\"", cell.col_span));
                        }
                        if cell.row_span > 1 {
                            attrs.push_str(&format!(" rowspan=\"{}\"", cell.row_span));
                        }
                        let ha = match cell.alignment {
                            Alignment::Left => "left",
                            Alignment::Center => "center",
                            Alignment::Right => "right",
                            Alignment::Justify | Alignment::Distribute | Alignment::Divide => "justify",
                        };
                        let va = match cell.vert_align {
                            crate::model::VertAlign::Top => "top",
                            crate::model::VertAlign::Middle => "middle",
                            crate::model::VertAlign::Bottom => "bottom",
                        };
                        let mut css = format!("text-align:{ha};vertical-align:{va};");
                        if cell.bold || cell.is_header {
                            css.push_str("font-weight:700;");
                        }
                        if let Some(bg) = &cell.bg_color {
                            css.push_str(&format!("background-color:{};", html_escape(bg)));
                        }
                        if let Some(bc) = &cell.border_color {
                            css.push_str(&format!("border-color:{};", html_escape(bc)));
                        }
                        let escaped = html_escape(&cell.text).replace('\n', "<br>");
                        out.push_str(&format!("    <{tag}{attrs} style=\"{css}\">{escaped}</{tag}>\n"));
                    }
                    out.push_str("  </tr>\n");
                }
                out.push_str("</table>\n");
            }
            Block::Image(img) => {
                prev_list_kind = ListKind::None;
                let fig_align = match img.alignment {
                    crate::model::BlockAlign::Left => "left",
                    crate::model::BlockAlign::Center => "center",
                    crate::model::BlockAlign::Right => "right",
                };
                out.push_str(&format!("<figure style=\"text-align:{fig_align};margin:1rem 0;\">"));
                if !img.bytes.is_empty() {
                    let b64 = base64_encode(&img.bytes);
                    out.push_str(&format!(
                        "<img src=\"data:{};base64,{b64}\" style=\"width:{}mm;max-width:100%;height:auto;\" alt=\"{}\">",
                        html_escape(&img.mime_type),
                        img.width_mm,
                        html_escape(&img.caption),
                    ));
                }
                if !img.caption.is_empty() {
                    out.push_str(&format!(
                        "<figcaption style=\"font-size:9.5pt;color:#475569;margin-top:4px;\">{}</figcaption>",
                        html_escape(&img.caption)
                    ));
                }
                out.push_str("</figure>\n");
            }
            Block::TextBox(tb) => {
                prev_list_kind = ListKind::None;
                out.push_str(&format!(
                    "<div class=\"textbox\" style=\"border-color:{};background:{};\"><strong>{}</strong><p>{}</p></div>\n",
                    html_escape(&tb.border_color),
                    html_escape(&tb.fill_color),
                    html_escape(&tb.title),
                    html_escape(&tb.text).replace('\n', "<br>")
                ));
            }
            Block::Shape(sh) => {
                prev_list_kind = ListKind::None;
                let radius = match sh.kind {
                    crate::model::ShapeKind::Ellipse => "999px",
                    crate::model::ShapeKind::RoundedRect | crate::model::ShapeKind::Callout => "12px",
                    _ => "2px",
                };
                out.push_str(&format!(
                    "<div style=\"margin:12px auto;width:{}mm;min-height:{}mm;border:2px solid {};background:{};border-radius:{radius};display:flex;align-items:center;justify-content:center;padding:8px;\">{}</div>\n",
                    sh.width_mm,
                    sh.height_mm,
                    sh.stroke_color,
                    sh.fill_color,
                    html_escape(&sh.text)
                ));
            }
            Block::HorizontalRule => {
                prev_list_kind = ListKind::None;
                out.push_str("<hr>\n");
            }
            Block::PageBreak | Block::ColumnBreak => {
                prev_list_kind = ListKind::None;
                out.push_str("<div class=\"page-break\"></div>\n");
            }
        }
    }

    if !doc.page.footer_text.is_empty() {
        out.push_str(&format!(
            "<footer class=\"doc-footer\">{}</footer>\n",
            html_escape(&doc.page.footer_text)
        ));
    }

    out.push_str("</main>\n</body>\n</html>\n");
    out
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i] as u32;
        let b1 = if i + 1 < bytes.len() { bytes[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < bytes.len() { bytes[i + 2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if i + 1 < bytes.len() { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if i + 2 < bytes.len() { TABLE[(n & 63) as usize] as char } else { '=' });
        i += 3;
    }
    out
}

fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}
