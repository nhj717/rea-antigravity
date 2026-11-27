use crate::config::units::{DEFAULT_COL_GAP_MM, HWPUNIT_PER_MM as CFG_MM, HWPUNIT_PER_PT as CFG_PT};

/// 1 pt = 100 HWPUNIT; 1 inch = 7200 HWPUNIT; 1 mm = 7200 / 25.4 HWPUNIT.
pub const HWPUNIT_PER_PT: f32 = CFG_PT;
pub const HWPUNIT_PER_MM: f32 = CFG_MM;

pub fn mm_to_hwpunit(mm: f32) -> u32 {
    (mm * HWPUNIT_PER_MM).round().max(0.0) as u32
}

pub fn hwpunit_to_mm(units: u32) -> f32 {
    units as f32 / HWPUNIT_PER_MM
}

pub fn pt_to_hwpunit(pt: f32) -> u32 {
    (pt * HWPUNIT_PER_PT).round().max(0.0) as u32
}

pub fn hwpunit_to_pt(units: u32) -> f32 {
    units as f32 / HWPUNIT_PER_PT
}

pub fn pt_to_hwpunit_signed(pt: f32) -> i32 {
    (pt * HWPUNIT_PER_PT).round() as i32
}

pub fn hwpunit_to_pt_signed(units: i32) -> f32 {
    units as f32 / HWPUNIT_PER_PT
}

pub(super) fn default_true() -> bool {
    true
}

pub(super) fn default_one_u16() -> u16 {
    1
}

pub(super) fn default_rel_sz() -> u16 {
    100
}

pub(super) fn default_col_gap_mm() -> f32 {
    DEFAULT_COL_GAP_MM
}
