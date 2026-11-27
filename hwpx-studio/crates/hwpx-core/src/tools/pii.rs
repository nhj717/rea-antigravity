use crate::config::rules::KOREAN_PHONE_PREFIXES;
use crate::model::Document;

use super::blocks::block_text;
use super::search::replace_in_document;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PiiMaskStyle {
    Asterisk,
    Tilde,
    LetterX,
}

impl PiiMaskStyle {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Tilde,
            2 => Self::LetterX,
            _ => Self::Asterisk,
        }
    }

    pub fn ch(self) -> char {
        match self {
            Self::Asterisk => '*',
            Self::Tilde => '~',
            Self::LetterX => 'X',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PiiOptions {
    pub rrn: bool,
    pub phone: bool,
    pub email: bool,
    pub card_or_account: bool,
}

impl Default for PiiOptions {
    fn default() -> Self {
        Self {
            rrn: true,
            phone: true,
            email: true,
            card_or_account: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PiiFinding {
    pub block_index: usize,
    pub kind: &'static str,
    pub matched: String,
}

/// Scans the document for common Korean PII (RRN, phone numbers, email, credit cards & bank accounts).
pub fn scan_sensitive_info(doc: &Document) -> Vec<PiiFinding> {
    scan_sensitive_info_with_options(doc, PiiOptions::default())
}

pub fn scan_sensitive_info_with_options(doc: &Document, opts: PiiOptions) -> Vec<PiiFinding> {
    let mut findings = Vec::new();
    for (idx, block) in doc.blocks.iter().enumerate() {
        let text = block_text(block);
        for token in text.split(|c: char| {
            c.is_whitespace() || c == ',' || c == ';' || c == '(' || c == ')'
        }) {
            let trimmed = token.trim_matches(|c: char| c == '.' || c == '"' || c == '\'');
            let kind = if opts.rrn && is_korean_rrn(trimmed) {
                Some("주민등록번호")
            } else if opts.phone && is_korean_phone(trimmed) {
                Some("전화번호")
            } else if opts.email && is_email(trimmed) {
                Some("이메일")
            } else if opts.card_or_account && is_credit_card(trimmed) {
                Some("신용카드 번호")
            } else if opts.card_or_account && is_korean_bank_account(trimmed) {
                Some("계좌번호")
            } else {
                None
            };
            if let Some(kind) = kind {
                findings.push(PiiFinding {
                    block_index: idx,
                    kind,
                    matched: trimmed.to_string(),
                });
            }
        }
    }
    findings
}

/// Masks all detected sensitive items with asterisks (`*`), similar to Hangul's 개인정보 가리기.
pub fn mask_sensitive_info(doc: &mut Document) -> usize {
    mask_sensitive_info_with_options(doc, PiiOptions::default(), PiiMaskStyle::Asterisk)
}

pub fn mask_sensitive_info_with_options(
    doc: &mut Document,
    opts: PiiOptions,
    style: PiiMaskStyle,
) -> usize {
    let findings = scan_sensitive_info_with_options(doc, opts);
    let mut masked_count = 0usize;
    let mask_ch = style.ch();
    for f in findings {
        let masked = mask_token(&f.matched, mask_ch);
        masked_count += replace_in_document(doc, &f.matched, &masked, true);
    }
    masked_count
}

fn mask_token(tok: &str, ch: char) -> String {
    let rep = |n: usize| std::iter::repeat_n(ch, n).collect::<String>();
    if let Some((left, right)) = tok.split_once('-') {
        if left.len() == 6 && right.len() == 7 && is_korean_rrn(tok) {
            return format!("{left}-{}", rep(7));
        }
    }
    if let Some((user, domain)) = tok.split_once('@') {
        let keep: String = user.chars().take(2).collect();
        return format!("{keep}{}@{domain}", rep(3));
    }
    let parts: Vec<&str> = tok.split('-').collect();
    if parts.len() == 4 && is_credit_card(tok) {
        return format!("{}-{}-{}-{}", parts[0], rep(4), rep(4), parts[3]);
    }
    if parts.len() == 3 {
        if is_korean_phone(tok) {
            return format!("{}-{}-{}", parts[0], rep(parts[1].len()), parts[2]);
        }
        return format!(
            "{}-{}-{}",
            parts[0],
            rep(parts[1].len()),
            rep(parts[2].len())
        );
    }
    rep(tok.chars().count())
}

fn is_credit_card(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.len() == 4
        && parts
            .iter()
            .all(|p| p.len() == 4 && p.bytes().all(|b| b.is_ascii_digit()))
}

fn is_korean_bank_account(s: &str) -> bool {
    if is_korean_phone(s) || is_korean_rrn(s) {
        return false;
    }
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3
        || !parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let total_digits: usize = parts.iter().map(|p| p.len()).sum();
    (11..=16).contains(&total_digits)
        && (2..=6).contains(&parts[0].len())
        && (2..=6).contains(&parts[1].len())
        && (4..=7).contains(&parts[2].len())
}

fn is_korean_rrn(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 14
        && bytes[6] == b'-'
        && bytes[..6].iter().all(|b| b.is_ascii_digit())
        && bytes[7..].iter().all(|b| b.is_ascii_digit())
}

fn is_korean_phone(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return false;
    }
    KOREAN_PHONE_PREFIXES.contains(&parts[0])
        && (3..=4).contains(&parts[1].len())
        && parts[2].len() == 4
        && parts[1].bytes().all(|b| b.is_ascii_digit())
        && parts[2].bytes().all(|b| b.is_ascii_digit())
}

fn is_email(s: &str) -> bool {
    if let Some((local, domain)) = s.split_once('@') {
        !local.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
    } else {
        false
    }
}
