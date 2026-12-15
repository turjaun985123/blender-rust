//! Join selected Curves objects into the active object. Instances
//! are realized with per-object transforms; scene edits recorded.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/join.cc";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

pub type Mat4 = [[f32; 4]; 4];
pub fn mat4_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for c in 0..4 { for r in 0..4 {
        out[c][r] = (0..4).map(|k| a[k][r] * b[c][k]).sum();
    } }
    out
}
pub fn mat4_mul_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>, pub positions: Vec<[f32; 3]>, pub cyclic: Vec<bool>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct JoinObject {
    pub object_id: usize,
    pub curves_id: usize,
    pub is_curves: bool,
    pub object_to_world: Mat4,
    pub geometry: CurvesGeometry,
}
#[derive(Clone, Debug, PartialEq)]
pub enum JoinResult {
    Finished { geometry: CurvesGeometry, removed_objects: Vec<usize>, actions: Vec<&'static str> },
    Cancelled(&'static str),
}
/// join_objects_exec over stand-ins. The active object must be among
/// the selected curves objects; shared data-blocks are referenced
/// once (dedupe by curves_id) but realized per instance transform.
pub fn join_objects_exec(
    active: &JoinObject, world_to_active: &Mat4, selected: &[JoinObject],
) -> JoinResult {
    let mut objects: Vec<&JoinObject> = vec![active];
    let mut active_selected = false;
    for ob in selected {
        if ob.object_id == active.object_id { active_selected = true; continue; }
        if !ob.is_curves { continue; }
        objects.push(ob);
    }
    if !active_selected {
        return JoinResult::Cancelled("Active object is not a selected curves object");
    }
    // Instance realization: transform each object's points into the
    // active object's space and concatenate curves.
    let mut geometry = CurvesGeometry { offsets: vec![0], ..Default::default() };
    let mut seen_references: Vec<usize> = Vec::new();
    for ob in &objects {
        if !seen_references.contains(&ob.curves_id) {
            seen_references.push(ob.curves_id);
        }
        let transform = mat4_mul(world_to_active, &ob.object_to_world);
        let base = geometry.positions.len() as i32;
        for p in &ob.geometry.positions {
            geometry.positions.push(mat4_mul_point(&transform, *p));
        }
        for w in ob.geometry.offsets.windows(2) {
            geometry.offsets.push(base + w[1]);
        }
        geometry.cyclic.extend_from_slice(&ob.geometry.cyclic);
    }
    if geometry.cyclic.is_empty() {
        return JoinResult::Cancelled("No curves data to join");
    }
    JoinResult::Finished {
        geometry,
        removed_objects: objects[1..].iter().map(|o| o.object_id).collect(),
        actions: vec![
            "DEG_relations_tag_update", "tag_active_transform_geometry",
            "tag_scene_select", "notify_ob_active", "notify_layer_content",
        ],
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ob(id: usize, x: f32) -> JoinObject {
        let mut m = mat4_identity();
        m[3][0] = x;
        JoinObject { object_id: id, curves_id: id, is_curves: true, object_to_world: m,
            geometry: CurvesGeometry { offsets: vec![0, 2],
                positions: vec![[0.0; 3], [1.0, 0.0, 0.0]], cyclic: vec![false] } }
    }
    #[test]
    fn join_concatenates_with_transform() {
        let active = ob(1, 0.0);
        let result = join_objects_exec(&active, &mat4_identity(), &[ob(1, 0.0), ob(2, 10.0)]);
        match result {
            JoinResult::Finished { geometry, removed_objects, .. } => {
                assert_eq!(geometry.cyclic.len(), 2);
                assert_eq!(geometry.positions[2][0], 10.0);
                assert_eq!(removed_objects, vec![2]);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    #[test]
    fn active_must_be_selected() {
        let active = ob(1, 0.0);
        assert!(matches!(join_objects_exec(&active, &mat4_identity(), &[ob(2, 0.0)]),
                         JoinResult::Cancelled(_)));
    }
}
