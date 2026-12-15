// Trim gestures: extrude the gesture shape and boolean it with the mesh.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_trim.cc";
pub const ORIGINAL_LINES: u32 = 1013;
pub const STATUS: &str = "written-partial: boolean solver, view projection, gesture framework, face-set assignment";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpStatus { #[default] Finished, Cancelled }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PbvhType { #[default] Mesh, Grids, BMesh }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShapeType { #[default] Lasso, Box, Line, Polyline }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum OperationType { Intersect = 0, #[default] Difference = 1, Union = 2, Join = 3 }
/// Intersect is not exposed in the UI (breaks with symmetry).
pub const OPERATION_TYPES: &[(i32, &str, &str, &str)] = &[
    (1,"DIFFERENCE","Difference","Use a difference boolean operation"),
    (2,"UNION","Union","Use a union boolean operation"),
    (3,"JOIN","Join","Join the new mesh as separate geometry, without performing any boolean operation")];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum OrientationType { #[default] View = 0, Surface = 1 }
pub const ORIENTATION_TYPES: &[(i32, &str, &str, &str)] = &[
    (0,"VIEW","View","Use the view to orientate the trimming shape"),
    (1,"SURFACE","Surface","Use the surface normal to orientate the trimming shape")];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ExtrudeMode { Project = 0, #[default] Fixed = 1 }
pub const EXTRUDE_MODES: &[(i32, &str, &str, &str)] = &[
    (0,"PROJECT","Project","Align trim geometry with the perspective of the current view for a tapered shape"),
    (1,"FIXED","Fixed","Align trim geometry orthogonally for a shape with 90 degree angles")];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BooleanSolver { Exact, Float, #[default] Manifold }
pub const SOLVER_ITEMS: &[(BooleanSolver, &str, &str, &str)] = &[
    (BooleanSolver::Exact,"EXACT","Exact","Slower solver with the best results for coplanar faces"),
    (BooleanSolver::Float,"FLOAT","Float","Simple solver with good performance, without support for overlapping geometry"),
    (BooleanSolver::Manifold,"MANIFOLD","Manifold","Fastest solver that works only on manifold meshes but gives better results")];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrimProps { pub location: [i32; 2], pub trim_mode: OperationType,
    pub use_cursor_depth: bool, pub trim_orientation: OrientationType,
    pub trim_extrude_mode: ExtrudeMode, pub trim_solver: BooleanSolver }
impl Default for TrimProps {
    fn default() -> Self { Self { location: [0,0], trim_mode: OperationType::Difference,
        use_cursor_depth: false, trim_orientation: OrientationType::View,
        trim_extrude_mode: ExtrudeMode::Fixed, trim_solver: BooleanSolver::Manifold } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrimMesh { pub positions: Vec<[f32;3]>, pub true_positions: Vec<[f32;3]>,
    pub faces: Vec<[usize;3]> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrimOperation { pub mesh: Option<TrimMesh>, pub use_cursor_depth: bool,
    pub initial_hit: bool, pub initial_location: [f32;3], pub initial_normal: [f32;3],
    pub mode: OperationType, pub solver_mode: BooleanSolver,
    pub orientation: OrientationType, pub extrude_mode: ExtrudeMode,
    pub reports: Vec<String> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub depends_on_cursor: bool,
    pub poll: &'static str, pub modal: &'static str,
    pub gesture_properties: &'static str, pub shape: ShapeType }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SCULPT_OT_trim_lasso_gesture", name: "Trim Lasso Gesture",
        description: "Execute a boolean operation on the mesh and a shape defined by the cursor",
        register: true, depends_on_cursor: true, poll: "sculpt_mode_poll_view3d",
        modal: "WM_gesture_lasso_modal", gesture_properties: "gesture_lasso",
        shape: ShapeType::Lasso },
    OperatorDef { idname: "SCULPT_OT_trim_box_gesture", name: "Trim Box Gesture",
        description: "Execute a boolean operation on the mesh and a rectangle defined by the cursor",
        register: true, depends_on_cursor: false, poll: "sculpt_mode_poll_view3d",
        modal: "WM_gesture_box_modal", gesture_properties: "border",
        shape: ShapeType::Box },
    OperatorDef { idname: "SCULPT_OT_trim_line_gesture", name: "Trim Line Gesture",
        description: "Remove a portion of the mesh on one side of a line",
        register: true, depends_on_cursor: false, poll: "sculpt_mode_poll_view3d",
        modal: "WM_gesture_straightline_oneshot_modal",
        gesture_properties: "gesture_straightline", shape: ShapeType::Line },
    OperatorDef { idname: "SCULPT_OT_trim_polyline_gesture", name: "Trim Polyline Gesture",
        description: "Execute a boolean operation on the mesh and a polygonal shape defined by the cursor",
        register: true, depends_on_cursor: false, poll: "sculpt_mode_poll_view3d",
        modal: "WM_gesture_polyline_modal", gesture_properties: "gesture_polyline",
        shape: ShapeType::Polyline },
];
pub fn operator_properties() -> &'static [&'static str] {
    &["location", "trim_mode", "use_cursor_depth", "trim_orientation",
      "trim_extrude_mode", "trim_solver"]
}
fn normalize(v: [f32;3]) -> [f32;3] {
    let l = (v[0]*v[0] + v[1]*v[1] + v[2]*v[2]).sqrt();
    if l > 0.0 { [v[0]/l, v[1]/l, v[2]/l] } else { [0.0;3] }
}
/// Face normals of the generated trim mesh (recalc-face-normals plan).
pub fn update_normals(mesh: &TrimMesh) -> Vec<[f32;3]> {
    mesh.faces.iter().map(|f| {
        let (a, b, c) = (mesh.positions[f[0]], mesh.positions[f[1]], mesh.positions[f[2]]);
        let u = [b[0]-a[0], b[1]-a[1], b[2]-a[2]];
        let v = [c[0]-a[0], c[1]-a[1], c[2]-a[2]];
        normalize([u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]])
    }).collect()
}
pub fn get_origin_and_normal(op: &TrimOperation, world_space_view_normal: [f32;3],
                             object_to_world: impl Fn([f32;3]) -> [f32;3],
                             normal_to_world: impl Fn([f32;3]) -> [f32;3])
                             -> ([f32;3], [f32;3]) {
    let origin = object_to_world(op.initial_location);
    let normal = match op.orientation {
        OrientationType::View => {
            let n = world_space_view_normal;
            [-n[0], -n[1], -n[2]]
        }
        OrientationType::Surface => normal_to_world(op.initial_normal),
    };
    (origin, normal)
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plane { pub normal: [f32;3], pub distance: f32 }
impl Plane {
    pub fn from_point_normal(point: [f32;3], normal: [f32;3]) -> Self {
        let n = normalize(normal);
        Self { normal: n, distance: -(n[0]*point[0] + n[1]*point[1] + n[2]*point[2]) }
    }
    pub fn signed_distance(&self, p: [f32;3]) -> f32 {
        self.normal[0]*p[0] + self.normal[1]*p[1] + self.normal[2]*p[2] + self.distance
    }
}
/// Depth range of the mesh along the shape plane; cursor depth centers the
/// shape on the hit (or mid-depth) with the brush radius as half-depth.
pub fn calculate_depth(op: &TrimOperation, world_positions: &[[f32;3]],
    shape_plane: Plane, cursor_radius: f32, object_space_radius: f32) -> (f32, f32) {
    let mut depth_front = f32::MAX;
    let mut depth_back = f32::MIN;
    for p in world_positions {
        let d = shape_plane.signed_distance(*p);
        depth_front = depth_front.min(d);
        depth_back = depth_back.max(d);
    }
    if op.use_cursor_depth {
        let mid = match op.orientation {
            OrientationType::View => if op.initial_hit {
                shape_plane.signed_distance(op.initial_location)
            } else { (depth_back + depth_front) * 0.5 },
            OrientationType::Surface => if op.initial_hit { 0.0 }
                else { (depth_back + depth_front) * 0.5 },
        };
        let depth_radius = if op.initial_hit { cursor_radius }
                           else { object_space_radius };
        depth_front = mid - depth_radius;
        depth_back = mid + depth_radius;
    }
    (depth_front, depth_back)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
pub fn paint_convert_bb_to_rect(bb_min: [f32;3], bb_max: [f32;3],
    project: impl Fn([f32;3]) -> [f32;2]) -> Option<RectI> {
    if bb_min[0] > bb_max[0] || bb_min[1] > bb_max[1] || bb_min[2] > bb_max[2] {
        return None;
    }
    let mut rect = RectI { xmin: i32::MAX, xmax: i32::MIN,
                           ymin: i32::MAX, ymax: i32::MIN };
    for i in 0..2 { for j in 0..2 { for k in 0..2 {
        let corner = [if i == 1 { bb_min[0] } else { bb_max[0] },
                      if j == 1 { bb_min[1] } else { bb_max[1] },
                      if k == 1 { bb_min[2] } else { bb_max[2] }];
        let proj = project(corner);
        rect.xmin = rect.xmin.min(proj[0] as i32);
        rect.xmax = rect.xmax.max(proj[0] as i32);
        rect.ymin = rect.ymin.min(proj[1] as i32);
        rect.ymax = rect.ymax.max(proj[1] as i32);
    } } }
    if rect.xmin < rect.xmax && rect.ymin < rect.ymax { Some(rect) } else { None }
}
pub fn calc_expand_factor(rect: RectI) -> f32 {
    let dx = (rect.xmax - rect.xmin) as f32;
    let dy = (rect.ymax - rect.ymin) as f32;
    (dx*dx + dy*dy).sqrt() * 2.0
}
pub fn gesture_to_screen_points(shape: ShapeType, points: &[[f32;2]],
    expand_factor: f32, use_side_planes: bool, flip: bool) -> Vec<[f32;2]> {
    if shape != ShapeType::Line || points.len() < 2 { return points.to_vec(); }
    let (mut start, mut end) = (points[0], points[1]);
    let dir_raw = [end[0]-start[0], end[1]-start[1]];
    let l = (dir_raw[0]*dir_raw[0] + dir_raw[1]*dir_raw[1]).sqrt();
    let dir = if l > 0.0 { [dir_raw[0]/l, dir_raw[1]/l] } else { [0.0;2] };
    if !use_side_planes {
        end = [end[0] + dir[0]*expand_factor, end[1] + dir[1]*expand_factor];
        start = [start[0] - dir[0]*expand_factor, start[1] - dir[1]*expand_factor];
    }
    let mut perp = [dir[1], -dir[0]];
    if flip { perp = [-perp[0], -perp[1]]; }
    vec![start, end,
         [end[0] + perp[0]*expand_factor, end[1] + perp[1]*expand_factor],
         [start[0] + perp[0]*expand_factor, start[1] + perp[1]*expand_factor]]
}
/// Fan triangulation of the (assumed convex/star) gesture polygon.
pub fn polyfill(screen_points: &[[f32;2]]) -> Vec<[usize;3]> {
    if screen_points.len() < 3 { return Vec::new(); }
    (1..screen_points.len() - 1).map(|i| [0, i, i + 1]).collect()
}
/// Build the extruded trim solid: front ring, back ring, lateral quads.
/// `unproject` maps a screen point at a depth along the shape normal to
/// world space; positions are then stored in object space via `to_object`.
pub fn generate_geometry(op: &TrimOperation, screen_points: &[[f32;2]],
    shape_origin: [f32;3], shape_normal: [f32;3], depth_front: f32,
    depth_back: f32, unproject: impl Fn([f32;2], f32) -> [f32;3],
    to_object: impl Fn([f32;3]) -> [f32;3]) -> TrimMesh {
    let n = screen_points.len();
    let (mut front, mut back) = (depth_front, depth_back);
    if !op.use_cursor_depth {
        let pad = (back - front) * 0.01 + 0.001;
        front -= pad;
        back += pad;
    }
    let mut positions = Vec::with_capacity(n * 2);
    for p in screen_points {
        let mut point = unproject(*p, front);
        if op.extrude_mode == ExtrudeMode::Fixed {
            for a in 0..3 { point[a] += shape_normal[a] * front; }
        }
        positions.push(point);
    }
    let plane = Plane::from_point_normal(shape_origin, shape_normal);
    for (i, p) in screen_points.iter().enumerate() {
        let point = if op.extrude_mode == ExtrudeMode::Project {
            unproject(*p, back)
        } else {
            let mut point = positions[i];
            let dist = plane.signed_distance(point);
            for a in 0..3 { point[a] += shape_normal[a] * (back - dist); }
            point
        };
        positions.push(point);
    }
    let object_positions: Vec<[f32;3]> = positions.iter().map(|p| to_object(*p)).collect();
    let tris = polyfill(screen_points);
    let mut faces = Vec::with_capacity(2 * (n.saturating_sub(2)) + 2 * n);
    for t in &tris { faces.push(*t); }
    for t in &tris { faces.push([t[0]+n, t[1]+n, t[2]+n]); }
    for i in 0..n {
        let next = if i + 1 >= n { 0 } else { i + 1 };
        faces.push([next + n, next, i]);
        faces.push([i, i + n, next + n]);
    }
    TrimMesh { true_positions: object_positions.clone(),
               positions: object_positions, faces }
}
pub fn gesture_begin(op: &mut TrimOperation, kind: PbvhType, mesh: TrimMesh) -> bool {
    if kind != PbvhType::Mesh { return false; }
    op.mesh = Some(mesh);
    true
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BooleanError { #[default] None, NonManifold, ResultTooBig,
    SolverNotAvailable, Unknown }
pub fn boolean_error_report(error: BooleanError) -> Option<&'static str> {
    match error {
        BooleanError::None => None,
        BooleanError::NonManifold => Some("Solver requires a manifold mesh"),
        BooleanError::ResultTooBig => Some("Boolean result is too big for solver to handle"),
        BooleanError::SolverNotAvailable =>
            Some("Boolean solver not available (compiled without it)"),
        BooleanError::Unknown => Some("Unknown boolean error"),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanPlan { Intersect, Difference, Union, Join }
pub fn apply_trim_plan(mode: OperationType) -> BooleanPlan {
    match mode {
        OperationType::Intersect => BooleanPlan::Intersect,
        OperationType::Difference => BooleanPlan::Difference,
        OperationType::Union => BooleanPlan::Union,
        OperationType::Join => BooleanPlan::Join,
    }
}
/// Boolean parameters fixed upstream: no self intersections, not watertight,
/// no nested components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BooleanParams { pub no_self_intersections: bool, pub watertight: bool,
    pub no_nested_components: bool }
pub const BOOLEAN_PARAMS: BooleanParams = BooleanParams {
    no_self_intersections: true, watertight: false, no_nested_components: true };
pub fn apply_join_operation(sculpt_verts: usize, trim_verts: usize) -> usize {
    sculpt_verts + trim_verts
}
pub fn symmetry_flip(pos: [f32;3], symm_pass: [bool;3]) -> [f32;3] {
    [if symm_pass[0] { -pos[0] } else { pos[0] },
     if symm_pass[1] { -pos[1] } else { pos[1] },
     if symm_pass[2] { -pos[2] } else { pos[2] }]
}
pub fn gesture_apply_for_symmetry_pass(op: &mut TrimOperation, symm_pass: [bool;3])
                                       -> BooleanPlan {
    if let Some(mesh) = &mut op.mesh {
        for (i, p) in mesh.positions.iter_mut().enumerate() {
            *p = symmetry_flip(mesh.true_positions[i], symm_pass);
        }
    }
    apply_trim_plan(op.mode)
}
pub fn free_geometry(op: &mut TrimOperation) { op.mesh = None; }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GestureEndPlan { pub assign_new_face_set: bool, pub free_pbvh: bool,
    pub batch_dirty_all: bool, pub geometry_tagged: bool }
pub fn gesture_end(op: &mut TrimOperation) -> GestureEndPlan {
    free_geometry(op);
    GestureEndPlan { assign_new_face_set: true, free_pbvh: true,
                     batch_dirty_all: true, geometry_tagged: true }
}
pub fn init_operation(op: &mut TrimOperation, props: &TrimProps, shape: ShapeType) {
    op.mode = props.trim_mode;
    op.use_cursor_depth = props.use_cursor_depth;
    op.orientation = props.trim_orientation;
    op.extrude_mode = props.trim_extrude_mode;
    op.solver_mode = props.trim_solver;
    if !op.initial_hit { op.orientation = OrientationType::View; }
    if shape == ShapeType::Line {
        // Line gestures only support Difference, no extrusion choice.
        op.mode = OperationType::Difference;
    }
}
pub fn can_invoke(visible: bool) -> bool { visible }
pub fn report_invalid_mode(kind: PbvhType) -> Option<&'static str> {
    match kind {
        PbvhType::BMesh => Some("Not supported in dynamic topology mode"),
        PbvhType::Grids => Some("Not supported in multi-resolution mode"),
        PbvhType::Mesh => None,
    }
}
pub fn can_exec(kind: PbvhType, faces_num: usize) -> Result<(), Option<&'static str>> {
    if kind != PbvhType::Mesh { return Err(report_invalid_mode(kind)); }
    if faces_num == 0 { return Err(None); }
    Ok(())
}
pub fn initialize_cursor_info(op: &mut TrimOperation,
    cursor: Option<([f32;3], [f32;3])>) {
    op.initial_hit = cursor.is_some();
    if let Some((location, normal)) = cursor {
        op.initial_location = location;
        op.initial_normal = normal;
    }
}
pub fn gesture_exec(shape: ShapeType, kind: PbvhType, faces_num: usize,
    has_gesture_data: bool, props: &TrimProps,
    cursor: Option<([f32;3], [f32;3])>) -> (OpStatus, Option<TrimOperation>) {
    if can_exec(kind, faces_num).is_err() || !has_gesture_data {
        return (OpStatus::Cancelled, None);
    }
    let mut op = TrimOperation::default();
    initialize_cursor_info(&mut op, cursor);
    init_operation(&mut op, props, shape);
    (OpStatus::Finished, Some(op))
}
pub fn gesture_invoke(visible: bool, props: &mut TrimProps, mval: [i32;2]) -> OpStatus {
    if !can_invoke(visible) { return OpStatus::Cancelled; }
    props.location = mval;
    OpStatus::Finished
}
pub fn gesture_box_exec(kind: PbvhType, faces: usize, has: bool, props: &TrimProps,
    cursor: Option<([f32;3],[f32;3])>) -> (OpStatus, Option<TrimOperation>) {
    gesture_exec(ShapeType::Box, kind, faces, has, props, cursor)
}
pub fn gesture_lasso_exec(kind: PbvhType, faces: usize, has: bool, props: &TrimProps,
    cursor: Option<([f32;3],[f32;3])>) -> (OpStatus, Option<TrimOperation>) {
    gesture_exec(ShapeType::Lasso, kind, faces, has, props, cursor)
}
pub fn gesture_line_exec(kind: PbvhType, faces: usize, has: bool, props: &TrimProps,
    cursor: Option<([f32;3],[f32;3])>) -> (OpStatus, Option<TrimOperation>) {
    gesture_exec(ShapeType::Line, kind, faces, has, props, cursor)
}
pub fn gesture_polyline_exec(kind: PbvhType, faces: usize, has: bool, props: &TrimProps,
    cursor: Option<([f32;3],[f32;3])>) -> (OpStatus, Option<TrimOperation>) {
    gesture_exec(ShapeType::Polyline, kind, faces, has, props, cursor)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_and_line_forcing() {
        let props = TrimProps::default();
        assert_eq!(props.trim_mode, OperationType::Difference);
        assert_eq!(props.trim_solver, BooleanSolver::Manifold);
        assert_eq!(props.trim_extrude_mode, ExtrudeMode::Fixed);
        let mut op = TrimOperation::default();
        let union = TrimProps { trim_mode: OperationType::Union,
            trim_orientation: OrientationType::Surface, ..props };
        init_operation(&mut op, &union, ShapeType::Line);
        assert_eq!(op.mode, OperationType::Difference);
        assert_eq!(op.orientation, OrientationType::View); // no initial hit
        assert_eq!(OPERATORS.len(), 4);
    }
    #[test] fn geometry_and_depth() {
        let op = TrimOperation::default();
        let pts = [[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
        let mesh = generate_geometry(&op, &pts, [0.0;3], [0.0,0.0,1.0],
            -1.0, 1.0, |p, _| [p[0], p[1], 0.0], |p| p);
        assert_eq!(mesh.positions.len(), 8);
        assert_eq!(mesh.faces.len(), 2 * 2 + 2 * 4);
        let plane = Plane::from_point_normal([0.0;3], [0.0,0.0,1.0]);
        let (front, back) = calculate_depth(&op, &[[0.0,0.0,-2.0],[0.0,0.0,3.0]],
                                            plane, 0.5, 0.5);
        assert_eq!((front, back), (-2.0, 3.0));
        assert!(can_exec(PbvhType::BMesh, 10).is_err());
        assert_eq!(report_invalid_mode(PbvhType::Grids),
                   Some("Not supported in multi-resolution mode"));
    }
}
