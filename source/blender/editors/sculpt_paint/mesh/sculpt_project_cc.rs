//! Project line gesture: flatten geometry onto the gesture plane.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_project.cc";
pub const ORIGINAL_LINES: u32 = 275;
pub const STATUS: &str = "written-partial: gesture framework, PBVH node iteration, symmetry passes";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbvhType { Mesh, Grids, BMesh }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeType { Line, Lasso, Box }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub poll: &'static str,
    pub modal: &'static str, pub properties: &'static [&'static str] }
pub const OPERATOR: OperatorDef = OperatorDef {
    idname: "SCULPT_OT_project_line_gesture", name: "Project Line Gesture",
    description: "Project the geometry onto a plane defined by a line",
    register: true, poll: "sculpt_mode_poll_view3d",
    modal: "WM_gesture_straightline_oneshot_modal",
    properties: &["gesture_straightline", "gesture_line"],
};
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plane { pub normal: [f32; 3], pub distance: f32 }
impl Plane {
    pub fn from_point_normal(point: [f32; 3], normal: [f32; 3]) -> Self {
        let l = (normal[0]*normal[0] + normal[1]*normal[1] + normal[2]*normal[2]).sqrt();
        let n = if l > 0.0 { [normal[0]/l, normal[1]/l, normal[2]/l] } else { [0.0; 3] };
        Self { normal: n, distance: -(n[0]*point[0] + n[1]*point[1] + n[2]*point[2]) }
    }
    pub fn signed_distance(&self, p: [f32; 3]) -> f32 {
        self.normal[0]*p[0] + self.normal[1]*p[1] + self.normal[2]*p[2] + self.distance
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProjectOperation { pub begun: bool, pub applied: bool, pub ended: bool,
    pub undo_pushed: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocalData { pub positions: Vec<[f32;3]>, pub normals: Vec<[f32;3]>,
    pub factors: Vec<f32>, pub distances: Vec<f32>, pub translations: Vec<[f32;3]> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GestureData { pub shape_type: ShapeType, pub plane: Plane,
    pub operation: ProjectOperation, pub node_mask: Vec<usize> }
impl Default for ShapeType { fn default() -> Self { Self::Line } }

pub fn gesture_begin(data: &mut GestureData) {
    data.operation.begun = true;
    data.operation.undo_pushed = true;
}
pub fn calc_translations_to_plane(positions: &[[f32;3]], plane: Plane,
                                  translations: &mut [[f32;3]]) {
    for (i, p) in positions.iter().enumerate() {
        if let Some(t) = translations.get_mut(i) {
            let d = plane.signed_distance(*p);
            *t = [-plane.normal[0]*d, -plane.normal[1]*d, -plane.normal[2]*d];
        }
    }
}
pub fn scale_translations(translations: &mut [[f32;3]], factors: &[f32]) {
    for (i, t) in translations.iter_mut().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        for a in 0..3 { t[a] *= f; }
    }
}
/// Hide/mask factor: hidden verts get 0, masked verts get `1 - mask`.
pub fn fill_factor_from_hide_and_mask(hide: &[bool], mask: &[f32],
                                      indices: &[usize], factors: &mut [f32]) {
    for (i, &idx) in indices.iter().enumerate() {
        if let Some(f) = factors.get_mut(i) {
            *f = if hide.get(idx).copied().unwrap_or(false) { 0.0 }
                 else { 1.0 - mask.get(idx).copied().unwrap_or(0.0) };
        }
    }
}
/// Clip translations to the sculpt clipping plane and zero locked axes.
pub fn clip_and_lock_translations(positions: &[[f32;3]], translations: &mut [[f32;3]],
    lock: [bool; 3], clip_plane: Option<Plane>) {
    for (i, t) in translations.iter_mut().enumerate() {
        for a in 0..3 { if lock[a] { t[a] = 0.0; } }
        if let (Some(plane), Some(p)) = (clip_plane, positions.get(i)) {
            let end = [p[0]+t[0], p[1]+t[1], p[2]+t[2]];
            let d = plane.signed_distance(end);
            if d > 0.0 { for a in 0..3 { t[a] -= plane.normal[a] * d; } }
        }
    }
}
/// Shared mesh/grids/bmesh projection over gathered positions.
pub fn apply_projection(positions: &mut [[f32;3]], factors: &[f32], plane: Plane,
    lock: [bool; 3], clip_plane: Option<Plane>, tls: &mut LocalData) {
    tls.positions = positions.to_vec();
    tls.factors = factors.to_vec();
    tls.translations = vec![[0.0; 3]; positions.len()];
    calc_translations_to_plane(&tls.positions.clone(), plane, &mut tls.translations);
    scale_translations(&mut tls.translations, &tls.factors.clone());
    clip_and_lock_translations(&tls.positions.clone(), &mut tls.translations, lock, clip_plane);
    for (i, p) in positions.iter_mut().enumerate() {
        for a in 0..3 { p[a] += tls.translations[i][a]; }
    }
}
pub fn apply_projection_mesh(positions: &mut [[f32;3]], factors: &[f32], plane: Plane,
                             tls: &mut LocalData) {
    apply_projection(positions, factors, plane, [false; 3], None, tls);
}
pub fn apply_projection_grids(positions: &mut [[f32;3]], factors: &[f32], plane: Plane,
                              tls: &mut LocalData) {
    apply_projection(positions, factors, plane, [false; 3], None, tls);
}
pub fn apply_projection_bmesh(positions: &mut [[f32;3]], factors: &[f32], plane: Plane,
                              tls: &mut LocalData) {
    apply_projection(positions, factors, plane, [false; 3], None, tls);
}
/// Returns false for Lasso/Box: shape projection is not implemented upstream.
pub fn gesture_apply_for_symmetry_pass(data: &mut GestureData, kind: PbvhType,
    positions: &mut [[f32;3]], factors: &[f32], tls: &mut LocalData) -> bool {
    if data.shape_type != ShapeType::Line { return false; }
    match kind {
        PbvhType::Mesh => apply_projection_mesh(positions, factors, data.plane, tls),
        PbvhType::Grids => apply_projection_grids(positions, factors, data.plane, tls),
        PbvhType::BMesh => apply_projection_bmesh(positions, factors, data.plane, tls),
    }
    data.operation.applied = true;
    true
}
pub fn gesture_end(data: &mut GestureData) { data.operation.ended = true; }
pub fn init_operation(data: &mut GestureData) {
    data.operation = ProjectOperation::default();
}
pub fn gesture_line_invoke(visible: bool) -> OpStatus {
    if visible { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn gesture_line_exec(data: Option<&mut GestureData>, kind: PbvhType,
    positions: &mut [[f32;3]], factors: &[f32]) -> OpStatus {
    let Some(data) = data else { return OpStatus::Cancelled };
    init_operation(data);
    gesture_begin(data);
    let mut tls = LocalData::default();
    if !gesture_apply_for_symmetry_pass(data, kind, positions, factors, &mut tls) {
        return OpStatus::Cancelled;
    }
    gesture_end(data);
    OpStatus::Finished
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn projects_onto_plane() {
        let plane = Plane::from_point_normal([0.0;3], [0.0,0.0,2.0]);
        let mut pos = [[1.0,2.0,3.0],[0.0,0.0,-1.0]];
        let mut data = GestureData { plane, ..Default::default() };
        assert_eq!(gesture_line_exec(Some(&mut data), PbvhType::Mesh,
                                     &mut pos, &[1.0,0.5]), OpStatus::Finished);
        assert_eq!(pos, [[1.0,2.0,0.0],[0.0,0.0,-0.5]]);
        assert!(data.operation.ended && data.operation.undo_pushed);
    }
    #[test] fn lasso_unimplemented_and_invoke_poll() {
        let mut data = GestureData { shape_type: ShapeType::Lasso, ..Default::default() };
        let mut pos = [[0.0;3]];
        assert_eq!(gesture_line_exec(Some(&mut data), PbvhType::Mesh,
                                     &mut pos, &[1.0]), OpStatus::Cancelled);
        assert_eq!(gesture_line_invoke(false), OpStatus::Cancelled);
    }
}
