use crate::model::{CharStyle, Run, ShapeKind};
use crate::pdf_streams::{encode_utf16be_hex, parse_rgb};

pub(crate) fn render_footnotes(s: &mut String, fns: &[(usize, String)], ml: f32, min_y: f32, cw: f32) {
    if fns.is_empty() {
        return;
    }
    let rule_y = min_y - 4.0;
    s.push_str(&format!(
        "q 0.45 0.50 0.58 RG 0.6 w {ml:.2} {rule_y:.2} m {:.2} {rule_y:.2} l S Q\n",
        ml + (cw * 0.33).max(60.0)
    ));
    for (i, (num, txt)) in fns.iter().enumerate() {
        let fy = rule_y - 10.0 - i as f32 * 10.0;
        if fy < 12.0 {
            break;
        }
        s.push_str(&format!(
            "BT /F1 7.8 Tf 0.25 0.30 0.38 rg {ml:.2} {fy:.2} Td {} Tj ET\n",
            encode_utf16be_hex(&format!("{num}) {txt}"))
        ));
    }
}

pub(crate) fn emit_pdf_run(cur: &mut String, text: &str, st: &CharStyle, x: f32, y: f32, w: f32, extra_tc: f32) {
    let pt = st.effective_font_size_pt().clamp(6.0, 48.0);
    let y_adj = y
        + (pt * st.offset_pct as f32 / 100.0)
        + if st.superscript {
            pt * 0.35
        } else if st.subscript {
            -pt * 0.2
        } else {
            0.0
        };
    if let Some(hl) = &st.highlight_color {
        let (r, g, b) = parse_rgb(hl);
        cur.push_str(&format!(
            "q {r:.3} {g:.3} {b:.3} rg {x:.2} {:.2} {:.2} {:.2} re f Q\n",
            y_adj - 2.0,
            w.max(2.0),
            pt * 1.12
        ));
    }
    let (r, g, b) = parse_rgb(&st.text_color);
    let tr_mode = if st.bold { "2 Tr 0.35 w" } else { "0 Tr" };
    let ratio = st.char_ratio.clamp(50, 200);
    let tc = extra_tc + st.char_spacing as f32 * 0.08;
    let slant = if st.italic { 0.21 } else { 0.0 };
    if !text.is_empty() {
        cur.push_str(&format!(
            "BT /F1 {pt:.1} Tf {ratio} Tz {tc:.2} Tc {tr_mode} {r:.3} {g:.3} {b:.3} rg {r:.3} {g:.3} {b:.3} RG 1 0 {slant:.2} 1 {x:.2} {y_adj:.2} Tm {} Tj 0 Tr 100 Tz 0 Tc ET\n",
            encode_utf16be_hex(text)
        ));
    }
    if st.underline {
        cur.push_str(&format!(
            "q {r:.3} {g:.3} {b:.3} RG 0.7 w {x:.2} {:.2} m {:.2} {:.2} l S Q\n",
            y_adj - 1.5,
            x + w,
            y_adj - 1.5
        ));
    }
    if st.strikethrough {
        cur.push_str(&format!(
            "q {r:.3} {g:.3} {b:.3} RG 0.7 w {x:.2} {:.2} m {:.2} {:.2} l S Q\n",
            y_adj + pt * 0.36,
            x + w,
            y_adj + pt * 0.36
        ));
    }
}

pub(crate) fn emit_pdf_shape(cur: &mut String, kind: ShapeKind, x: f32, y: f32, w: f32, h: f32, fill: &str, stroke: &str) {
    let (fr, fg, fb) = parse_rgb(fill);
    let (sr, sg, sb) = parse_rgb(stroke);
    match kind {
        ShapeKind::Ellipse => {
            let (rx, ry, cx, cy, k) = (w * 0.5, h * 0.5, x + w * 0.5, y + h * 0.5, 0.55228_f32);
            cur.push_str(&format!(
                "q {fr:.3} {fg:.3} {fb:.3} rg {sr:.3} {sg:.3} {sb:.3} RG 1.2 w {:.2} {cy:.2} m {:.2} {:.2} {:.2} {:.2} {cx:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {cy:.2} c {:.2} {:.2} {:.2} {:.2} {cx:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {cy:.2} c B Q\n",
                cx + rx, cx + rx, cy + ry * k, cx + rx * k, cy + ry, cy + ry,
                cx - rx * k, cy + ry, cx - rx, cy + ry * k, cx - rx,
                cx - rx, cy - ry * k, cx - rx * k, cy - ry, cy - ry,
                cx + rx * k, cy - ry, cx + rx, cy - ry * k, cx + rx
            ));
        }
        ShapeKind::ArrowRight => {
            let hx = x + w - (w * 0.25).min(30.0);
            let (st, sb_) = (y + h * 0.25, y + h * 0.75);
            cur.push_str(&format!(
                "q {fr:.3} {fg:.3} {fb:.3} rg {sr:.3} {sg:.3} {sb:.3} RG 1.2 w {x:.2} {st:.2} m {hx:.2} {st:.2} l {hx:.2} {y:.2} l {:.2} {:.2} l {hx:.2} {:.2} l {hx:.2} {sb_:.2} l {x:.2} {sb_:.2} l h B Q\n",
                x + w, y + h * 0.5, y + h
            ));
        }
        ShapeKind::Callout => {
            let by = y + 8.0;
            let bh = (h - 8.0).max(16.0);
            cur.push_str(&format!(
                "q {fr:.3} {fg:.3} {fb:.3} rg {sr:.3} {sg:.3} {sb:.3} RG 1.2 w {x:.2} {by:.2} {w:.2} {bh:.2} re B {:.2} {by:.2} m {:.2} {y:.2} l {:.2} {by:.2} l h B Q\n",
                x + 16.0, x + 10.0, x + 28.0
            ));
        }
        ShapeKind::Rectangle | ShapeKind::RoundedRect => {
            cur.push_str(&format!(
                "q {fr:.3} {fg:.3} {fb:.3} rg {sr:.3} {sg:.3} {sb:.3} RG 1.2 w {x:.2} {y:.2} {w:.2} {h:.2} re B Q\n"
            ));
        }
    }
}

pub(crate) fn est_styled_w(s: &str, st: &CharStyle) -> f32 {
    let pt = st.effective_font_size_pt().clamp(6.0, 48.0);
    let r = (st.char_ratio as f32 / 100.0).clamp(0.5, 2.0);
    s.chars().map(|c| if c.is_ascii() { pt * 0.52 } else { pt * 0.95 } * r).sum()
}

pub(crate) fn wrap_rich_lines(prefix: &str, runs: &[Run], avail_w: f32, first_indent: f32) -> Vec<(Vec<(String, CharStyle)>, f32)> {
    let mut chars_styles: Vec<(char, CharStyle)> = prefix
        .chars()
        .map(|c| (c, runs.first().map(|r| r.style.clone()).unwrap_or_default()))
        .collect();
    for r in runs {
        for c in r.text.chars() {
            chars_styles.push((c, r.style.clone()));
        }
    }
    if chars_styles.is_empty() {
        return vec![(vec![(String::new(), CharStyle::default())], first_indent.max(0.0))];
    }
    let mut lines = Vec::new();
    let mut i = 0usize;
    while i < chars_styles.len() {
        let is_first = lines.is_empty();
        let off = if first_indent >= 0.0 {
            if is_first { first_indent } else { 0.0 }
        } else if is_first {
            0.0
        } else {
            -first_indent
        };
        let max_w = (avail_w - off).max(40.0);
        let mut cur_w = 0.0_f32;
        let mut segs: Vec<(String, CharStyle)> = Vec::new();
        while i < chars_styles.len() {
            let (ch, ref st) = chars_styles[i];
            if ch == '\n' {
                i += 1;
                break;
            }
            let cw = est_styled_w(&ch.to_string(), st);
            if cur_w > 0.0 && cur_w + cw > max_w {
                break;
            }
            if let Some((last_s, _)) = segs.last_mut().filter(|(_, ls)| ls == st) {
                last_s.push(ch);
            } else {
                segs.push((ch.to_string(), st.clone()));
            }
            cur_w += cw;
            i += 1;
        }
        lines.push((segs, off));
    }
    lines
}

pub(crate) fn wrap_pdf_lines(text: &str, font_pt: f32, max_w: f32) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.split('\n') {
        if raw.is_empty() {
            out.push(String::new());
            continue;
        }
        let (mut cur, mut cw_sum) = (String::new(), 0.0_f32);
        for ch in raw.chars() {
            let cw = if ch.is_ascii() { font_pt * 0.52 } else { font_pt * 0.95 };
            if !cur.is_empty() && cw_sum + cw > max_w {
                out.push(std::mem::take(&mut cur));
                cw_sum = 0.0;
            }
            cur.push(ch);
            cw_sum += cw;
        }
        if !cur.is_empty() {
            out.push(cur);
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}
