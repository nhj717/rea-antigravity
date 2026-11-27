mod buttons;
mod paint;
mod paint_more;

use eframe::egui;

use crate::fonts::{HANCOM_BLUE, YACHAE_GREEN};

pub use buttons::{ribbon_group, ribbon_large_button, ribbon_small_button};
pub use paint::paint_icon;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Open,
    Save,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Find,
    Replace,
    Duplicate,
    MergePara,
    Delete,
    Table,
    Image,
    TextBox,
    HorizLine,
    PageBreak,
    HeaderFooter,
    Footnote,
    Hyperlink,
    CharMap,
    Calendar,
    Memo,
    NewPara,
    StylePainter,
    ClearFormat,
    Indent,
    Outdent,
    CharShape,
    ParaShape,
    PageSetup,
    Orientation,
    Columns,
    PageBorder,
    PageNum,
    Lock,
    Shield,
    Mask,
    CleanMeta,
    ExportDoc,
    Spellcheck,
    WordCount,
    TrackChanges,
    AutoCorrect,
    Compare,
    XmlCode,
    Settings,
    Skin,
    Zoom,
    RowAdd,
    RowDel,
    ColAdd,
    ColDel,
    HeaderRow,
    NewDoc,
    Print,
    Preview,
    Equation,
    Toc,
    Hanja,
    Snippet,
    AlignJustify,
    AlignLeft,
    AlignCenter,
    AlignRight,
    AlignDistribute,
    AlignDivide,
    VertTop,
    VertMiddle,
    VertBottom,
    Sort,
    BulletList,
    NumberList,
    Shape,
    CellMerge,
    CellSplit,
    FormulaSum,
}

/// Shared vector drawing geometry, semantic palette, and strokes for 2D ribbon icons.
pub(super) struct IconDrawCtx<'a> {
    pub painter: &'a egui::Painter,
    pub c: egui::Pos2,
    pub s: f32,
    pub u: f32,
    pub blue: egui::Color32,
    pub green: egui::Color32,
    pub slate: egui::Color32,
    pub amber: egui::Color32,
    pub red: egui::Color32,
    pub soft_blue: egui::Color32,
    pub soft_green: egui::Color32,
    pub st: egui::Stroke,
    pub st_blue: egui::Stroke,
    pub st_green: egui::Stroke,
    pub st_red: egui::Stroke,
}

impl<'a> IconDrawCtx<'a> {
    pub fn new(painter: &'a egui::Painter, rect: egui::Rect, dark: bool) -> Self {
        let c = rect.center();
        let s = rect.width().min(rect.height());
        let u = s / 20.0;
        let blue = HANCOM_BLUE;
        let green = YACHAE_GREEN;
        let slate = if dark {
            egui::Color32::from_rgb(203, 213, 225)
        } else {
            egui::Color32::from_rgb(65, 80, 100)
        };
        let amber = egui::Color32::from_rgb(217, 119, 6);
        let red = egui::Color32::from_rgb(200, 45, 45);
        Self {
            painter,
            c,
            s,
            u,
            blue,
            green,
            slate,
            amber,
            red,
            soft_blue: egui::Color32::from_rgb(212, 232, 252),
            soft_green: egui::Color32::from_rgb(214, 240, 224),
            st: egui::Stroke::new((1.4 * u).max(1.1), slate),
            st_blue: egui::Stroke::new((1.5 * u).max(1.2), blue),
            st_green: egui::Stroke::new((1.5 * u).max(1.2), green),
            st_red: egui::Stroke::new((1.5 * u).max(1.2), red),
        }
    }

    pub fn pt(&self, dx: f32, dy: f32) -> egui::Pos2 {
        egui::pos2(self.c.x + dx * self.u, self.c.y + dy * self.u)
    }

    pub fn r_box(&self, dx1: f32, dy1: f32, dx2: f32, dy2: f32) -> egui::Rect {
        egui::Rect::from_min_max(self.pt(dx1, dy1), self.pt(dx2, dy2))
    }
}
