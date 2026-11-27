use crate::model::Block;

/// Extracts searchable plain text from any block variant.
pub(super) fn block_text(block: &Block) -> String {
    match block {
        Block::Paragraph(p) => p.plain_text(),
        Block::Table(t) => t
            .rows
            .iter()
            .flat_map(|r| r.cells.iter().map(|c| c.text.as_str()))
            .collect::<Vec<_>>()
            .join(" "),
        Block::TextBox(tb) => format!("{} {}", tb.title, tb.text),
        Block::Shape(sh) => sh.text.clone(),
        Block::Image(i) => i.caption.clone(),
        Block::HorizontalRule | Block::PageBreak | Block::ColumnBreak => String::new(),
    }
}

/// Replaces a character-index slice `[start, end)` in `s` with `repl`.
pub(super) fn replace_char_slice(s: &str, start: usize, end: usize, repl: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    if start > end || end > chars.len() {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    for &c in &chars[..start] {
        out.push(c);
    }
    out.push_str(repl);
    for &c in &chars[end..] {
        out.push(c);
    }
    out
}

/// Applies non-overlapping character-range replacements across editable text inside a `Block`.
pub(super) fn replace_in_block(
    block: &mut Block,
    include_textbox_title: bool,
    repl: &str,
    mut find_ranges: impl FnMut(&str) -> Vec<(usize, usize)>,
) -> usize {
    let apply_field = |text: &mut String, find_fn: &mut dyn FnMut(&str) -> Vec<(usize, usize)>| {
        let matches = find_fn(text);
        let n = matches.len();
        for (s, e) in matches.into_iter().rev() {
            *text = replace_char_slice(text, s, e, repl);
        }
        n
    };

    match block {
        Block::Paragraph(p) => {
            let plain = p.plain_text();
            let matches = find_ranges(&plain);
            let n = matches.len();
            for (start, end) in matches.into_iter().rev() {
                p.delete_char_range(start, end);
                p.insert_plain_at(start, repl);
            }
            n
        }
        Block::Table(t) => {
            let mut count = 0;
            for row in &mut t.rows {
                for cell in &mut row.cells {
                    count += apply_field(&mut cell.text, &mut find_ranges);
                }
            }
            count
        }
        Block::TextBox(tb) => {
            let mut count = 0;
            if include_textbox_title {
                count += apply_field(&mut tb.title, &mut find_ranges);
            }
            count += apply_field(&mut tb.text, &mut find_ranges);
            count
        }
        Block::Shape(sh) => apply_field(&mut sh.text, &mut find_ranges),
        _ => 0,
    }
}
