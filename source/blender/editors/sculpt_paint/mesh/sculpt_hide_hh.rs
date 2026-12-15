//! Hidden-geometry visibility queries (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_hide.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";
/// Stand-in PBVH mesh node: its own verts plus shared (boundary) verts.
#[derive(Clone, Debug, Default)]
pub struct MeshNode {
    pub verts: Vec<i32>,
    pub shared_verts: Vec<i32>,
}
fn visible(verts: &[i32], hide_vert: &[bool], out: &mut Vec<i32>) {
    out.clear();
    for &v in verts {
        if v >= 0 && !hide_vert.get(v as usize).copied().unwrap_or(false) { out.push(v); }
    }
}
pub fn node_visible_verts<'a>(node: &MeshNode, hide_vert: &[bool],
    indices: &'a mut Vec<i32>) -> &'a [i32] {
    visible(&node.verts, hide_vert, indices);
    indices
}
pub fn node_visible_shared_verts<'a>(node: &MeshNode, hide_vert: &[bool],
    indices: &'a mut Vec<i32>) -> &'a [i32] {
    visible(&node.shared_verts, hide_vert, indices);
    indices
}
/// All visible verts (own + shared, deduplicated); also reports how many of
/// them are unique to this node.
pub fn node_visible_all_verts<'a>(node: &MeshNode, hide_vert: &[bool],
    indices: &'a mut Vec<i32>, unique_verts_num: &mut usize) -> &'a [i32] {
    visible(&node.verts, hide_vert, indices);
    *unique_verts_num = indices.len();
    for &v in &node.shared_verts {
        if v >= 0 && !hide_vert.get(v as usize).copied().unwrap_or(false)
            && !indices.contains(&v) {
            indices.push(v);
        }
    }
    indices
}
/// Mesh variant: all faces attached to `vert` visible.
pub fn vert_all_faces_visible_get(hide_poly: &[bool], vert_to_face_map: &[Vec<i32>],
    vert: usize) -> bool {
    match vert_to_face_map.get(vert) {
        Some(faces) => faces.iter().all(|&f| {
            f < 0 || !hide_poly.get(f as usize).copied().unwrap_or(false)
        }),
        None => true,
    }
}
/// Grids/BMesh variants share the shape over gathered face-hide flags.
pub fn vert_all_faces_visible_get_grids(face_hidden: &[bool]) -> bool {
    face_hidden.iter().all(|h| !h)
}
pub fn vert_all_faces_visible_get_bmesh(face_hidden: &[bool]) -> bool {
    vert_all_faces_visible_get_grids(face_hidden)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visibility_queries() {
        let node = MeshNode { verts: vec![0, 1, 2], shared_verts: vec![2, 3] };
        let hide = [false, true, false, false];
        let mut idx = Vec::new();
        assert_eq!(node_visible_verts(&node, &hide, &mut idx), &[0, 2]);
        let mut uniq = 0;
        assert_eq!(node_visible_all_verts(&node, &hide, &mut idx, &mut uniq), &[0, 2, 3]);
        assert_eq!(uniq, 2);
        assert!(!vert_all_faces_visible_get(&[true], &[vec![0]], 0));
        assert!(vert_all_faces_visible_get(&[false], &[vec![0]], 0));
    }
}
