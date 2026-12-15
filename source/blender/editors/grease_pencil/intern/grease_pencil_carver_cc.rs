//! Grease Pencil stroke carver: a lasso gesture whose smoothed path
//! becomes a cyclic clipping curve; a Difference curve-boolean cuts
//! every editable drawing (active layer only, or all editable
//! layers, per brush settings). Gesture/brush/depsgraph execution is
//! recorded as actions; lasso smoothing, clipping-curve assembly,
//! poly-conversion selection, boolean parameters and layer routing
//! are real over stand-ins.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/grease_pencil/intern/grease_pencil_carver.cc";
pub const ORIGINAL_LINES: u32 = 365;
pub const STATUS: &str = "written";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const GP_BRUSH_ERASER_KEEP_CAPS: u32 = 1 << 0;
pub const GP_BRUSH_ACTIVE_LAYER_ONLY: u32 = 1 << 1;
/// Lasso smoothing parameters used before carving.
pub const SMOOTH_ITERATIONS: usize = 4;
pub const SMOOTH_FACTOR: f32 = 0.8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub invoke: &'static str,
    pub modal: &'static str,
    pub exec: &'static str,
    pub poll: &'static str,
    pub cancel: &'static str,
    pub properties: &'static str,
}

pub const OPERATOR: OperatorDef = OperatorDef {
    name: "Grease Pencil Carver",
    idname: "GREASE_PENCIL_OT_stroke_carver",
    description: "Cuts stroke point in the intersect lasso",
    flag: OPTYPE_UNDO | OPTYPE_REGISTER,
    invoke: "WM_gesture_lasso_invoke",
    modal: "WM_gesture_lasso_modal",
    exec: "grease_pencil_stroke_carver_exec",
    poll: "grease_pencil_painting_poll",
    cancel: "WM_gesture_lasso_cancel",
    properties: "WM_operator_properties_gesture_lasso",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorStatus {
    Finished,
    Cancelled,
    PassThrough,
}

/// Cyclic 1D smoothing of the lasso path (stand-in for the Gaussian
/// blur with wrap-around): each pass blends a point toward the
/// average of its cyclic neighbours by `factor`.
pub fn smooth_lasso(coords: &[[f32; 2]], iterations: usize, factor: f32) -> Vec<[f32; 2]> {
    let mut current = coords.to_vec();
    if current.len() < 3 {
        return current;
    }
    for _ in 0..iterations {
        let prev = current.clone();
        let n = prev.len();
        for i in 0..n {
            let a = prev[(i + n - 1) % n];
            let b = prev[(i + 1) % n];
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            current[i] = [
                prev[i][0] + (mid[0] - prev[i][0]) * factor * 0.5,
                prev[i][1] + (mid[1] - prev[i][1]) * factor * 0.5,
            ];
        }
    }
    current
}

/// Curve plane from a normal and a point on the curve:
/// `(normal, -dot(point, normal))`.
pub fn curve_plane(normal: [f32; 3], point: [f32; 3]) -> [f32; 4] {
    [
        normal[0],
        normal[1],
        normal[2],
        -(point[0] * normal[0] + point[1] * normal[1] + point[2] * normal[2]),
    ]
}

/// Next free fill id: one past the maximum in use (0 when none).
pub fn next_available_fill_id(fill_ids: &[i32]) -> i32 {
    fill_ids.iter().max().map(|max| max + 1).unwrap_or(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveType {
    Poly,
    Bezier,
    CatmullRom,
    Nurbs,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bbox2 {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl Bbox2 {
    pub fn intersects(&self, other: &Bbox2) -> bool {
        self.min[0] <= other.max[0]
            && other.min[0] <= self.max[0]
            && self.min[1] <= other.max[1]
            && other.min[1] <= self.max[1]
    }
    pub fn from_points(points: &[[f32; 2]]) -> Option<Self> {
        let first = *points.first()?;
        let mut bbox = Self { min: first, max: first };
        for point in &points[1..] {
            bbox.min = [bbox.min[0].min(point[0]), bbox.min[1].min(point[1])];
            bbox.max = [bbox.max[0].max(point[0]), bbox.max[1].max(point[1])];
        }
        Some(bbox)
    }
}

/// Which non-poly curves must be resampled to poly before the boolean:
/// those whose screen-space bbox intersects the clipping curve's bbox
/// (the last curve), expanded to whole fills by the caller.
pub fn curves_to_convert_to_poly(
    curve_types: &[CurveType],
    bboxes: &[Bbox2],
    clipping_bbox: &Bbox2,
) -> Vec<usize> {
    curve_types
        .iter()
        .enumerate()
        .filter(|(i, ty)| **ty != CurveType::Poly && bboxes[*i].intersects(clipping_bbox))
        .map(|(i, _)| i)
        .collect()
}

/// Boolean parameters the carver always uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarverBooleanParams {
    pub operation: &'static str,
    pub keep_caps: bool,
    pub skip_clipping_attributes: bool,
    pub separate_islands: bool,
}

pub fn boolean_params(keep_caps: bool) -> CarverBooleanParams {
    CarverBooleanParams {
        operation: "Difference",
        keep_caps,
        skip_clipping_attributes: true,
        separate_islands: true,
    }
}

/// Assembled boolean input: source curves plus one cyclic poly
/// clipping curve appended at the end with a fresh fill id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClippingInput {
    pub total_points: usize,
    pub total_curves: usize,
    pub clipping_points: (usize, usize),
    pub clipping_curve: usize,
    pub clipping_fill_id: i32,
    pub clipping_cyclic: bool,
    pub clipping_curve_type: CurveType,
}

pub fn assemble_clipping_input(
    src_points: usize,
    src_curves: usize,
    lasso_points: usize,
    existing_fill_ids: &[i32],
) -> ClippingInput {
    ClippingInput {
        total_points: src_points + lasso_points,
        total_curves: src_curves + 1,
        clipping_points: (src_points, src_points + lasso_points),
        clipping_curve: src_curves,
        clipping_fill_id: next_available_fill_id(existing_fill_ids),
        clipping_cyclic: true,
        clipping_curve_type: CurveType::Poly,
    }
}

/// Texture matrices kept for changed curves only, in destination
/// order via the dst-to-src curve mapping.
pub fn changed_texture_matrices<T: Copy>(
    src_matrices: &[T],
    unchanged: &[bool],
    dst_to_src: &[usize],
) -> Vec<T> {
    dst_to_src
        .iter()
        .enumerate()
        .filter(|(dst, _)| !unchanged.get(*dst).copied().unwrap_or(false))
        .filter_map(|(_, src)| src_matrices.get(*src).copied())
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    InitBrushGpencilSettings,
    EnsureActiveKeyframe { layer: usize },
    CarveDrawing { layer: usize },
    ReportWarning(&'static str),
    TagDepsgraphGeometry,
    Notify { category: &'static str },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerState {
    pub editable: bool,
    pub is_active: bool,
    pub drawings: usize,
}

/// Exec routing over stand-ins. Empty lasso passes through; missing
/// brush settings are initialised; active-layer-only requires an
/// editable active layer; otherwise every editable layer gets a
/// keyframe ensured and its drawings carved. Changed/converted flags
/// drive the warning, tag and notifiers exactly as upstream.
pub fn exec_plan(
    lasso_points: usize,
    brush_has_gpencil_settings: bool,
    brush_flag: u32,
    layers: &[LayerState],
    inserted_keyframe: bool,
    converted: bool,
) -> (OperatorStatus, Vec<Action>) {
    if lasso_points == 0 {
        return (OperatorStatus::PassThrough, Vec::new());
    }
    let mut actions = Vec::new();
    if !brush_has_gpencil_settings {
        actions.push(Action::InitBrushGpencilSettings);
    }
    let active_layer_only = brush_flag & GP_BRUSH_ACTIVE_LAYER_ONLY != 0;
    let mut changed = false;
    if active_layer_only {
        let Some((index, layer)) = layers.iter().enumerate().find(|(_, l)| l.is_active) else {
            return (OperatorStatus::Cancelled, actions);
        };
        if !layer.editable {
            return (OperatorStatus::Cancelled, actions);
        }
        actions.push(Action::EnsureActiveKeyframe { layer: index });
        for _ in 0..layer.drawings {
            actions.push(Action::CarveDrawing { layer: index });
            changed = true;
        }
    } else {
        for (index, layer) in layers.iter().enumerate() {
            if layer.editable {
                actions.push(Action::EnsureActiveKeyframe { layer: index });
            }
        }
        for (index, layer) in layers.iter().enumerate() {
            if layer.editable {
                for _ in 0..layer.drawings {
                    actions.push(Action::CarveDrawing { layer: index });
                    changed = true;
                }
            }
        }
    }
    if converted {
        actions.push(Action::ReportWarning("Some curves were converted to Poly"));
    }
    if changed {
        actions.push(Action::TagDepsgraphGeometry);
        actions.push(Action::Notify { category: "NC_GEOM | ND_DATA" });
        if inserted_keyframe {
            actions.push(Action::Notify {
                category: "NC_GPENCIL | ND_DATA | NA_EDITED",
            });
        }
    }
    (OperatorStatus::Finished, actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lasso_and_clipping() {
        let square = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let smoothed = smooth_lasso(&square, SMOOTH_ITERATIONS, SMOOTH_FACTOR);
        assert_eq!(smoothed.len(), 4);
        // Corners pull inward but stay in the square.
        assert!(smoothed.iter().all(|p| p[0] >= 0.0 && p[0] <= 10.0));
        assert_eq!(smooth_lasso(&square[..2], 4, 0.8).len(), 2);
        assert_eq!(curve_plane([0.0, 0.0, 1.0], [1.0, 2.0, 3.0]), [0.0, 0.0, 1.0, -3.0]);
        assert_eq!(next_available_fill_id(&[0, 2, 1]), 3);
        assert_eq!(next_available_fill_id(&[]), 0);
        let input = assemble_clipping_input(100, 5, 20, &[0, 1]);
        assert_eq!(input.total_points, 120);
        assert_eq!(input.clipping_curve, 5);
        assert_eq!(input.clipping_fill_id, 2);
        assert!(input.clipping_cyclic);
        assert_eq!(boolean_params(true).operation, "Difference");
        assert!(boolean_params(true).keep_caps);
    }

    #[test]
    fn poly_conversion_selection() {
        let clip = Bbox2 { min: [0.0, 0.0], max: [10.0, 10.0] };
        let types = [CurveType::Bezier, CurveType::Poly, CurveType::Nurbs];
        let boxes = [
            Bbox2 { min: [5.0, 5.0], max: [15.0, 15.0] },
            Bbox2 { min: [5.0, 5.0], max: [15.0, 15.0] },
            Bbox2 { min: [50.0, 50.0], max: [60.0, 60.0] },
        ];
        assert_eq!(curves_to_convert_to_poly(&types, &boxes, &clip), vec![0]);
        assert_eq!(
            changed_texture_matrices(&[10, 20, 30], &[true, false, false], &[0, 1, 2]),
            vec![20, 30]
        );
    }

    #[test]
    fn exec_routing() {
        let layers = [
            LayerState { editable: true, is_active: true, drawings: 1 },
            LayerState { editable: false, is_active: false, drawings: 2 },
            LayerState { editable: true, is_active: false, drawings: 1 },
        ];
        assert_eq!(exec_plan(0, true, 0, &layers, false, false).0, OperatorStatus::PassThrough);
        let (status, actions) = exec_plan(8, false, GP_BRUSH_ACTIVE_LAYER_ONLY, &layers, true, true);
        assert_eq!(status, OperatorStatus::Finished);
        assert_eq!(actions[0], Action::InitBrushGpencilSettings);
        assert!(actions.contains(&Action::ReportWarning("Some curves were converted to Poly")));
        assert!(actions.contains(&Action::Notify {
            category: "NC_GPENCIL | ND_DATA | NA_EDITED"
        }));
        let (_, actions) = exec_plan(8, true, 0, &layers, false, false);
        assert_eq!(
            actions.iter().filter(|a| matches!(a, Action::CarveDrawing { .. })).count(),
            2
        );
        let locked_active = [LayerState { editable: false, is_active: true, drawings: 1 }];
        assert_eq!(
            exec_plan(8, true, GP_BRUSH_ACTIVE_LAYER_ONLY, &locked_active, false, false).0,
            OperatorStatus::Cancelled
        );
    }
}
