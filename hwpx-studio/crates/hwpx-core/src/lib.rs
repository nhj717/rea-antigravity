pub mod cfb;
pub mod config;
pub mod convert;
pub mod error;
pub mod hwp5;
mod hwp5_crypto;
pub mod model;
mod pdf_draw;
mod pdf_export;
mod pdf_streams;
pub mod reader;
pub mod tools;
pub mod writer;

pub use convert::{from_markdown, to_html, to_markdown};
pub use error::{HwpxError, Result};
pub use hwp5::{detect_format, inspect_hwp5_bytes, read_hwp5_bytes, read_hwp5_file, DetectedFormat};
pub use model::{
    cmp_korean_text, format_korean_number, hwpunit_to_mm, hwpunit_to_pt, hwpunit_to_pt_signed,
    mm_to_hwpunit, parse_korean_number, pt_to_hwpunit, pt_to_hwpunit_signed, Alignment,
    ArchiveEntryInfo, Block, BlockAlign, CharStyle, ColumnKind, CustomStyleDef, Document,
    DocumentStats, GutterSide, HeadingLevel, ImageBlock, LineSpacingKind, ListKind, Metadata,
    ObjectWrap, PackageSummary, PageNumberFormat, PageNumberPos, PageSettings, ParaShape,
    Paragraph, RevisionEntry, RevisionKind, RevisionViewMode, Run, ScriptScope, ShapeBlock,
    ShapeKind, TabAlign, TabLeader, TabStop, Table, TableCell, TableRow, TableStylePreset,
    TextBoxBlock, VertAlign,
};
pub use pdf_export::{write_pdf_bytes, write_pdf_file};
pub use reader::{
    inspect_document_file, inspect_hwpx_bytes, inspect_hwpx_file, read_document_bytes,
    read_document_file, read_hwpx_bytes, read_hwpx_file,
};
pub use tools::{
    apply_proofreading_fix, apply_quick_autocorrect, check_proofreading, diff_documents,
    find_in_document, find_in_document_with_options, find_next_hit, hash_doc_password,
    mask_sensitive_info, mask_sensitive_info_with_options, replace_in_document,
    replace_in_document_with_options, replace_single_hit, scan_sensitive_info,
    scan_sensitive_info_with_options, verify_doc_password, DiffLine, PiiFinding, PiiMaskStyle,
    PiiOptions, ProofIssue, SearchDirection, SearchHit, SearchOptions,
};
pub use writer::{
    build_package_parts, rgb_to_owpml_bgr_hex, write_hwpx_bytes, write_hwpx_file, HwpxPackageParts,
};


#[cfg(test)]
mod core_tests;
