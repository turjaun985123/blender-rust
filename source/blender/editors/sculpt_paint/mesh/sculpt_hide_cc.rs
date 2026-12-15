//! Hidden-geometry visibility query implementations.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_hide.cc";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written-partial: PBVH node internals, SubdivCCG adjacency and BMesh element traversal replaced by stand-in vert/face lists";
#[derive(Clone, Debug, Default)]
pub struct MeshNode {
    pub verts: Vec<i32>,
    pub shared_verts: Vec<i32>,
}
fn gather(verts: &[i32], hide_vert: &[bool], out: &mut Vec<i32>) {
    out.clear();
    out.extend(verts.iter().copied().filter(|&v| {
        v >= 0 && !hide_vert.get(v as usize).copied().unwrap_or(false)
    }));
}
pub fn node_visible_verts<'a>(node: &MeshNode, hide_vert: &[bool],
    indices: &'a mut Vec<i32>) -> &'a [i32] {
    // Fast path upstream: no hidden verts in node returns node span directly;
    // the stand-in always materializes into `indices`.
    gather(&node.verts, hide_vert, indices);
    indices
}
pub fn node_visible_shared_verts<'a>(node: &MeshNode, hide_vert: &[bool],
    indices: &'a mut Vec<i32>) -> &'a [i32] {
    gather(&node.shared_verts, hide_vert, indices);
    indices
}
pub fn node_visible_all_verts<'a>(node: &MeshNode, hide_vert: &[bool],
    indices: &'a mut Vec<i32>, unique_verts_num: &mut usize) -> &'a [i32] {
    gather(&node.verts, hide_vert, indices);
    *unique_verts_num = indices.len();
    for &v in &node.shared_verts {
        if v >= 0 && !hide_vert.get(v as usize).copied().unwrap_or(false)
            && !indices.contains(&v) {
            indices.push(v);
        }
    }
    indices
}
pub fn vert_all_faces_visible_get(hide_poly: &[bool], vert_to_face_map: &[Vec<i32>],
    vert: usize) -> bool {
    vert_to_face_map.get(vert).map_or(true, |faces| {
        faces.iter().all(|&f| f < 0 || !hide_poly.get(f as usize).copied().unwrap_or(false))
    })
}
/// Grid coord variant: faces around the coord given as hide flags.
pub fn vert_all_faces_visible_get_grids(adjacent_face_hidden: &[bool]) -> bool {
    adjacent_face_hidden.iter().all(|h| !h)
}
/// BMesh variant: incident face hide flags of the vert.
pub fn vert_all_faces_visible_get_bmesh(incident_face_hidden: &[bool]) -> bool {
    incident_face_hidden.iter().all(|h| !h)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn node_queries() {
        let node = MeshNode { verts: vec![0, 1], shared_verts: vec![1, 2] };
        let mut idx = Vec::new();
        assert_eq!(node_visible_shared_verts(&node, &[false, true, false], &mut idx), &[2]);
        assert!(vert_all_faces_visible_get_grids(&[false, false]));
        assert!(!vert_all_faces_visible_get_bmesh(&[false, true]));
    }
}
