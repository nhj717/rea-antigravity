//! Core document model types, OWPML unit conversions, paragraph/table operations, and presets.

mod block_enums;
mod blocks;
mod document;
mod page;
mod page_enums;
mod paragraph;
mod paragraph_ops;
mod styles;
mod table;
mod table_calc;
mod table_cell;
mod table_grid;
mod table_merge;
mod templates;
mod units;

pub use block_enums::{
    Alignment, BlockAlign, HeadingLevel, ListKind, ShapeKind, TableStylePreset, VertAlign,
};
pub use blocks::{Block, CustomStyleDef, ImageBlock, ShapeBlock, TextBoxBlock};
pub use document::{cmp_korean_text, Document, DocumentStats};
pub use page::{ArchiveEntryInfo, Metadata, PackageSummary, PageSettings};
pub use page_enums::{
    ColumnKind, GutterSide, LineSpacingKind, ObjectWrap, PageNumberFormat, PageNumberPos,
    RevisionKind, RevisionViewMode, ScriptScope, TabAlign, TabLeader,
};
pub use paragraph::Paragraph;
pub use styles::{CharStyle, CharStyleKey, ParaShape, RevisionEntry, Run, TabStop};
pub use table::Table;
pub use table_calc::{format_korean_number, parse_korean_number};
pub use table_cell::{TableCell, TableRow};
pub use units::{
    hwpunit_to_mm, hwpunit_to_pt, hwpunit_to_pt_signed, mm_to_hwpunit, pt_to_hwpunit,
    pt_to_hwpunit_signed, HWPUNIT_PER_MM, HWPUNIT_PER_PT,
};
