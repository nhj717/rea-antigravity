use crate::model::{Block, Document};

use super::blocks::{block_text, replace_char_slice, replace_in_block};

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub block_index: usize,
    pub char_start: usize,
    pub char_end: usize,
    pub snippet: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchDirection {
    #[default]
    Down,
    Up,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub ignore_spaces: bool,
    pub use_regex: bool,
    pub direction: SearchDirection,
}

pub fn find_in_document(doc: &Document, query: &str, case_sensitive: bool) -> Vec<SearchHit> {
    find_in_document_with_options(
        doc,
        query,
        SearchOptions {
            case_sensitive,
            ..Default::default()
        },
    )
}

pub fn find_in_document_with_options(
    doc: &Document,
    query: &str,
    opts: SearchOptions,
) -> Vec<SearchHit> {
    if query.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for (idx, block) in doc.blocks.iter().enumerate() {
        let text = block_text(block);
        for (start, end) in find_ranges_with_opts(&text, query, opts) {
            let preview: String = text.chars().take(60).collect();
            hits.push(SearchHit {
                block_index: idx,
                char_start: start,
                char_end: end,
                snippet: preview,
            });
        }
    }
    hits
}

pub fn find_next_hit<'a>(
    hits: &'a [SearchHit],
    cur_block: usize,
    cur_char: usize,
    forward: bool,
) -> Option<(usize, &'a SearchHit)> {
    if hits.is_empty() {
        return None;
    }
    if forward {
        hits.iter()
            .enumerate()
            .find(|(_, h)| {
                h.block_index > cur_block || (h.block_index == cur_block && h.char_start > cur_char)
            })
            .or_else(|| hits.first().map(|h| (0, h)))
    } else {
        hits.iter()
            .enumerate()
            .rev()
            .find(|(_, h)| {
                h.block_index < cur_block || (h.block_index == cur_block && h.char_start < cur_char)
            })
            .or_else(|| hits.last().map(|h| (hits.len() - 1, h)))
    }
}

pub fn replace_single_hit(doc: &mut Document, hit: &SearchHit, replace: &str) -> bool {
    match doc.blocks.get_mut(hit.block_index) {
        Some(Block::Paragraph(p)) => {
            p.delete_char_range(hit.char_start, hit.char_end);
            p.insert_plain_at(hit.char_start, replace);
            true
        }
        Some(Block::TextBox(tb)) => {
            tb.text = replace_char_slice(&tb.text, hit.char_start, hit.char_end, replace);
            true
        }
        Some(Block::Shape(sh)) => {
            sh.text = replace_char_slice(&sh.text, hit.char_start, hit.char_end, replace);
            true
        }
        _ => false,
    }
}

pub fn replace_in_document(
    doc: &mut Document,
    find: &str,
    replace: &str,
    case_sensitive: bool,
) -> usize {
    replace_in_document_with_options(
        doc,
        find,
        replace,
        SearchOptions {
            case_sensitive,
            ..Default::default()
        },
    )
}

pub fn replace_in_document_with_options(
    doc: &mut Document,
    find: &str,
    replace: &str,
    opts: SearchOptions,
) -> usize {
    if find.is_empty() {
        return 0;
    }
    let mut count = 0usize;
    for block in &mut doc.blocks {
        count += replace_in_block(block, true, replace, |text| {
            find_ranges_with_opts(text, find, opts)
        });
    }
    count
}

fn find_ranges_with_opts(text: &str, query: &str, opts: SearchOptions) -> Vec<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    if query.is_empty() || chars.is_empty() {
        return Vec::new();
    }
    if opts.use_regex {
        return find_simple_regex_ranges(&chars, query, opts.case_sensitive);
    }
    let mut raw = if opts.ignore_spaces {
        let mut stripped_chars = Vec::new();
        let mut idx_map = Vec::new();
        for (ci, &ch) in chars.iter().enumerate() {
            if !ch.is_whitespace() {
                stripped_chars.push(ch);
                idx_map.push(ci);
            }
        }
        let q_clean: String = query.chars().filter(|c| !c.is_whitespace()).collect();
        let stripped: String = stripped_chars.into_iter().collect();
        find_char_match_ranges(&stripped, &q_clean, opts.case_sensitive)
            .into_iter()
            .filter_map(|(a, b)| {
                let ra = *idx_map.get(a)?;
                let rb = *idx_map.get(b - 1)? + 1;
                Some((ra, rb))
            })
            .collect()
    } else {
        find_char_match_ranges(text, query, opts.case_sensitive)
    };
    if opts.whole_word {
        let is_word = |c: char| {
            c.is_alphanumeric() || ('\u{AC00}'..='\u{D7AF}').contains(&c) || c == '_'
        };
        raw.retain(|&(s, e)| {
            let left_ok = s == 0 || !is_word(chars[s - 1]);
            let right_ok = e >= chars.len() || !is_word(chars[e]);
            left_ok && right_ok
        });
    }
    raw
}

fn find_simple_regex_ranges(
    hay: &[char],
    pat: &str,
    case_sensitive: bool,
) -> Vec<(usize, usize)> {
    let anchored_start = pat.starts_with('^');
    let anchored_end = pat.ends_with('$');
    let inner = pat.strip_prefix('^').unwrap_or(pat);
    let inner = inner.strip_suffix('$').unwrap_or(inner);
    let tokens = parse_simple_regex(inner);
    if tokens.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < hay.len() {
        if anchored_start && i > 0 {
            break;
        }
        if let Some(end) = match_tokens_at(hay, i, &tokens, 0, case_sensitive) {
            if (!anchored_end || end == hay.len()) && end > i {
                out.push((i, end));
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

enum RxAtom {
    Any,
    Digit,
    Word,
    Literal(char),
}

struct RxTok {
    atom: RxAtom,
    min: usize,
    max: usize,
}

fn parse_simple_regex(s: &str) -> Vec<RxTok> {
    let cs: Vec<char> = s.chars().collect();
    let (mut i, mut out) = (0usize, Vec::new());
    while i < cs.len() {
        let atom = match cs[i] {
            '\\' if i + 1 < cs.len() => {
                i += 1;
                match cs[i] {
                    'd' => RxAtom::Digit,
                    'w' => RxAtom::Word,
                    ch => RxAtom::Literal(ch),
                }
            }
            '.' => RxAtom::Any,
            ch => RxAtom::Literal(ch),
        };
        let (min, max) = match cs.get(i + 1) {
            Some('*') => {
                i += 2;
                (0, usize::MAX)
            }
            Some('+') => {
                i += 2;
                (1, usize::MAX)
            }
            Some('?') => {
                i += 2;
                (0, 1)
            }
            _ => {
                i += 1;
                (1, 1)
            }
        };
        out.push(RxTok { atom, min, max });
    }
    out
}

fn atom_matches(atom: &RxAtom, c: char, cs: bool) -> bool {
    match atom {
        RxAtom::Any => c != '\n',
        RxAtom::Digit => c.is_ascii_digit(),
        RxAtom::Word => c.is_alphanumeric() || c == '_' || ('\u{AC00}'..='\u{D7AF}').contains(&c),
        RxAtom::Literal(x) => {
            if cs {
                c == *x
            } else {
                c.to_lowercase().eq(x.to_lowercase())
            }
        }
    }
}

fn match_tokens_at(
    hay: &[char],
    pos: usize,
    toks: &[RxTok],
    ti: usize,
    cs: bool,
) -> Option<usize> {
    if ti >= toks.len() {
        return Some(pos);
    }
    let tok = &toks[ti];
    let mut max_take = 0usize;
    while max_take < tok.max
        && pos + max_take < hay.len()
        && atom_matches(&tok.atom, hay[pos + max_take], cs)
    {
        max_take += 1;
    }
    for take in (tok.min..=max_take).rev() {
        if let Some(end) = match_tokens_at(hay, pos + take, toks, ti + 1, cs) {
            return Some(end);
        }
    }
    None
}

pub(super) fn find_char_match_ranges(
    text: &str,
    find: &str,
    case_sensitive: bool,
) -> Vec<(usize, usize)> {
    let hay: Vec<char> = text.chars().collect();
    let needle: Vec<char> = find.chars().collect();
    let n_len = needle.len();
    if n_len == 0 || hay.len() < n_len {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + n_len <= hay.len() {
        let matched = if case_sensitive {
            hay[i..i + n_len] == needle[..]
        } else {
            hay[i..i + n_len]
                .iter()
                .zip(needle.iter())
                .all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
        };
        if matched {
            out.push((i, i + n_len));
            i += n_len;
        } else {
            i += 1;
        }
    }
    out
}
