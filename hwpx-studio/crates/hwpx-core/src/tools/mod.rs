//! Document productivity tools: search/replace, PII scan/mask, proofreading,
//! password hashing, autocorrect, and diff comparison.

mod blocks;
mod pii;
mod proof;
mod search;
mod security;

pub use pii::{
    mask_sensitive_info, mask_sensitive_info_with_options, scan_sensitive_info,
    scan_sensitive_info_with_options, PiiFinding, PiiMaskStyle, PiiOptions,
};
pub use proof::{
    apply_proofreading_fix, apply_quick_autocorrect, check_proofreading, diff_documents, DiffLine,
    ProofIssue,
};
pub use search::{
    find_in_document, find_in_document_with_options, find_next_hit, replace_in_document,
    replace_in_document_with_options, replace_single_hit, SearchDirection, SearchHit,
    SearchOptions,
};
pub use security::{hash_doc_password, verify_doc_password};
