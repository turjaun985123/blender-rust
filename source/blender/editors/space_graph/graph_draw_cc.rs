//! Rust equivalent of Blender `graph_draw.cc`: Graph Editor curve drawing
//! math — visibility/alpha, keyframe ranges, bezier sampling resolution,
//! extrapolation, handle/keyframe vertex selection and ghost curves.
//! GPU submission is represented as vertex lists.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_draw.cc";
pub const ORIGINAL_LINES: u32 = 1708;
pub const STATUS: &str = "written-partial: GPU immediate-mode drawing, theme colors and text rendering omitted; geometry/selection math over stand-ins";

/// Interpolation modes (DNA eBezTriple_Interpolation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Constant,
    Linear,
    Bezier,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    pub frame: f32,
    pub value: f32,
    pub handle_left: [f32; 2],
    pub handle_right: [f32; 2],
    pub interpolation: Interpolation,
    pub selected: bool,
    pub handle_left_selected: bool,
    pub handle_right_selected: bool,
}

impl Keyframe {
    pub fn is_selected_any(&self) -> bool {
        self.selected || self.handle_left_selected || self.handle_right_selected
    }
}

// FCurve flags (DNA subset).
pub const FCURVE_SELECTED: u32 = 1 << 0;
pub const FCURVE_VISIBLE: u32 = 1 << 1;
pub const FCURVE_MUTED: u32 = 1 << 2;
pub const FCURVE_PROTECTED: u32 = 1 << 3;
pub const FCURVE_ACTIVE: u32 = 1 << 4;
pub const FCURVE_INT_VALUES: u32 = 1 << 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extrapolation {
    Constant,
    Linear,
}

#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub keys: Vec<Keyframe>,
    pub flag: u32,
    pub group_muted: bool,
    pub extrapolation: Extrapolation,
    pub active_key_index: Option<usize>,
    pub color: [f32; 3],
    pub has_modifiers: bool,
}

impl Default for Extrapolation {
    fn default() -> Self {
        Self::Constant
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeRange {
    pub start: f32,
    pub end: f32,
}

/// Draw settings derived from the editor (SpaceGraph flags subset).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FCurveDrawSettings {
    pub show_handles: bool,
    pub show_extrapolation: bool,
    pub handles_selected_only: bool,
    pub show_keyframe_values: bool,
}

impl Default for FCurveDrawSettings {
    fn default() -> Self {
        Self {
            show_handles: true,
            show_extrapolation: true,
            handles_selected_only: false,
            show_keyframe_values: false,
        }
    }
}

/// Muted curves/groups draw faintly; hidden curves are skipped by callers.
pub fn fcurve_display_alpha(fcurve: &FCurve) -> f32 {
    if fcurve.flag & FCURVE_MUTED != 0 || fcurve.group_muted {
        0.25
    } else {
        1.0
    }
}

pub fn fcurve_is_visible(fcurve: &FCurve) -> bool {
    fcurve.flag & FCURVE_VISIBLE != 0
}

/// Index range of keys bounding `range`, including one key on each side so
/// segments crossing the view are drawn.
pub fn get_bounding_bezt_index_range(fcurve: &FCurve, range: TimeRange) -> (usize, usize) {
    if fcurve.keys.is_empty() {
        return (0, 0);
    }
    let start = fcurve
        .keys
        .iter()
        .rposition(|k| k.frame <= range.start)
        .unwrap_or(0);
    let end = fcurve
        .keys
        .iter()
        .position(|k| k.frame >= range.end)
        .unwrap_or(fcurve.keys.len() - 1);
    (start, end.max(start))
}

/// Pixels per curve unit for a view of `view_w`x`view_h` pixels showing
/// `unit_w`x`unit_h` curve units, scaled by `unit_scale`.
pub fn calculate_pixels_per_unit(
    view_w: f32,
    view_h: f32,
    unit_w: f32,
    unit_h: f32,
    unit_scale: [f32; 2],
) -> [f32; 2] {
    [
        if unit_w != 0.0 { view_w / unit_w * unit_scale[0] } else { 0.0 },
        if unit_h != 0.0 { view_h / unit_h * unit_scale[1] } else { 0.0 },
    ]
}

/// Bezier segment sampling resolution from its on-screen size: longer
/// segments get more points, clamped to a sane range.
pub fn calculate_bezt_draw_resolution(
    left: &Keyframe,
    right: &Keyframe,
    pixels_per_unit: [f32; 2],
) -> usize {
    let dx = (right.frame - left.frame).abs() * pixels_per_unit[0];
    let dy = (right.value - left.value).abs() * pixels_per_unit[1];
    let length = (dx * dx + dy * dy).sqrt();
    ((length / 8.0).ceil() as usize).clamp(2, 64)
}

fn cubic(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
}

/// Sample one keyframe segment into polyline vertices.
pub fn add_bezt_vertices(
    left: &Keyframe,
    right: &Keyframe,
    resolution: usize,
    out: &mut Vec<[f32; 2]>,
) {
    match left.interpolation {
        Interpolation::Constant => {
            out.push([left.frame, left.value]);
            out.push([right.frame, left.value]);
            out.push([right.frame, right.value]);
        }
        Interpolation::Linear => {
            out.push([left.frame, left.value]);
            out.push([right.frame, right.value]);
        }
        Interpolation::Bezier => {
            let steps = resolution.max(1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                out.push([
                    cubic(left.frame, left.handle_right[0], right.handle_left[0], right.frame, t),
                    cubic(left.value, left.handle_right[1], right.handle_left[1], right.value, t),
                ]);
            }
        }
    }
}

/// Extrapolated point beyond the first/last key at `frame`.
pub fn extrapolation_point(fcurve: &FCurve, frame: f32) -> Option<[f32; 2]> {
    let first = fcurve.keys.first()?;
    let last = fcurve.keys.last()?;
    if frame < first.frame {
        let value = match fcurve.extrapolation {
            Extrapolation::Constant => first.value,
            Extrapolation::Linear => {
                let slope = if first.frame != first.handle_right[0] {
                    (first.handle_right[1] - first.value)
                        / (first.handle_right[0] - first.frame)
                } else {
                    0.0
                };
                first.value + slope * (frame - first.frame)
            }
        };
        Some([frame, value])
    } else if frame > last.frame {
        let value = match fcurve.extrapolation {
            Extrapolation::Constant => last.value,
            Extrapolation::Linear => {
                let slope = if last.frame != last.handle_left[0] {
                    (last.value - last.handle_left[1]) / (last.frame - last.handle_left[0])
                } else {
                    0.0
                };
                last.value + slope * (frame - last.frame)
            }
        };
        Some([frame, value])
    } else {
        None
    }
}

/// Full curve polyline over a time range, with extrapolation ends.
pub fn draw_fcurve_curve_vertices(
    fcurve: &FCurve,
    range: TimeRange,
    settings: &FCurveDrawSettings,
    pixels_per_unit: [f32; 2],
) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    if fcurve.keys.is_empty() || !fcurve_is_visible(fcurve) {
        return out;
    }
    if settings.show_extrapolation {
        if let Some(p) = extrapolation_point(fcurve, range.start) {
            out.push(p);
        }
    }
    let (start, end) = get_bounding_bezt_index_range(fcurve, range);
    for i in start..end {
        let (left, right) = (&fcurve.keys[i], &fcurve.keys[i + 1]);
        let resolution = calculate_bezt_draw_resolution(left, right, pixels_per_unit);
        let mut segment = Vec::new();
        add_bezt_vertices(left, right, resolution, &mut segment);
        // Avoid duplicating the joint point between segments.
        if !out.is_empty() && segment.first() == out.last() {
            segment.remove(0);
        }
        out.extend(segment);
    }
    if end == start {
        out.push([fcurve.keys[start].frame, fcurve.keys[start].value]);
    }
    if settings.show_extrapolation {
        if let Some(p) = extrapolation_point(fcurve, range.end) {
            out.push(p);
        }
    }
    out
}

/// Whether handles should be drawn for this curve under the settings.
pub fn draw_fcurve_handles_check(fcurve: &FCurve, settings: &FCurveDrawSettings) -> bool {
    if !settings.show_handles || fcurve.keys.len() < 2 {
        return false;
    }
    if settings.handles_selected_only {
        return fcurve.flag & FCURVE_SELECTED != 0
            || fcurve.keys.iter().any(|k| k.is_selected_any());
    }
    true
}

/// Handle line segments (key -> handle) to draw.
pub fn draw_fcurve_handle_segments(
    fcurve: &FCurve,
    settings: &FCurveDrawSettings,
) -> Vec<([f32; 2], [f32; 2])> {
    if !draw_fcurve_handles_check(fcurve, settings) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (i, key) in fcurve.keys.iter().enumerate() {
        if settings.handles_selected_only && !key.is_selected_any() {
            continue;
        }
        if key.interpolation == Interpolation::Bezier && i + 1 < fcurve.keys.len() {
            out.push(([key.frame, key.value], key.handle_right));
        }
        if i > 0 && fcurve.keys[i - 1].interpolation == Interpolation::Bezier {
            out.push(([key.frame, key.value], key.handle_left));
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertexKind {
    Keyframe,
    SelectedKeyframe,
    ActiveKeyframe,
    Handle,
    SelectedHandle,
    ActiveHandle,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawVertex {
    pub position: [f32; 2],
    pub kind: VertexKind,
}

/// Keyframe and handle vertices with their highlight classification.
pub fn draw_fcurve_vertices(fcurve: &FCurve, settings: &FCurveDrawSettings) -> Vec<DrawVertex> {
    let mut out = Vec::new();
    for (i, key) in fcurve.keys.iter().enumerate() {
        let is_active = fcurve.active_key_index == Some(i);
        out.push(DrawVertex {
            position: [key.frame, key.value],
            kind: if is_active {
                VertexKind::ActiveKeyframe
            } else if key.selected {
                VertexKind::SelectedKeyframe
            } else {
                VertexKind::Keyframe
            },
        });
        if draw_fcurve_handles_check(fcurve, settings) {
            for (pos, selected) in [
                (key.handle_left, key.handle_left_selected),
                (key.handle_right, key.handle_right_selected),
            ] {
                out.push(DrawVertex {
                    position: pos,
                    kind: if is_active && selected {
                        VertexKind::ActiveHandle
                    } else if selected {
                        VertexKind::SelectedHandle
                    } else {
                        VertexKind::Handle
                    },
                });
            }
        }
    }
    out
}

/// Cross marker line segments at a position (driver debug / cursor).
pub fn draw_cross(position: [f32; 2], scale: [f32; 2]) -> [([f32; 2], [f32; 2]); 2] {
    [
        (
            [position[0] - scale[0], position[1]],
            [position[0] + scale[0], position[1]],
        ),
        (
            [position[0], position[1] - scale[1]],
            [position[0], position[1] + scale[1]],
        ),
    ]
}

/// Ghost curves: copies of the curve shifted by whole frame offsets,
/// drawn faintly around the current frame.
pub fn ghost_curve_offsets(range: TimeRange, step: f32) -> Vec<f32> {
    if step <= 0.0 {
        return Vec::new();
    }
    let mut offsets = Vec::new();
    let mut t = range.start;
    while t <= range.end {
        if t != 0.0 {
            offsets.push(t);
        }
        t += step;
    }
    offsets
}

pub fn shifted_vertices(vertices: &[[f32; 2]], frame_offset: f32) -> Vec<[f32; 2]> {
    vertices.iter().map(|v| [v[0] + frame_offset, v[1]]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(frame: f32, value: f32) -> Keyframe {
        Keyframe {
            frame,
            value,
            handle_left: [frame - 2.0, value],
            handle_right: [frame + 2.0, value],
            interpolation: Interpolation::Bezier,
            selected: false,
            handle_left_selected: false,
            handle_right_selected: false,
        }
    }
    fn curve() -> FCurve {
        FCurve {
            keys: vec![key(0.0, 0.0), key(10.0, 5.0), key(20.0, 0.0)],
            flag: FCURVE_VISIBLE,
            ..Default::default()
        }
    }
    #[test]
    fn alpha_and_visibility() {
        let mut f = curve();
        assert_eq!(fcurve_display_alpha(&f), 1.0);
        f.flag |= FCURVE_MUTED;
        assert_eq!(fcurve_display_alpha(&f), 0.25);
        f.flag &= !FCURVE_VISIBLE;
        assert!(!fcurve_is_visible(&f));
    }
    #[test]
    fn bounding_range_includes_neighbours() {
        let f = curve();
        assert_eq!(
            get_bounding_bezt_index_range(&f, TimeRange { start: 4.0, end: 16.0 }),
            (0, 2)
        );
        assert_eq!(
            get_bounding_bezt_index_range(&f, TimeRange { start: 11.0, end: 19.0 }),
            (1, 2)
        );
    }
    #[test]
    fn bezier_sampling_endpoints() {
        let f = curve();
        let verts = draw_fcurve_curve_vertices(
            &f,
            TimeRange { start: 0.0, end: 20.0 },
            &FCurveDrawSettings::default(),
            [10.0, 10.0],
        );
        assert_eq!(verts.first().copied(), Some([0.0, 0.0]));
        assert_eq!(verts.last().copied(), Some([20.0, 0.0]));
        assert!(verts.len() > 4);
    }
    #[test]
    fn constant_and_linear_segments() {
        let mut a = key(0.0, 1.0);
        a.interpolation = Interpolation::Constant;
        let b = key(10.0, 3.0);
        let mut out = Vec::new();
        add_bezt_vertices(&a, &b, 4, &mut out);
        assert_eq!(out, [[0.0, 1.0], [10.0, 1.0], [10.0, 3.0]]);
    }
    #[test]
    fn extrapolation_modes() {
        let mut f = curve();
        assert_eq!(extrapolation_point(&f, -5.0), Some([-5.0, 0.0]));
        f.extrapolation = Extrapolation::Linear;
        // First key handle is flat, so linear extrapolation stays at 0.
        assert_eq!(extrapolation_point(&f, -5.0), Some([-5.0, 0.0]));
        assert_eq!(extrapolation_point(&f, 5.0), None);
    }
    #[test]
    fn handles_and_vertices() {
        let mut f = curve();
        f.active_key_index = Some(1);
        f.keys[1].selected = true;
        let settings = FCurveDrawSettings::default();
        assert!(draw_fcurve_handles_check(&f, &settings));
        assert_eq!(draw_fcurve_handle_segments(&f, &settings).len(), 4);
        let verts = draw_fcurve_vertices(&f, &settings);
        assert!(verts.iter().any(|v| v.kind == VertexKind::ActiveKeyframe));
        let no_handles = FCurveDrawSettings { show_handles: false, ..settings };
        assert!(draw_fcurve_handle_segments(&f, &no_handles).is_empty());
    }
    #[test]
    fn cross_and_ghosts() {
        let cross = draw_cross([5.0, 5.0], [1.0, 2.0]);
        assert_eq!(cross[0], ([4.0, 5.0], [6.0, 5.0]));
        assert_eq!(ghost_curve_offsets(TimeRange { start: -10.0, end: 10.0 }, 10.0), [-10.0, 10.0]);
        assert_eq!(shifted_vertices(&[[1.0, 2.0]], 10.0), [[11.0, 2.0]]);
    }
}
