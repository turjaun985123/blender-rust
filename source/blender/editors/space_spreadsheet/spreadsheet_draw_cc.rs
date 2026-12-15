//! Spreadsheet region drawing: chrome, visible rows, reorder overlay geometry.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_draw.cc";
pub const ORIGINAL_LINES: u32 = 391;
pub const STATUS: &str = "written-partial: GPU immediate-mode drawing and ui::Block creation replaced by a recorded draw-command list";

/// Right padding inside a cell, in UI-scale units (original: 2 * UI_SCALE_FAC).
pub fn cell_right_padding(ui_scale: f32) -> f32 { 2.0 * ui_scale }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }
impl Rect {
    pub fn width(&self) -> f32 { self.xmax - self.xmin }
    pub fn height(&self) -> f32 { self.ymax - self.ymin }
}

/// Recorded draw commands (stand-in for GPU/UI calls).
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand {
    FillRect { rect: Rect, theme_color: &'static str, alpha: f32 },
    Lines { segments: Vec<[(f32, f32); 2]>, theme_color: &'static str },
    CellText { x: i32, y: i32, width: i32, height: i32, text: String },
}

/// Drawer state needed by the region routine.
#[derive(Clone, Debug, Default)]
pub struct DrawerState {
    pub left_column_width: i32,
    pub top_row_height: i32,
    pub row_height: i32,
    pub tot_rows: i32,
    pub tot_columns: i32,
    pub column_widths: Vec<i32>,
    pub header_texts: Vec<String>,
    pub row_labels: Vec<String>,
    pub cell_texts: Vec<Vec<String>>,
    /// (old_index, new_index, offset_x_px) while reordering, if active.
    pub reorder: Option<(i32, i32, i32)>,
}
impl DrawerState {
    pub fn column_width(&self, index: i32) -> i32 {
        self.column_widths.get(index as usize).copied().unwrap_or(0)
    }
    pub fn column_x(&self, index: i32) -> i32 {
        self.left_column_width
            + (0..index).map(|i| self.column_width(i)).sum::<i32>()
    }
    pub fn total_width(&self) -> i32 { self.column_x(self.tot_columns) }
    pub fn total_height(&self) -> i32 {
        self.top_row_height + self.tot_rows * self.row_height
    }
}

/// Rows intersecting the visible rect (view coordinates, y up, content
/// hanging below y=0 under the header). Returns (first, last_exclusive).
pub fn get_visible_rows(
    drawer: &DrawerState, view_ymin: f32, view_ymax: f32,
) -> (i32, i32) {
    if drawer.row_height <= 0 || drawer.tot_rows <= 0 { return (0, 0); }
    let top = -(drawer.top_row_height as f32);
    let first = (((top - view_ymax) / drawer.row_height as f32).floor() as i32)
        .clamp(0, drawer.tot_rows);
    let last = (((top - view_ymin) / drawer.row_height as f32).ceil() as i32)
        .clamp(first, drawer.tot_rows);
    (first, last)
}

/// View2D total rect: x from 0, y from -total_height to 0.
pub fn update_view2d_tot_rect(drawer: &DrawerState) -> Rect {
    Rect {
        xmin: 0.0, ymin: -(drawer.total_height() as f32),
        xmax: drawer.total_width() as f32, ymax: 0.0,
    }
}

fn row_rect(drawer: &DrawerState, row: i32) -> Rect {
    let ymax = -(drawer.top_row_height + row * drawer.row_height) as f32;
    Rect {
        xmin: 0.0, ymin: ymax - drawer.row_height as f32,
        xmax: drawer.total_width() as f32, ymax,
    }
}

/// Alternating row overlay for odd rows in the visible range.
pub fn draw_alternating_row_overlay(
    drawer: &DrawerState, first: i32, last: i32,
) -> Vec<DrawCommand> {
    (first..last).filter(|r| r % 2 == 1).map(|r| DrawCommand::FillRect {
        rect: row_rect(drawer, r), theme_color: "TH_ROW_ALTERNATE", alpha: 1.0,
    }).collect()
}

pub fn draw_index_column_background(drawer: &DrawerState) -> DrawCommand {
    DrawCommand::FillRect {
        rect: Rect {
            xmin: 0.0, ymin: -(drawer.total_height() as f32),
            xmax: drawer.left_column_width as f32, ymax: 0.0,
        },
        theme_color: "TH_BACK", alpha: 1.0,
    }
}
pub fn draw_top_row_background(drawer: &DrawerState) -> DrawCommand {
    DrawCommand::FillRect {
        rect: Rect {
            xmin: 0.0, ymin: -(drawer.top_row_height as f32),
            xmax: drawer.total_width() as f32, ymax: 0.0,
        },
        theme_color: "TH_BACK", alpha: 1.0,
    }
}

/// Vertical column separators plus horizontal row separators (visible rows).
pub fn draw_separator_lines(
    drawer: &DrawerState, first: i32, last: i32,
) -> DrawCommand {
    let mut segments = Vec::new();
    let bottom = -(drawer.total_height() as f32);
    for i in 0..=drawer.tot_columns {
        let x = drawer.column_x(i) as f32;
        segments.push([(x, bottom), (x, 0.0)]);
    }
    for r in first..=last {
        let y = -(drawer.top_row_height + r * drawer.row_height) as f32;
        segments.push([(0.0, y), (drawer.total_width() as f32, y)]);
    }
    DrawCommand::Lines { segments, theme_color: "TH_TEXT" }
}

/// Reorder overlay: translucent source column (alpha 0.3) and insertion
/// marker at the destination edge (alpha 0.6), matching the original.
pub fn draw_column_reorder_overlay(drawer: &DrawerState) -> Vec<DrawCommand> {
    let Some((old_index, new_index, offset_x)) = drawer.reorder else {
        return Vec::new();
    };
    let height = drawer.total_height() as f32;
    let src_x = (drawer.column_x(old_index) + offset_x) as f32;
    let src_w = drawer.column_width(old_index) as f32;
    let dst_x = drawer.column_x(new_index) as f32;
    vec![
        DrawCommand::FillRect {
            rect: Rect { xmin: src_x, ymin: -height, xmax: src_x + src_w, ymax: 0.0 },
            theme_color: "TH_TEXT", alpha: 0.3,
        },
        DrawCommand::FillRect {
            rect: Rect { xmin: dst_x - 1.0, ymin: -height, xmax: dst_x + 1.0, ymax: 0.0 },
            theme_color: "TH_TEXT", alpha: 0.6,
        },
    ]
}

/// Full region draw: backgrounds, overlay, separators, then cell texts for
/// the visible rows (header, index column, content).
pub fn draw_spreadsheet_in_region(
    drawer: &DrawerState, view_ymin: f32, view_ymax: f32, ui_scale: f32,
) -> Vec<DrawCommand> {
    let mut out = vec![
        draw_index_column_background(drawer),
        draw_top_row_background(drawer),
    ];
    let (first, last) = get_visible_rows(drawer, view_ymin, view_ymax);
    out.extend(draw_alternating_row_overlay(drawer, first, last));
    out.push(draw_separator_lines(drawer, first, last));
    let pad = cell_right_padding(ui_scale) as i32;
    // Header cells.
    for col in 0..drawer.tot_columns {
        out.push(DrawCommand::CellText {
            x: drawer.column_x(col), y: -drawer.top_row_height,
            width: drawer.column_width(col) - pad, height: drawer.top_row_height,
            text: drawer.header_texts.get(col as usize).cloned().unwrap_or_default(),
        });
    }
    for row in first..last {
        let y = -(drawer.top_row_height + (row + 1) * drawer.row_height);
        out.push(DrawCommand::CellText {
            x: 0, y, width: drawer.left_column_width - pad,
            height: drawer.row_height,
            text: drawer.row_labels.get(row as usize).cloned().unwrap_or_default(),
        });
        for col in 0..drawer.tot_columns {
            out.push(DrawCommand::CellText {
                x: drawer.column_x(col), y,
                width: drawer.column_width(col) - pad, height: drawer.row_height,
                text: drawer.cell_texts.get(row as usize)
                    .and_then(|r| r.get(col as usize)).cloned().unwrap_or_default(),
            });
        }
    }
    out.extend(draw_column_reorder_overlay(drawer));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn drawer() -> DrawerState {
        DrawerState {
            left_column_width: 50, top_row_height: 20, row_height: 10,
            tot_rows: 100, tot_columns: 2, column_widths: vec![80, 80],
            header_texts: vec!["a".into(), "b".into()],
            row_labels: (0..100).map(|i| i.to_string()).collect(),
            cell_texts: vec![vec!["x".into(), "y".into()]; 100],
            reorder: None,
        }
    }
    #[test]
    fn visible_rows_window() {
        let d = drawer();
        // View showing y in [-120, -20]: rows 0..10.
        assert_eq!(get_visible_rows(&d, -120.0, -20.0), (0, 10));
        assert_eq!(get_visible_rows(&d, -1020.0, 0.0), (0, 100));
    }
    #[test]
    fn tot_rect_and_draw() {
        let d = drawer();
        let r = update_view2d_tot_rect(&d);
        assert_eq!(r.xmax, 210.0);
        assert_eq!(r.ymin, -1020.0);
        let cmds = draw_spreadsheet_in_region(&d, -120.0, -20.0, 1.0);
        // 2 backgrounds + 5 odd rows + separators + 2 header + 10*(1+2) cells.
        assert_eq!(cmds.len(), 2 + 5 + 1 + 2 + 30);
    }
    #[test]
    fn reorder_overlay_alphas() {
        let mut d = drawer();
        d.reorder = Some((0, 2, 15));
        let cmds = draw_column_reorder_overlay(&d);
        assert_eq!(cmds.len(), 2);
        match &cmds[0] {
            DrawCommand::FillRect { alpha, .. } => assert_eq!(*alpha, 0.3),
            _ => panic!("expected fill"),
        }
    }
}
