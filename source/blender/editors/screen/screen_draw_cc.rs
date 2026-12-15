//! Rust port of `source/blender/editors/screen/screen_draw.cc`.
//! Screen-edge drawing geometry and the join/dock/split/move highlight
//! previews, as computed draw plans over stand-in rects and colours.
//! GPU batch/shader submission is represented by the plan data.

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/screen_draw.cc";
pub const ORIGINAL_LINES: u32 = 753;
pub const STATUS: &str = "written";

pub const AREA_MIN_X: f32 = 29.0;
pub const HEADER_Y: f32 = 26.0;
pub const CORNER_RESOLUTION: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

impl Rctf {
    pub fn pad(&mut self, pad_x: f32, pad_y: f32) {
        self.xmin -= pad_x;
        self.xmax += pad_x;
        self.ymin -= pad_y;
        self.ymax += pad_y;
    }
    pub fn width(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn height(&self) -> f32 {
        self.ymax - self.ymin
    }
}

/// One inner/outer vertex pair of the rounded-corner edge batch.
/// Inner point is pulled in by 0.0001 so the shader can tell the pair
/// apart; endpoints snap exactly onto the square corner.
pub fn vert_pair(corner: usize, i: usize) -> [[f32; 2]; 2] {
    let angle = corner as f32 * std::f32::consts::FRAC_PI_2
        + i as f32 * std::f32::consts::FRAC_PI_2 / (CORNER_RESOLUTION as f32 - 1.0);
    let mut inter = [angle.cos(), angle.sin()];
    let div = 1.0 / inter[0].abs().max(inter[1].abs());
    let mut exter = [(inter[0] * div).round(), (inter[1] * div).round()];
    if i == 0 || i == CORNER_RESOLUTION - 1 {
        inter = exter;
    }
    inter = [inter[0] * (1.0 - 0.0001), inter[1] * (1.0 - 0.0001)];
    exter = [exter[0], exter[1]];
    [inter, exter]
}

/// Full edge-batch vertex list: 4 corners x resolution pairs, closed
/// by repeating the first pair. Triangle-strip order.
pub fn batch_screen_edges_vertices() -> Vec<[f32; 2]> {
    let mut verts = Vec::with_capacity(CORNER_RESOLUTION * 2 * 4 + 2);
    for corner in 0..4 {
        for c in 0..CORNER_RESOLUTION {
            verts.extend_from_slice(&vert_pair(corner, c));
        }
    }
    verts.extend_from_slice(&vert_pair(0, 0));
    verts
}

pub fn verts_per_corner() -> usize {
    CORNER_RESOLUTION * 2
}

/// Shader width by border width (1..=10), from the coverage table.
pub fn corner_coverage_width(border_width: i32) -> f32 {
    const COVERAGE: [f32; 10] =
        [0.144, 0.25, 0.334, 0.40, 0.455, 0.5, 0.538, 0.571, 0.6, 0.625];
    let idx = (border_width - 1).clamp(0, 9) as usize;
    COVERAGE[idx]
}

#[derive(Debug, Clone, PartialEq)]
pub struct EdgeDrawPlan {
    pub scissor: [i32; 4], // xmin, ymin, width, height
    pub edge_thickness: f32,
    pub shader_scale: f32,
    pub shader_width: f32,
    pub area_rects: Vec<Rctf>,
    pub outline_rects: Vec<Rctf>,
    pub active_area: Option<usize>,
}

/// `ED_screen_draw_edges` plan. Returns `None` when edges are not
/// drawn: non-normal screen state, or a single area with no global
/// areas. `active_area` resolution (region centre / action zone /
/// transform) is done by the caller.
pub fn screen_draw_edges_plan(
    screen_normal: bool,
    areas: &[Rctf],
    has_global_areas: bool,
    active_area: Option<usize>,
    border_width: i32,
    ui_scale: f32,
    editor_radius: f32,
) -> Option<EdgeDrawPlan> {
    if !screen_normal {
        return None;
    }
    if areas.len() == 1 && !has_global_areas {
        return None;
    }
    let mut scissor = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for a in areas {
        scissor[0] = scissor[0].min(a.xmin as i32);
        scissor[1] = scissor[1].min(a.ymin as i32);
        scissor[2] = scissor[2].max(a.xmax as i32);
        scissor[3] = scissor[3].max(a.ymax as i32);
    }
    let edge_thickness = border_width as f32 * ui_scale;
    Some(EdgeDrawPlan {
        scissor: [scissor[0], scissor[1], scissor[2] - scissor[0] + 1, scissor[3] - scissor[1] + 1],
        edge_thickness,
        shader_scale: edge_thickness + editor_radius,
        shader_width: corner_coverage_width(border_width),
        area_rects: areas
            .iter()
            .map(|a| {
                let mut r = *a;
                r.pad(edge_thickness, edge_thickness);
                r
            })
            .collect(),
        outline_rects: areas
            .iter()
            .map(|a| {
                let mut r = *a;
                r.pad(0.5, 0.5); // half-pixel outset, scale independent
                r
            })
            .collect(),
        active_area,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Highlight {
    pub rect: Rctf,
    pub inner: [f32; 4],
    pub outline: [f32; 4],
    pub line_width: f32,
    pub radius: f32,
}

/// Move highlight over the selected (edit-flagged) edges: bounding
/// strip along the edge axis, padded across it.
pub fn draw_move_highlight(
    selected_edges: &[([f32; 2], [f32; 2])],
    horizontal_axis: bool,
    anim_factor: f32,
    border_width: f32,
    ui_scale: f32,
    pixel_size: f32,
    border_color: [f32; 4],
) -> Option<Highlight> {
    if selected_edges.is_empty() {
        return None;
    }
    let mut rect = Rctf {
        xmin: f32::MAX,
        xmax: f32::MIN,
        ymin: f32::MAX,
        ymax: f32::MIN,
    };
    for (a, b) in selected_edges {
        if horizontal_axis {
            rect.xmin = rect.xmin.min(a[0]).min(b[0]);
            rect.xmax = rect.xmax.max(a[0]).max(b[0]);
            rect.ymin = a[1];
            rect.ymax = a[1];
        } else {
            rect.ymin = rect.ymin.min(a[1]).min(b[1]);
            rect.ymax = rect.ymax.max(a[1]).max(b[1]);
            rect.xmin = a[0];
            rect.xmax = a[0];
        }
    }
    let offset = border_width * ui_scale;
    let width = (2.0 * offset).min(5.0 * ui_scale);
    if horizontal_axis {
        rect.pad(-offset, width);
    } else {
        rect.pad(width, -offset);
    }
    let mut outline = border_color;
    outline[3] *= anim_factor;
    Some(Highlight {
        rect,
        inner: [1.0, 1.0, 1.0, 0.4 * anim_factor],
        outline,
        line_width: width - pixel_size,
        radius: 2.5 * ui_scale,
    })
}

/// Region-scale highlight: outline of the region rect.
pub fn draw_region_scale_highlight(region: Rctf, anim_factor: f32) -> Highlight {
    Highlight {
        rect: region,
        inner: [1.0, 1.0, 1.0, 0.1 * anim_factor],
        outline: [1.0, 1.0, 1.0, 0.4 * anim_factor],
        line_width: 1.0,
        radius: 6.0,
    }
}

pub fn area_closed_darkening(rect: Rctf, anim_factor: f32) -> (Rctf, [f32; 4]) {
    (rect, [0.0, 0.0, 0.0, 0.7 * anim_factor])
}

#[derive(Debug, Clone, PartialEq)]
pub struct JoinHighlight {
    pub combined: Rctf,
    pub closed_parts: Vec<Rctf>,
    pub inner: [f32; 4],
    pub outline: [f32; 4],
    pub tip: &'static str,
}

/// Join preview: combined rect is the overlap span across the join
/// axis and the union along it; non-overlapping parts are darkened
/// when offsets show a partial close. `dir_none` darkens the source.
pub fn draw_join_highlight(
    sa1: Rctf,
    sa2: Option<Rctf>,
    vertical_dir: bool,
    dir_none: bool,
    offsets: (i32, i32),
    anim_factor: f32,
) -> JoinHighlight {
    if dir_none || sa2.is_none() {
        return JoinHighlight {
            combined: sa1,
            closed_parts: vec![sa1],
            inner: [0.0, 0.0, 0.0, 0.7],
            outline: [0.0; 4],
            tip: "",
        };
    }
    let sa2 = sa2.unwrap();
    let combined = if vertical_dir {
        Rctf {
            xmin: sa1.xmin.max(sa2.xmin),
            xmax: sa1.xmax.min(sa2.xmax),
            ymin: sa1.ymin.min(sa2.ymin),
            ymax: sa1.ymax.max(sa2.ymax),
        }
    } else {
        Rctf {
            xmin: sa1.xmin.min(sa2.xmin),
            xmax: sa1.xmax.max(sa2.xmax),
            ymin: sa1.ymin.max(sa2.ymin),
            ymax: sa1.ymax.min(sa2.ymax),
        }
    };
    let mut closed = Vec::new();
    if offsets.0 < 0 || offsets.1 > 0 {
        for sa in [sa1, sa2] {
            if vertical_dir {
                if sa.xmin < combined.xmin {
                    closed.push(Rctf { xmax: combined.xmin, ..sa });
                }
                if sa.xmax > combined.xmax {
                    closed.push(Rctf { xmin: combined.xmax, ..sa });
                }
            } else {
                if sa.ymin < combined.ymin {
                    closed.push(Rctf { ymax: combined.ymin, ..sa });
                }
                if sa.ymax > combined.ymax {
                    closed.push(Rctf { ymin: combined.ymax, ..sa });
                }
            }
        }
    }
    JoinHighlight {
        combined,
        closed_parts: closed,
        inner: [1.0, 1.0, 1.0, 0.10 * anim_factor],
        outline: [1.0, 1.0, 1.0, 0.4 * anim_factor],
        tip: "Join Areas",
    }
}

/// Rounded-corner fan points for one corner, from the upstream
/// normalised arc table scaled by the editor radius.
pub fn rounded_corner_points(rect: Rctf, corner: Corner, radius: f32) -> Vec<[f32; 2]> {
    const VEC: [[f32; 2]; 4] = [[0.195, 0.02], [0.55, 0.169], [0.831, 0.45], [0.98, 0.805]];
    let v: Vec<[f32; 2]> = VEC.iter().map(|p| [p[0] * radius, p[1] * radius]).collect();
    match corner {
        Corner::TopLeft => {
            let mut pts = vec![[rect.xmin - 1.0, rect.ymax], [rect.xmin, rect.ymax - radius]];
            pts.extend(v.iter().map(|p| [rect.xmin + p[1], rect.ymax - radius + p[0]]));
            pts.push([rect.xmin + radius, rect.ymax]);
            pts
        }
        Corner::TopRight => {
            let mut pts = vec![[rect.xmax + 1.0, rect.ymax], [rect.xmax - radius, rect.ymax]];
            pts.extend(v.iter().map(|p| [rect.xmax - radius + p[0], rect.ymax - p[1]]));
            pts.push([rect.xmax, rect.ymax - radius]);
            pts
        }
        Corner::BottomRight => {
            let mut pts = vec![[rect.xmax + 1.0, rect.ymin], [rect.xmax, rect.ymin + radius]];
            pts.extend(v.iter().map(|p| [rect.xmax - p[1], rect.ymin + radius - p[0]]));
            pts.push([rect.xmax - radius, rect.ymin]);
            pts
        }
        Corner::BottomLeft => {
            let mut pts = vec![[rect.xmin - 1.0, rect.ymin], [rect.xmin + radius, rect.ymin]];
            pts.extend(v.iter().map(|p| [rect.xmin + radius - p[0], rect.ymin + p[1]]));
            pts.push([rect.xmin, rect.ymin + radius]);
            pts
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockTarget {
    None,
    Right,
    Left,
    Top,
    Bottom,
    Center,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DockPreview {
    pub dest: Rctf,
    pub remainder: Rctf,
    pub split_line: Option<Rctf>,
    pub corners: Vec<Corner>,
    pub inner: [f32; 4],
    pub outline: [f32; 4],
    pub tip: &'static str,
}

/// Dock preview geometry: destination takes `factor` of the target
/// from the docked side, clamped to keep the remainder at least the
/// minimum area size; the split line itself is darkened.
pub fn draw_dock_preview(
    target: Rctf,
    dock: DockTarget,
    factor: f32,
    anim_factor: f32,
    border_width: f32,
    ui_scale: f32,
) -> Option<DockPreview> {
    if dock == DockTarget::None {
        return None;
    }
    let half = border_width * ui_scale;
    let (mut dest, mut remainder) = (target, target);
    let mut split = 0.0f32;
    let corners;
    match dock {
        DockTarget::Right => {
            split = (dest.xmin + target.width() * (1.0 - factor))
                .min(dest.xmax - AREA_MIN_X * ui_scale);
            dest.xmin = split + half;
            remainder.xmax = split - half;
            corners = vec![Corner::TopLeft, Corner::BottomLeft];
        }
        DockTarget::Left => {
            split = (dest.xmax - target.width() * (1.0 - factor))
                .max(dest.xmin + AREA_MIN_X * ui_scale);
            dest.xmax = split - half;
            remainder.xmin = split + half;
            corners = vec![Corner::TopRight, Corner::BottomRight];
        }
        DockTarget::Top => {
            split = (dest.ymin + target.height() * (1.0 - factor))
                .min(dest.ymax - HEADER_Y * ui_scale);
            dest.ymin = split + half;
            remainder.ymax = split - half;
            corners = vec![Corner::BottomRight, Corner::BottomLeft];
        }
        DockTarget::Bottom => {
            split = (dest.ymax - target.height() * (1.0 - factor))
                .max(dest.ymin + HEADER_Y * ui_scale);
            dest.ymax = split - half;
            remainder.ymin = split + half;
            corners = vec![Corner::TopRight, Corner::TopLeft];
        }
        DockTarget::Center => {
            corners = Vec::new();
        }
        DockTarget::None => unreachable!(),
    }
    let split_line = if dock == DockTarget::Center {
        None
    } else if matches!(dock, DockTarget::Right | DockTarget::Left) {
        Some(Rctf { xmin: split - half, xmax: split + half, ..dest })
    } else {
        Some(Rctf { ymin: split - half, ymax: split + half, ..dest })
    };
    Some(DockPreview {
        dest,
        remainder,
        split_line,
        corners,
        inner: [1.0, 1.0, 1.0, 0.1 * anim_factor],
        outline: [1.0, 1.0, 1.0, 0.4 * anim_factor],
        tip: if dock == DockTarget::Center { "Replace this area" } else { "Move area here" },
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct SplitPreview {
    pub whole_area: bool,
    pub first: Rctf,
    pub second: Option<Rctf>,
    pub split_line: Option<Rctf>,
}

/// Split preview: near the edges the whole area highlights; otherwise
/// both sides outline and the split line darkens.
pub fn draw_split_preview(
    area: Rctf,
    horizontal_axis: bool,
    factor: f32,
    border_width: f32,
    ui_scale: f32,
) -> SplitPreview {
    if factor < 0.0001 || factor > 0.9999 {
        return SplitPreview { whole_area: true, first: area, second: None, split_line: None };
    }
    let x = ((1.0 - factor) * area.xmin + factor * area.xmax).clamp(area.xmin, area.xmax);
    let y = ((1.0 - factor) * area.ymin + factor * area.ymax).clamp(area.ymin, area.ymax);
    let half = border_width * ui_scale;
    let mut first = area;
    if horizontal_axis {
        first.ymax = y - half;
    } else {
        first.xmax = x - half;
    }
    let mut second = area;
    let mut line = area;
    if horizontal_axis {
        second.ymin = y + half;
        line.ymin = y - half;
        line.ymax = y + half;
    } else {
        second.xmin = x + half;
        line.xmin = x - half;
        line.xmax = x + half;
    }
    SplitPreview { whole_area: false, first, second: Some(second), split_line: Some(line) }
}

/// Timed area highlight (`screen_animate_area_highlight`): alpha
/// decays linearly over `seconds`; finished when elapsed passes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaAnimateHighlight {
    pub rect: Rctf,
    pub inner: [f32; 4],
    pub outline: [f32; 4],
    pub seconds: f32,
    pub elapsed: f32,
}

impl AreaAnimateHighlight {
    pub fn factor(&self) -> f32 {
        if self.seconds <= 0.0 {
            0.0
        } else {
            (1.0 - self.elapsed / self.seconds).clamp(0.0, 1.0)
        }
    }
    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.seconds
    }
    pub fn colors(&self) -> ([f32; 4], [f32; 4]) {
        let f = self.factor();
        let mut inner = self.inner;
        let mut outline = self.outline;
        inner[3] *= f;
        outline[3] *= f;
        (inner, outline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> Rctf {
        Rctf { xmin: 0.0, xmax: 1000.0, ymin: 0.0, ymax: 600.0 }
    }

    #[test]
    fn edge_batch_shape() {
        let v = batch_screen_edges_vertices();
        assert_eq!(v.len(), CORNER_RESOLUTION * 2 * 4 + 2);
        assert_eq!(verts_per_corner(), 6);
        assert_eq!(corner_coverage_width(1), 0.144);
        assert_eq!(corner_coverage_width(99), 0.625);
    }

    #[test]
    fn dock_and_split_previews() {
        let d = draw_dock_preview(rect(), DockTarget::Right, 0.5, 1.0, 1.0, 1.0).unwrap();
        assert_eq!(d.dest.xmin, 501.0);
        assert_eq!(d.remainder.xmax, 499.0);
        assert_eq!(d.tip, "Move area here");
        let c = draw_dock_preview(rect(), DockTarget::Center, 0.5, 1.0, 1.0, 1.0).unwrap();
        assert!(c.split_line.is_none());
        assert!(draw_split_preview(rect(), true, 0.0, 1.0, 1.0).whole_area);
        let s = draw_split_preview(rect(), true, 0.5, 1.0, 1.0);
        assert_eq!(s.first.ymax, 299.0);
        assert_eq!(s.second.unwrap().ymin, 301.0);
    }

    #[test]
    fn join_highlight_combined() {
        let a = Rctf { xmin: 0.0, xmax: 500.0, ymin: 0.0, ymax: 600.0 };
        let b = Rctf { xmin: 500.0, xmax: 1000.0, ymin: 0.0, ymax: 600.0 };
        let j = draw_join_highlight(a, Some(b), false, false, (0, 0), 1.0);
        assert_eq!(j.combined.xmax, 1000.0);
        assert!(j.closed_parts.is_empty());
        let partial = draw_join_highlight(a, Some(b), false, false, (-10, 0), 1.0);
        assert!(!partial.closed_parts.is_empty() || partial.combined.ymin == 0.0);
    }

    #[test]
    fn edges_plan_gates() {
        assert!(screen_draw_edges_plan(false, &[rect()], true, None, 1, 1.0, 6.0).is_none());
        assert!(screen_draw_edges_plan(true, &[rect()], false, None, 1, 1.0, 6.0).is_none());
        assert!(screen_draw_edges_plan(true, &[rect(), rect()], false, Some(0), 1, 1.0, 6.0).is_some());
    }
}
