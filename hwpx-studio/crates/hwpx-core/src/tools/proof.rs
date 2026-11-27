use crate::config::rules::{AUTOCORRECT_RULES, PROOF_PAIRED_PUNCT, PROOF_SPACING_RULES};
use crate::model::Document;

use super::blocks::{block_text, replace_in_block};
use super::search::{find_char_match_ranges, replace_in_document};

#[derive(Debug, Clone)]
pub struct ProofIssue {
    pub block_index: usize,
    pub message: String,
    pub suggestion: String,
    pub fix_find: Option<String>,
    pub fix_replace: Option<String>,
}

#[derive(Debug, Clone)]
pub enum DiffLine {
    Same(String),
    Removed(String),
    Added(String),
}

/// Enhanced Korean/document proofreading checks (spacing, unmatched brackets/quotes, repeated words, common spacing fixes).
pub fn check_proofreading(doc: &Document) -> Vec<ProofIssue> {
    let mut issues = Vec::new();
    for (idx, block) in doc.blocks.iter().enumerate() {
        let text = block_text(block);
        if text.contains("  ") {
            issues.push(ProofIssue {
                block_index: idx,
                message: "연속된 공백(띄어쓰기 중복)이 발견되었습니다.".to_string(),
                suggestion: "두 칸 이상 공백을 한 칸으로 정리".to_string(),
                fix_find: Some("  ".to_string()),
                fix_replace: Some(" ".to_string()),
            });
        }
        for &(bad, good, desc) in PROOF_SPACING_RULES {
            if !desc.is_empty() && text.contains(bad) {
                issues.push(ProofIssue {
                    block_index: idx,
                    message: format!("{desc}: \"{bad}\""),
                    suggestion: format!("\"{good}\"로 수정"),
                    fix_find: Some(bad.to_string()),
                    fix_replace: Some(good.to_string()),
                });
            }
        }
        for &(open_c, close_c, label) in PROOF_PAIRED_PUNCT {
            let oc = text.matches(open_c).count();
            let cc = text.matches(close_c).count();
            if oc != cc {
                issues.push(ProofIssue {
                    block_index: idx,
                    message: format!("{label} 짝이 맞지 않습니다 ({oc}개 / {cc}개)"),
                    suggestion: "괄호·따옴표 쌍 확인".to_string(),
                    fix_find: None,
                    fix_replace: None,
                });
            }
        }
        let words: Vec<&str> = text.split_whitespace().collect();
        for win in words.windows(2) {
            if win[0] == win[1] && win[0].chars().count() >= 2 {
                let dup = format!("{} {}", win[0], win[1]);
                issues.push(ProofIssue {
                    block_index: idx,
                    message: format!("중복 단어 발견: \"{dup}\""),
                    suggestion: format!("\"{}\"로 수정", win[0]),
                    fix_find: Some(dup),
                    fix_replace: Some(win[0].to_string()),
                });
                break;
            }
        }
    }
    issues
}

pub fn apply_proofreading_fix(doc: &mut Document, issue: &ProofIssue) -> bool {
    let (Some(find), Some(repl)) = (&issue.fix_find, &issue.fix_replace) else {
        return false;
    };
    let Some(block) = doc.blocks.get_mut(issue.block_index) else {
        return false;
    };
    replace_in_block(block, false, repl, |text| {
        find_char_match_ranges(text, find, true)
    }) > 0
}

/// Applies Hangul-style quick autocorrect substitutions across the document.
pub fn apply_quick_autocorrect(doc: &mut Document) -> usize {
    let mut total = 0;
    for &(from, to) in AUTOCORRECT_RULES {
        total += replace_in_document(doc, from, to, true);
    }
    total
}

/// Minimal LCS line-by-line document comparison for `도구 > 문서 비교`.
pub fn diff_documents(left: &Document, right: &Document) -> Vec<DiffLine> {
    let l_lines: Vec<String> = left.plain_text().lines().map(String::from).collect();
    let r_lines: Vec<String> = right.plain_text().lines().map(String::from).collect();
    let (m, n) = (l_lines.len(), r_lines.len());

    // Trim shared prefix/suffix before running DP so large edits stay fast.
    let mut prefix = 0usize;
    while prefix < m && prefix < n && l_lines[prefix] == r_lines[prefix] {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix + prefix < m
        && suffix + prefix < n
        && l_lines[m - 1 - suffix] == r_lines[n - 1 - suffix]
    {
        suffix += 1;
    }

    let l_mid = &l_lines[prefix..m - suffix];
    let r_mid = &r_lines[prefix..n - suffix];
    let (lm, rm) = (l_mid.len(), r_mid.len());

    let mut diff = Vec::with_capacity(m.max(n));
    for line in &l_lines[..prefix] {
        diff.push(DiffLine::Same(line.clone()));
    }

    if lm * rm <= 2_000_000 {
        let cols = rm + 1;
        let mut dp = vec![0u32; (lm + 1) * cols];
        for i in (0..lm).rev() {
            for j in (0..rm).rev() {
                dp[i * cols + j] = if l_mid[i] == r_mid[j] {
                    dp[(i + 1) * cols + (j + 1)] + 1
                } else {
                    dp[(i + 1) * cols + j].max(dp[i * cols + (j + 1)])
                };
            }
        }
        let (mut i, mut j) = (0usize, 0usize);
        while i < lm && j < rm {
            if l_mid[i] == r_mid[j] {
                diff.push(DiffLine::Same(l_mid[i].clone()));
                i += 1;
                j += 1;
            } else if dp[(i + 1) * cols + j] >= dp[i * cols + (j + 1)] {
                diff.push(DiffLine::Removed(l_mid[i].clone()));
                i += 1;
            } else {
                diff.push(DiffLine::Added(r_mid[j].clone()));
                j += 1;
            }
        }
        while i < lm {
            diff.push(DiffLine::Removed(l_mid[i].clone()));
            i += 1;
        }
        while j < rm {
            diff.push(DiffLine::Added(r_mid[j].clone()));
            j += 1;
        }
    } else {
        for i in 0..lm.max(rm) {
            match (l_mid.get(i), r_mid.get(i)) {
                (Some(a), Some(b)) if a == b => diff.push(DiffLine::Same(a.clone())),
                (Some(a), Some(b)) => {
                    diff.push(DiffLine::Removed(a.clone()));
                    diff.push(DiffLine::Added(b.clone()));
                }
                (Some(a), None) => diff.push(DiffLine::Removed(a.clone())),
                (None, Some(b)) => diff.push(DiffLine::Added(b.clone())),
                (None, None) => {}
            }
        }
    }

    for line in &l_lines[m - suffix..] {
        diff.push(DiffLine::Same(line.clone()));
    }
    diff
}
