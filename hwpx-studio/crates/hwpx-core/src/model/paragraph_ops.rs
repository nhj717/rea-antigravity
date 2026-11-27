use super::block_enums::{Alignment, HeadingLevel};
use super::paragraph::Paragraph;
use super::styles::{CharStyle, Run};

impl Paragraph {
    pub fn update_text_preserving_runs(&mut self, new_text: &str) {
        let old_text = self.plain_text();
        if old_text == new_text {
            return;
        }
        if self.runs.len() <= 1 {
            let style = self.primary_style();
            self.runs = vec![Run::styled(new_text.to_string(), style)];
            return;
        }

        let old_chars: Vec<char> = old_text.chars().collect();
        let new_chars: Vec<char> = new_text.chars().collect();

        // Find longest common prefix
        let mut prefix = 0usize;
        while prefix < old_chars.len()
            && prefix < new_chars.len()
            && old_chars[prefix] == new_chars[prefix]
        {
            prefix += 1;
        }

        // Find longest common suffix without overlapping prefix
        let mut suffix = 0usize;
        while suffix < (old_chars.len() - prefix)
            && suffix < (new_chars.len() - prefix)
            && old_chars[old_chars.len() - 1 - suffix] == new_chars[new_chars.len() - 1 - suffix]
        {
            suffix += 1;
        }

        let del_start = prefix;
        let del_end = old_chars.len() - suffix;
        let inserted: String = new_chars[prefix..new_chars.len() - suffix].iter().collect();
        let insert_style = if del_start > 0 {
            self.style_at_char(del_start - 1)
        } else {
            self.style_at_char(0)
        };

        // Rebuild runs: keep [0..del_start), insert `inserted`, keep [del_end..old_len)
        let mut out: Vec<Run> = Vec::new();
        let mut pos = 0usize;
        let mut inserted_done = false;

        for run in self.runs.drain(..) {
            let rchars: Vec<char> = run.text.chars().collect();
            let rlen = rchars.len();
            let rstart = pos;
            let rend = pos + rlen;
            pos = rend;

            // Portion before deletion
            if rstart < del_start {
                let take = (del_start - rstart).min(rlen);
                let s: String = rchars[..take].iter().collect();
                if !s.is_empty() {
                    out.push(Run::styled(s, run.style.clone()));
                }
            }

            if !inserted_done && rend >= del_start {
                if !inserted.is_empty() {
                    out.push(Run::styled(inserted.clone(), insert_style.clone()));
                }
                inserted_done = true;
            }

            // Portion after deletion
            if rend > del_end {
                let skip = del_end.saturating_sub(rstart);
                if skip < rlen {
                    let s: String = rchars[skip..].iter().collect();
                    if !s.is_empty() {
                        out.push(Run::styled(s, run.style.clone()));
                    }
                }
            }
        }

        if !inserted_done && !inserted.is_empty() {
            out.push(Run::styled(inserted, insert_style));
        }

        self.runs = out;
        self.coalesce_runs();
    }

    /// Splits a paragraph cleanly at `char_idx` (e.g. when pressing Enter), preserving all inline styles!
    pub fn split_at_char(&self, char_idx: usize) -> (Paragraph, Paragraph) {
        let mut left_runs = Vec::new();
        let mut right_runs = Vec::new();
        let mut pos = 0usize;

        for run in &self.runs {
            let chars: Vec<char> = run.text.chars().collect();
            let len = chars.len();
            let end = pos + len;
            if end <= char_idx {
                left_runs.push(run.clone());
            } else if pos >= char_idx {
                right_runs.push(run.clone());
            } else {
                let cut = char_idx - pos;
                let l: String = chars[..cut].iter().collect();
                let r: String = chars[cut..].iter().collect();
                if !l.is_empty() {
                    left_runs.push(Run::styled(l, run.style.clone()));
                }
                if !r.is_empty() {
                    right_runs.push(Run::styled(r, run.style.clone()));
                }
            }
            pos = end;
        }

        let last_style = left_runs
            .last()
            .map(|r| r.style.clone())
            .unwrap_or_else(|| self.primary_style());

        let at_end = right_runs.is_empty();
        if left_runs.is_empty() {
            left_runs.push(Run::styled(String::new(), self.primary_style()));
        }

        let mut left = self.clone();
        left.runs = left_runs;
        left.coalesce_runs();

        let mut right = self.clone();
        right.memo = None;
        right.footnote = None;
        right.hyperlink = None;
        if at_end && self.heading != HeadingLevel::Body {
            // Hangul convention: pressing Enter at end of a heading starts a Body paragraph!
            right.heading = HeadingLevel::Body;
            right.alignment = Alignment::Justify;
            right.runs = vec![Run::styled(String::new(), CharStyle::default())];
        } else {
            if right_runs.is_empty() {
                right_runs.push(Run::styled(String::new(), last_style));
            }
            right.runs = right_runs;
        }
        right.coalesce_runs();

        (left, right)
    }

    /// Appends another paragraph's runs onto the end of this paragraph (e.g. Backspace merge).
    pub fn append_paragraph(&mut self, other: Paragraph) {
        for run in other.runs {
            if !run.text.is_empty() {
                self.runs.push(run);
            }
        }
        self.coalesce_runs();
    }

    /// Extracts styled runs covering the character range `[start_char..end_char)`, safely clamped.
    pub fn extract_runs_range(&self, start_char: usize, end_char: usize) -> Vec<Run> {
        let total = self.plain_text().chars().count();
        let start = start_char.min(total);
        let end = end_char.min(total);
        if start >= end {
            return Vec::new();
        }
        let mut extracted: Vec<Run> = Vec::new();
        let mut pos = 0usize;
        for run in &self.runs {
            let chars: Vec<char> = run.text.chars().collect();
            let len = chars.len();
            let run_start = pos;
            let run_end = pos + len;
            pos = run_end;
            let lo = start.max(run_start);
            let hi = end.min(run_end);
            if lo < hi {
                let slice: String = chars[(lo - run_start)..(hi - run_start)].iter().collect();
                if let Some(last) = extracted.last_mut() {
                    if last.style == run.style {
                        last.text.push_str(&slice);
                        continue;
                    }
                }
                extracted.push(Run::styled(slice, run.style.clone()));
            }
        }
        extracted
    }

    /// Deletes characters in `[start_char..end_char)` preserving surrounding run styles,
    /// returning the removed runs. Keeps at least 1 empty run with the style at `start_char` if emptied.
    pub fn delete_char_range(&mut self, start_char: usize, end_char: usize) -> Vec<Run> {
        let total = self.plain_text().chars().count();
        let start = start_char.min(total);
        let end = end_char.min(total);
        if start >= end {
            return Vec::new();
        }
        let fallback_style = self.style_at_char(start);
        let mut kept: Vec<Run> = Vec::new();
        let mut removed: Vec<Run> = Vec::new();
        let mut pos = 0usize;

        for run in self.runs.drain(..) {
            let chars: Vec<char> = run.text.chars().collect();
            let len = chars.len();
            let run_start = pos;
            let run_end = pos + len;
            pos = run_end;

            if run_end <= start || run_start >= end {
                if !run.text.is_empty() {
                    kept.push(run);
                }
                continue;
            }
            let cut_lo = start.saturating_sub(run_start);
            let cut_hi = (end - run_start).min(len);
            if cut_lo > 0 {
                let prefix: String = chars[..cut_lo].iter().collect();
                kept.push(Run::styled(prefix, run.style.clone()));
            }
            if cut_lo < cut_hi {
                let mid: String = chars[cut_lo..cut_hi].iter().collect();
                if let Some(last) = removed.last_mut() {
                    if last.style == run.style {
                        last.text.push_str(&mid);
                    } else {
                        removed.push(Run::styled(mid, run.style.clone()));
                    }
                } else {
                    removed.push(Run::styled(mid, run.style.clone()));
                }
            }
            if cut_hi < len {
                let suffix: String = chars[cut_hi..].iter().collect();
                kept.push(Run::styled(suffix, run.style));
            }
        }

        if kept.is_empty() {
            kept.push(Run::styled(String::new(), fallback_style));
        }
        self.runs = kept;
        self.coalesce_runs();
        removed
    }

    /// Splits the run at `char_idx`, inserts cloned non-empty runs, and coalesces adjacent matching runs.
    pub fn insert_runs_at(&mut self, char_idx: usize, inserted: &[Run]) {
        let non_empty: Vec<Run> = inserted
            .iter()
            .filter(|r| !r.text.is_empty())
            .cloned()
            .collect();
        if non_empty.is_empty() {
            return;
        }
        let total = self.plain_text().chars().count();
        let at = char_idx.min(total);
        let mut new_runs: Vec<Run> = Vec::with_capacity(self.runs.len() + non_empty.len() + 1);
        let mut pos = 0usize;
        let mut did_insert = false;

        for run in self.runs.drain(..) {
            let chars: Vec<char> = run.text.chars().collect();
            let len = chars.len();
            let run_start = pos;
            let run_end = pos + len;
            pos = run_end;

            if !did_insert && at <= run_start {
                new_runs.extend(non_empty.iter().cloned());
                did_insert = true;
                if !run.text.is_empty() {
                    new_runs.push(run);
                }
            } else if !did_insert && at > run_start && at < run_end {
                let cut = at - run_start;
                let left: String = chars[..cut].iter().collect();
                let right: String = chars[cut..].iter().collect();
                if !left.is_empty() {
                    new_runs.push(Run::styled(left, run.style.clone()));
                }
                new_runs.extend(non_empty.iter().cloned());
                did_insert = true;
                if !right.is_empty() {
                    new_runs.push(Run::styled(right, run.style));
                }
            } else if !run.text.is_empty() {
                new_runs.push(run);
            }
        }

        if !did_insert {
            new_runs.extend(non_empty);
        }
        self.runs = new_runs;
        self.coalesce_runs();
    }

    /// Inserts plain text at `char_idx`, inheriting `self.style_at_char(char_idx)`.
    pub fn insert_plain_at(&mut self, char_idx: usize, text: &str) {
        if text.is_empty() {
            return;
        }
        let style = self.style_at_char(char_idx);
        self.insert_runs_at(char_idx, &[Run::styled(text.to_string(), style)]);
    }
}
