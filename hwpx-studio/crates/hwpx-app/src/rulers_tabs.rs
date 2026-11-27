use eframe::egui;
use hwpx_core::TabAlign;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabStopKind {
    Left,
    Center,
    Right,
    Decimal,
}

impl TabStopKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "왼쪽 탭",
            Self::Center => "가운데 탭",
            Self::Right => "오른쪽 탭",
            Self::Decimal => "소수점 탭",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Left => Self::Center,
            Self::Center => Self::Right,
            Self::Right => Self::Decimal,
            Self::Decimal => Self::Left,
        }
    }

    pub fn to_tab_align(self) -> TabAlign {
        match self {
            Self::Left => TabAlign::Left,
            Self::Center => TabAlign::Center,
            Self::Right => TabAlign::Right,
            Self::Decimal => TabAlign::Decimal,
        }
    }
}

pub(crate) fn paint_tab_stop_icon(painter: &egui::Painter, rect: egui::Rect, kind: TabStopKind, col: egui::Color32) {
    let (c, st) = (rect.center(), egui::Stroke::new(1.5_f32, col));
    let (x0, x1, vx) = match kind {
        TabStopKind::Left => (c.x - 3.0, c.x + 3.5, c.x - 3.0),
        TabStopKind::Right => (c.x - 3.5, c.x + 3.0, c.x + 3.0),
        TabStopKind::Center | TabStopKind::Decimal => (c.x - 4.0, c.x + 4.0, c.x),
    };
    painter.line_segment([egui::pos2(vx, c.y - 4.0), egui::pos2(vx, c.y + 3.5)], st);
    painter.line_segment([egui::pos2(x0, c.y + 3.5), egui::pos2(x1, c.y + 3.5)], st);
    if kind == TabStopKind::Decimal {
        painter.circle_filled(egui::pos2(c.x + 3.5, c.y - 0.5), 1.3, col);
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct HorizontalRulerDelta {
    pub margin_l_mm: f32,
    pub margin_r_mm: f32,
    pub first_line_pt: f32,
    pub left_indent_delta: i8,
    pub right_indent_pt: f32,
    pub add_tab_pt: Option<(f32, TabAlign)>,
    pub move_tab: Option<(usize, f32)>,
    pub remove_tab_idx: Option<usize>,
}

pub(crate) fn draw_ruler_ticks(
    painter: &egui::Painter, base_x: f32, limit_x: f32, dir: f32, max_mm: i32,
    scale: f32, start_mm: i32, zero_label: bool, rect: egui::Rect, in_cm: bool, col: egui::Color32,
) {
    let tick_stroke = egui::Stroke::new(1.0_f32, col);
    let mut mm = start_mm;
    while mm <= max_mm {
        let x = base_x + dir * mm as f32 * scale;
        if (dir < 0.0 && x >= limit_x) || (dir > 0.0 && x <= limit_x) {
            let h = if mm % 10 == 0 { 5.5 } else if mm % 5 == 0 { 4.0 } else { 2.2 };
            painter.line_segment([egui::pos2(x, rect.max.y - 3.0 - h), egui::pos2(x, rect.max.y - 3.0)], tick_stroke);
            if mm % 10 == 0 && (mm > 0 || zero_label) {
                let lbl = if in_cm { format!("{}", mm / 10) } else { format!("{mm}") };
                painter.text(egui::pos2(x, rect.center().y - 1.5), egui::Align2::CENTER_CENTER, lbl, egui::FontId::proportional(9.0), col);
            }
        }
        mm += 2;
    }
}
