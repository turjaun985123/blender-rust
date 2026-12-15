//! Rust equivalent of the 3D viewport sidebar panels: Transform
//! (median/dimensions editing over mesh, curve, lattice, curves and
//! grease-pencil selections), Vertex Weights, and Curve Data, plus the
//! object-mode pie/toggle operator. UI layout calls become panel/row
//! descriptors; the median, bounds, dimension-scaling and selection
//! status arithmetic is implemented over stand-in element data.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_buttons.cc";
pub const ORIGINAL_LINES: u32 = 3621;
pub const STATUS: &str = "written-partial: UI layout/RNA buttons as descriptors; BMesh/curves/grease-pencil iteration over stand-in element slices";

pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const B_TRANSFORM_PANEL_MEDIAN: i32 = 1008;
pub const B_TRANSFORM_PANEL_OBJECT_DIMS: i32 = 1009;
pub const B_TRANSFORM_PANEL_ELEM_DIMS: i32 = 1010;
pub const OB_MODE_OBJECT: i32 = 0;
pub const OB_MODE_EDIT: i32 = 1;
pub const OB_MODE_POSE: i32 = 1 << 6;
pub const OB_ARMATURE: i32 = 25;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformMedianGeneric { pub location: Vec3 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformMedianMesh {
    pub location: Vec3, pub bv_weight: f32, pub v_crease: f32,
    pub be_weight: f32, pub skin: [f32; 2], pub e_crease: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformMedianCurve {
    pub location: Vec3, pub weight: f32, pub b_weight: f32,
    pub radius: f32, pub tilt: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformMedianLattice { pub location: Vec3, pub weight: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformMedianCurves {
    pub location: Vec3, pub nurbs_weight: f32, pub radius: f32, pub tilt: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransformMedian {
    Generic(TransformMedianGeneric),
    Mesh(TransformMedianMesh),
    Curve(TransformMedianCurve),
    Lattice(TransformMedianLattice),
    Curves(TransformMedianCurves),
}
impl Default for TransformMedian {
    fn default() -> Self { Self::Generic(TransformMedianGeneric::default()) }
}
impl TransformMedian {
    pub fn location(&self) -> Vec3 {
        match self {
            Self::Generic(m) => m.location, Self::Mesh(m) => m.location,
            Self::Curve(m) => m.location, Self::Lattice(m) => m.location,
            Self::Curves(m) => m.location,
        }
    }
    /// Float-array length of the largest variant (mesh), as upstream's
    /// union size in floats.
    pub const ARRAY_LEN: usize = 9;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurvesDataPanelState {
    pub nurbs_knot_mode: i32,
    pub order: i32,
    pub resolution: i32,
    pub cyclic: bool,
    pub fill_opacity: f32,
    pub start_cap: i8,
    pub end_cap: i8,
    pub softness: f32,
    pub u_scale: f32,
    pub aspect_ratio: f32,
    pub stroke_type: i8,
}

/// Original coordinates captured when a dimensions drag begins, so a
/// dimension dragged to zero can still be scaled back up.
#[derive(Clone, Debug, Default)]
pub struct TransformCoordsOrig {
    pub coords: Vec<Vec3>,
    pub dims: Vec3,
    pub pivot: Vec3,
    pub coords_index: usize,
    pub is_stored: bool,
}

pub fn transform_point(m: &Mat4, p: Vec3) -> Vec3 {
    [m[0][0]*p[0] + m[1][0]*p[1] + m[2][0]*p[2] + m[3][0],
     m[0][1]*p[0] + m[1][1]*p[1] + m[2][1]*p[2] + m[3][1],
     m[0][2]*p[0] + m[1][2]*p[1] + m[2][2]*p[2] + m[3][2]]
}

impl TransformCoordsOrig {
    /// First update stores the original; later updates restore from it.
    /// Callers must visit coordinates in the same order every update.
    pub fn apply(&mut self, mat: &Mat4, co: &mut Vec3) {
        if self.is_stored {
            let orig = self.coords[self.coords_index];
            self.coords_index += 1;
            *co = transform_point(mat, orig);
        } else {
            if self.coords_index >= self.coords.len() {
                self.coords.push(*co);
            } else {
                self.coords[self.coords_index] = *co;
            }
            self.coords_index += 1;
            *co = transform_point(mat, *co);
        }
    }
    pub fn begin_update(&mut self) {
        if self.coords_index > 0 { self.is_stored = true; }
        self.coords_index = 0;
    }
}

#[derive(Clone, Debug, Default)]
pub struct TransformProperties {
    pub ob_dims_orig: Vec3,
    pub ob_scale_orig: Vec3,
    pub ob_dims: Vec3,
    pub vertex_weights: Vec<f32>,
    pub modified: CurvesDataPanelState,
    pub current: CurvesDataPanelState,
    pub ve_median: TransformMedian,
    pub median: TransformMedian,
    pub ve_dims: Vec3,
    pub ve_dims_prev: Vec3,
    pub coords_orig: Option<TransformCoordsOrig>,
    pub tag_for_update: bool,
}

/// Lazily create the per-view transform properties storage.
pub fn v3d_transform_props_ensure<'a>(
    storage: &'a mut Option<Box<TransformProperties>>)
    -> &'a mut TransformProperties
{
    storage.get_or_insert_with(|| Box::new(TransformProperties::default()))
}

#[derive(Clone, Copy, Debug)]
pub struct Bounds { pub min: Vec3, pub max: Vec3 }

pub fn median_bounds_init() -> Bounds {
    Bounds { min: [f32::MAX; 3], max: [-f32::MAX; 3] }
}
/// True once a point was added (a flat selection still counts).
pub fn median_bounds_is_set(b: &Bounds) -> bool { b.min[0] <= b.max[0] }

/// Accumulate `co` into the location sum and expand bounds, measuring
/// in the space `matrix` maps into (per-point, so rotated objects do
/// not grow their box).
pub fn median_bounds_add(location: &mut Vec3, bounds: &mut Bounds,
                         matrix: Option<&Mat4>, co: Vec3) {
    for i in 0..3 { location[i] += co[i]; }
    let test = matrix.map_or(co, |m| transform_point(m, co));
    for i in 0..3 {
        bounds.min[i] = bounds.min[i].min(test[i]);
        bounds.max[i] = bounds.max[i].max(test[i]);
    }
}

impl Bounds {
    pub fn size(&self) -> Vec3 {
        if median_bounds_is_set(self) {
            [self.max[0]-self.min[0], self.max[1]-self.min[1],
             self.max[2]-self.min[2]]
        } else { [0.0; 3] }
    }
    pub fn center(&self) -> Vec3 {
        [(self.min[0]+self.max[0])*0.5, (self.min[1]+self.max[1])*0.5,
         (self.min[2]+self.max[2])*0.5]
    }
}

pub fn mat4_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0f32; 4]; 4];
    for c in 0..4 { for row in 0..4 {
        r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
    } }
    r
}
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let a = |r: usize, c: usize| m[c][r];
    let det3 = |x: [[f32;3];3]| x[0][0]*(x[1][1]*x[2][2]-x[1][2]*x[2][1])
        - x[0][1]*(x[1][0]*x[2][2]-x[1][2]*x[2][0])
        + x[0][2]*(x[1][0]*x[2][1]-x[1][1]*x[2][0]);
    let mut cof = [[0.0f32;4];4];
    for r in 0..4 { for c in 0..4 {
        let mut sub = [[0.0f32;3];3]; let mut sr = 0;
        for i in 0..4 { if i == r { continue; } let mut sc = 0;
            for j in 0..4 { if j == c { continue; }
                sub[sr][sc] = a(i, j); sc += 1; } sr += 1; }
        cof[r][c] = if (r + c) % 2 == 0 { det3(sub) } else { -det3(sub) };
    } }
    let det: f32 = (0..4).map(|c| a(0, c) * cof[0][c]).sum();
    if det.abs() < 1e-12 { return None; }
    let mut inv = [[0.0f32;4];4];
    for r in 0..4 { for c in 0..4 { inv[c][r] = cof[c][r] / det; } }
    Some(inv)
}

/// Matrix scaling a selection from `dims_orig` to `dims_new` about the
/// pivot, in measured space, wrapped back to object space. Flat axes
/// keep scale 1 (no finite scale gives them size); a non-invertible
/// measure matrix yields None rather than collapsing the selection.
pub fn median_dims_scale_matrix_calc(
    matrix: Option<&Mat4>, pivot_measured: Vec3,
    dims_orig: Vec3, dims_new: Vec3) -> Option<Mat4>
{
    let mut scale = [1.0f32; 3];
    for axis in 0..3 {
        let s = dims_new[axis] / dims_orig[axis];
        if s.is_finite() { scale[axis] = s; }
    }
    let object_to_measure = matrix.copied().unwrap_or_else(mat4_identity);
    let measure_to_object = mat4_invert(&object_to_measure)?;
    let mut mat = mat4_identity();
    for i in 0..3 {
        mat[i][i] = scale[i];
        mat[3][i] = pivot_measured[i] - scale[i] * pivot_measured[i];
    }
    Some(mat4_mul(&measure_to_object, &mat4_mul(&mat, &object_to_measure)))
}

/// Scale factor for a [0,1]-clamped median edit: 0/1 apply directly, a
/// positive factor scales down, a negative one scales up toward 1.
pub fn compute_scale_factor(ve_median: f32, median: f32) -> f32 {
    if ve_median <= 0.0 { return 0.0; }
    if ve_median >= 1.0 { return 1.0; }
    let median_new = ve_median.clamp(0.0, 1.0);
    let median_orig = (ve_median - median).clamp(0.0, 1.0);
    if median_new <= median_orig {
        if median_orig == 0.0 { 0.0 } else { median_new / median_orig }
    } else {
        -(1.0 - median_new) / (1.0 - median_orig)
    }
}

/// With a single element, copy directly instead of applying the diff.
pub fn apply_raw_diff(val: &mut f32, tot: i32, ve_median: f32, median: f32) {
    *val = if tot == 1 { ve_median } else { *val + median };
}
pub fn apply_raw_diff_v3(val: &mut Vec3, tot: i32, ve: Vec3, median: Vec3) {
    for i in 0..3 {
        val[i] = if tot == 1 { ve[i] } else { val[i] + median[i] };
    }
}
pub fn apply_scale_factor(val: &mut f32, tot: i32, ve_median: f32,
                          median: f32, sca: f32) {
    if tot == 1 || ve_median == median { *val = ve_median; }
    else { *val *= sca; }
}
pub fn apply_scale_factor_clamp(val: &mut f32, tot: i32, ve_median: f32,
                                sca: f32) {
    if tot == 1 {
        *val = ve_median.clamp(0.0, 1.0);
    } else if sca == 0.0 || sca == 1.0 {
        *val = sca;
    } else {
        *val = if sca > 0.0 { *val * sca }
               else { 1.0 + (1.0 - *val) * sca };
        *val = val.clamp(0.0, 1.0);
    }
}

/// Median of selected element locations plus bounds/dims.
#[derive(Clone, Debug)]
pub struct SelectionStatus {
    pub median_location: Vec3,
    pub bounds: Bounds,
    pub total: usize,
}

pub fn selection_status(points: &[Vec3], matrix: Option<&Mat4>)
    -> SelectionStatus
{
    let mut sum = [0.0f32; 3];
    let mut bounds = median_bounds_init();
    for &co in points { median_bounds_add(&mut sum, &mut bounds, matrix, co); }
    let median_location = if points.is_empty() { [0.0; 3] } else {
        let n = points.len() as f32;
        [sum[0]/n, sum[1]/n, sum[2]/n]
    };
    SelectionStatus { median_location, bounds, total: points.len() }
}

/// Move every point by the median delta (single point: set exactly).
pub fn apply_median_location(points: &mut [Vec3], ve_median: Vec3,
                             median_delta: Vec3) {
    let tot = points.len() as i32;
    for p in points.iter_mut() {
        apply_raw_diff_v3(p, tot, ve_median, median_delta);
    }
}

/// A grease-pencil layer with a singular transform contributes nothing.
pub fn grease_pencil_layer_is_skipped(layer_to_object: &Mat4) -> bool {
    mat4_invert(layer_to_object).is_none()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StatusValue<T> { pub value: Option<T>, pub mixed: bool }

impl<T: PartialEq + Copy> StatusValue<T> {
    pub fn add(&mut self, v: T) {
        match self.value {
            None => self.value = Some(v),
            Some(existing) if existing != v => self.mixed = true,
            _ => {}
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CurvesSelectionStatus {
    pub cyclic: StatusValue<bool>,
    pub order: StatusValue<i32>,
    pub resolution: StatusValue<i32>,
    pub knot_mode: StatusValue<i32>,
    pub total_curves: usize,
}

pub fn curves_selection_status(states: &[CurvesDataPanelState])
    -> CurvesSelectionStatus
{
    let mut status = CurvesSelectionStatus {
        total_curves: states.len(), ..Default::default() };
    for s in states {
        status.cyclic.add(s.cyclic);
        status.order.add(s.order);
        status.resolution.add(s.resolution);
        status.knot_mode.add(s.nurbs_knot_mode);
    }
    status
}

/// Curve-data edit handlers: clamp to the property's valid range and
/// report whether anything changed (drives tag-for-update upstream).
pub fn handle_curves_order(state: &mut CurvesDataPanelState, order: i32) -> bool {
    let clamped = order.clamp(2, 6);
    let changed = state.order != clamped;
    state.order = clamped;
    changed
}
pub fn handle_curves_resolution(state: &mut CurvesDataPanelState,
                                resolution: i32) -> bool {
    let clamped = resolution.clamp(1, 64);
    let changed = state.resolution != clamped;
    state.resolution = clamped;
    changed
}
pub fn handle_curves_fill_opacity(state: &mut CurvesDataPanelState,
                                  opacity: f32) -> bool {
    let clamped = opacity.clamp(0.0, 1.0);
    let changed = state.fill_opacity != clamped;
    state.fill_opacity = clamped;
    changed
}
pub fn handle_curves_softness(state: &mut CurvesDataPanelState,
                              softness: f32) -> bool {
    let clamped = softness.max(0.0);
    let changed = state.softness != clamped;
    state.softness = clamped;
    changed
}

/// Object dimensions from bound-box size times object scale.
pub fn object_dimensions(bb_size: Vec3, scale: Vec3) -> Vec3 {
    [bb_size[0]*scale[0].abs(), bb_size[1]*scale[1].abs(),
     bb_size[2]*scale[2].abs()]
}

/// Setting dimensions rescales the object; zero-size axes are left.
pub fn object_dimensions_set(bb_size: Vec3, dims: Vec3, scale: &mut Vec3) {
    for i in 0..3 {
        if bb_size[i] != 0.0 {
            let sign = if scale[i] < 0.0 { -1.0 } else { 1.0 };
            scale[i] = sign * dims[i] / bb_size[i];
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PanelDesc {
    pub idname: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub poll: &'static str,
    pub draw: &'static str,
}

pub const PANELS: &[PanelDesc] = &[
    PanelDesc { idname: "VIEW3D_PT_transform", label: "Transform",
        category: "Item", poll: "view3d_panel_transform_poll",
        draw: "view3d_panel_transform" },
    PanelDesc { idname: "VIEW3D_PT_vgroup", label: "Vertex Weights",
        category: "Item", poll: "view3d_panel_vgroup_poll",
        draw: "view3d_panel_vgroup" },
    PanelDesc { idname: "VIEW3D_PT_curves", label: "Curve Data",
        category: "Item", poll: "view3d_panel_curve_data_poll",
        draw: "view3d_panel_curve_data" },
];

/// Operators the Vertex Weights panel invokes.
pub const VGROUP_OPERATORS: &[&str] = &[
    "OBJECT_OT_vertex_weight_set_active",
    "OBJECT_OT_vertex_weight_paste",
    "OBJECT_OT_vertex_weight_delete",
    "OBJECT_OT_vertex_weight_normalize_active_vertex",
    "OBJECT_OT_vertex_weight_copy",
];

pub fn panel_transform_poll(has_active_object: bool) -> bool {
    has_active_object
}
pub fn panel_vgroup_poll(edit_mesh: bool, has_active_vertex: bool) -> bool {
    edit_mesh && has_active_vertex
}
pub fn panel_curve_data_poll(edit_curves: bool, edit_grease_pencil: bool)
    -> bool
{
    edit_curves || edit_grease_pencil
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDesc {
    pub name: &'static str,
    pub idname: &'static str,
    pub exec: &'static str,
    pub poll: &'static str,
    pub flag: u32,
}

pub const OPERATORS: &[OperatorDesc] = &[OperatorDesc {
    name: "Object Mode Menu",
    idname: "VIEW3D_OT_object_mode_pie_or_toggle",
    exec: "view3d_object_mode_menu_exec",
    poll: "ED_operator_view3d_active",
    flag: 0,
}];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Cancelled, Finished }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeMenuAction {
    WarnNoActiveObject,
    SetMode(i32),
    InvokePie(&'static str),
}

/// Armature outside edit mode toggles object/pose directly; anything
/// else opens the mode pie. Always cancelled (pie/toggle is the act).
pub fn object_mode_menu_exec(active: Option<(i32, i32)>)
    -> (OperatorStatus, ModeMenuAction)
{
    let Some((mode, ob_type)) = active else {
        return (OperatorStatus::Cancelled, ModeMenuAction::WarnNoActiveObject);
    };
    if mode & OB_MODE_EDIT == 0 && ob_type == OB_ARMATURE {
        let next = if mode == OB_MODE_OBJECT { OB_MODE_POSE }
                   else { OB_MODE_OBJECT };
        return (OperatorStatus::Cancelled, ModeMenuAction::SetMode(next));
    }
    (OperatorStatus::Cancelled,
     ModeMenuAction::InvokePie("VIEW3D_MT_object_mode_pie"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_and_median() {
        let pts = [[0.0,0.0,0.0],[2.0,4.0,6.0]];
        let st = selection_status(&pts, None);
        assert_eq!(st.median_location, [1.0,2.0,3.0]);
        assert_eq!(st.bounds.size(), [2.0,4.0,6.0]);
        assert!(median_bounds_is_set(&st.bounds));
        assert!(!median_bounds_is_set(&median_bounds_init()));
    }
    #[test]
    fn scale_factor_cases() {
        assert_eq!(compute_scale_factor(0.0, 0.0), 0.0);
        assert_eq!(compute_scale_factor(1.0, 0.0), 1.0);
        // Median halved from 0.8 to 0.4: scale down by 0.5.
        assert!((compute_scale_factor(0.4, -0.4) - 0.5).abs() < 1e-6);
        let mut v = 0.5;
        apply_scale_factor_clamp(&mut v, 4, 0.4, 0.5);
        assert!((v - 0.25).abs() < 1e-6);
    }
    #[test]
    fn dims_matrix_scales_about_pivot() {
        let m = median_dims_scale_matrix_calc(
            None, [1.0,0.0,0.0], [2.0,2.0,2.0], [4.0,2.0,0.0]).unwrap();
        assert_eq!(transform_point(&m, [0.0,0.0,0.0]), [-1.0,0.0,0.0]);
        assert_eq!(transform_point(&m, [2.0,0.0,0.0]), [3.0,0.0,0.0]);
        // Flat axis cannot gain size.
        let m2 = median_dims_scale_matrix_calc(
            None, [0.0;3], [0.0,1.0,1.0], [5.0,1.0,1.0]).unwrap();
        assert_eq!(m2[0][0], 1.0);
    }
    #[test]
    fn coords_orig_roundtrip() {
        let mut orig = TransformCoordsOrig::default();
        let mut co = [2.0, 0.0, 0.0];
        let mut zero = mat4_identity(); zero[0][0] = 0.0;
        orig.apply(&zero, &mut co);
        assert_eq!(co[0], 0.0);
        orig.begin_update();
        let mut co2 = co;
        orig.apply(&mat4_identity(), &mut co2);
        assert_eq!(co2[0], 2.0); // restored from stored original
    }
    #[test]
    fn mode_menu_and_panels() {
        assert_eq!(object_mode_menu_exec(None).1,
                   ModeMenuAction::WarnNoActiveObject);
        assert_eq!(object_mode_menu_exec(Some((0, OB_ARMATURE))).1,
                   ModeMenuAction::SetMode(OB_MODE_POSE));
        assert!(matches!(object_mode_menu_exec(Some((0, 1))).1,
                         ModeMenuAction::InvokePie(_)));
        assert_eq!(PANELS.len(), 3);
        assert_eq!(OPERATORS[0].idname, "VIEW3D_OT_object_mode_pie_or_toggle");
    }
    #[test]
    fn curves_status_mixed() {
        let a = CurvesDataPanelState { order: 3, cyclic: true,
                                       ..Default::default() };
        let b = CurvesDataPanelState { order: 4, cyclic: true,
                                       ..Default::default() };
        let st = curves_selection_status(&[a, b]);
        assert!(st.order.mixed);
        assert!(!st.cyclic.mixed);
    }
}
