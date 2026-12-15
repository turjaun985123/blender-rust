//! Mesh tools: mirrored-name creation, X-mirror vert/face lookup
//! (spatial + topological), element picking, multi-object stats and
//! spatial vertex reordering, over stand-in geometry.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/meshtools.cc";
pub const ORIGINAL_LINES: u32 = 956;
pub const STATUS: &str = "written-partial: DNA/BMesh object access, view3d depth-buffer picking and evaluated-mesh handling omitted; mirror lookup, face matching, stats and reorder logic implemented over stand-ins";

/// create_mirrored_name: flip a trailing .L/.R (or _L/_R, left/right)
/// side marker; append the opposite marker when none is present and
/// mirroring is requested.
pub fn create_mirrored_name(object_name: &str, mirror: bool) -> String {
    const PAIRS: &[(&str, &str)] = &[
        (".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
        (".l", ".r"), (".r", ".l"), ("_left", "_right"), ("_right", "_left"),
        ("Left", "Right"), ("Right", "Left"),
    ];
    for (from, to) in PAIRS {
        if let Some(stem) = object_name.strip_suffix(from) {
            return format!("{stem}{to}");
        }
    }
    if mirror { format!("{object_name}.R") } else { object_name.to_string() }
}

/// Spatial X-mirror lookup: nearest vert to the mirrored position.
pub fn mesh_get_x_mirror_vert_spatial(positions: &[[f32; 3]], index: usize, tolerance: f32) -> i32 {
    let Some(p) = positions.get(index) else { return -1 };
    let want = [-p[0], p[1], p[2]];
    let mut best: Option<(usize, f32)> = None;
    for (j, c) in positions.iter().enumerate() {
        let d = (c[0]-want[0]).powi(2) + (c[1]-want[1]).powi(2) + (c[2]-want[2]).powi(2);
        if d <= tolerance * tolerance && best.map(|(_, bd)| d < bd).unwrap_or(true) { best = Some((j, d)); }
    }
    best.map(|(j, _)| j as i32).unwrap_or(-1)
}
/// Topological lookup via a prebuilt partner table.
pub fn mesh_get_x_mirror_vert_topo(partner_table: &[i32], index: usize) -> i32 {
    partner_table.get(index).copied().unwrap_or(-1)
}
pub fn mesh_get_x_mirror_vert(positions: &[[f32; 3]], partner_table: &[i32], index: usize, use_topology: bool, tolerance: f32) -> i32 {
    if use_topology {
        let topo = mesh_get_x_mirror_vert_topo(partner_table, index);
        if topo >= 0 { return topo; }
    }
    mesh_get_x_mirror_vert_spatial(positions, index, tolerance)
}

/// Hash of a face's vert set (order independent).
pub fn mirror_facehash(face: &[usize]) -> u64 {
    let mut acc: u64 = 0xcbf29ce484222325;
    let mut sorted = face.to_vec(); sorted.sort_unstable();
    for v in sorted {
        acc ^= (v as u64).wrapping_add(0x9e3779b97f4a7c15);
        acc = acc.wrapping_mul(0x100000001b3);
    }
    acc
}
/// Rotation offset aligning face `b` onto face `a`, or -1.
pub fn mirror_facerotation(a: &[usize], b: &[usize]) -> i32 {
    if a.len() != b.len() || a.is_empty() { return -1; }
    for rot in 0..b.len() {
        if (0..a.len()).all(|i| a[i] == b[(i + rot) % b.len()]) { return rot as i32; }
    }
    -1
}
pub fn mirror_facecmp(a: &[usize], b: &[usize]) -> bool {
    mirror_facehash(a) == mirror_facehash(b) && mirror_facerotation(a, b) >= 0
}
/// mesh_get_x_mirror_faces: for each face, the face whose verts are
/// the mirrored partners (same winding up to rotation), or -1.
pub fn mesh_get_x_mirror_faces(faces: &[Vec<usize>], vert_partner: &[i32]) -> Vec<i32> {
    faces.iter().map(|face| {
        let mirrored: Option<Vec<usize>> = face.iter()
            .map(|&v| vert_partner.get(v).copied().filter(|p| *p >= 0).map(|p| p as usize))
            .collect();
        match mirrored {
            None => -1,
            Some(m) => faces.iter().position(|f| mirror_facecmp(f, &m)).map(|p| p as i32).unwrap_or(-1),
        }
    }).collect()
}

/// Picking stand-ins: nearest element to a 2D mouse position among
/// projected element centers, within `dist_px`.
pub fn pick_nearest(projected: &[[f32; 2]], mouse: [f32; 2], dist_px: f32) -> Option<usize> {
    projected.iter().enumerate()
        .map(|(i, p)| (i, (p[0]-mouse[0]).powi(2) + (p[1]-mouse[1]).powi(2)))
        .filter(|(_, d)| *d <= dist_px * dist_px)
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .map(|(i, _)| i)
}
pub fn ed_mesh_pick_vert(projected_verts: &[[f32; 2]], mouse: [f32; 2], dist_px: f32) -> Option<usize> {
    pick_nearest(projected_verts, mouse, dist_px)
}
pub fn ed_mesh_pick_edge(projected_edge_mids: &[[f32; 2]], mouse: [f32; 2], dist_px: f32) -> Option<usize> {
    pick_nearest(projected_edge_mids, mouse, dist_px)
}
pub fn ed_mesh_pick_face(projected_face_centers: &[[f32; 2]], mouse: [f32; 2], dist_px: f32) -> Option<usize> {
    pick_nearest(projected_face_centers, mouse, dist_px)
}
/// Pick the vert of a face nearest the mouse (pick_face_vert).
pub fn ed_mesh_pick_face_vert(face_verts: &[usize], projected_verts: &[[f32; 2]], mouse: [f32; 2]) -> Option<usize> {
    face_verts.iter().copied()
        .filter(|&v| v < projected_verts.len())
        .min_by(|&a, &b| {
            let d = |v: usize| (projected_verts[v][0]-mouse[0]).powi(2) + (projected_verts[v][1]-mouse[1]).powi(2);
            d(a).partial_cmp(&d(b)).unwrap()
        })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectStats { pub verts: usize, pub edges: usize, pub faces: usize,
                         pub verts_sel: usize, pub edges_sel: usize, pub faces_sel: usize }
/// EDBM_mesh_stats_multi: totals across objects.
pub fn edbm_mesh_stats_multi(objects: &[ObjectStats]) -> ObjectStats {
    objects.iter().fold(ObjectStats::default(), |mut acc, o| {
        acc.verts += o.verts; acc.edges += o.edges; acc.faces += o.faces;
        acc.verts_sel += o.verts_sel; acc.edges_sel += o.edges_sel; acc.faces_sel += o.faces_sel;
        acc
    })
}

/// Morton (Z-order) code for spatial reordering.
fn morton_code(p: [f32; 3], min: [f32; 3], scale: f32) -> u64 {
    fn spread(mut v: u64) -> u64 {
        v &= 0x1fffff;
        v = (v | (v << 32)) & 0x1f00000000ffff;
        v = (v | (v << 16)) & 0x1f0000ff0000ff;
        v = (v | (v << 8)) & 0x100f00f00f00f00f;
        v = (v | (v << 4)) & 0x10c30c30c30c30c3;
        v = (v | (v << 2)) & 0x1249249249249249;
        v
    }
    let q = |axis: usize| (((p[axis] - min[axis]) * scale).clamp(0.0, 2097151.0)) as u64;
    spread(q(0)) | (spread(q(1)) << 1) | (spread(q(2)) << 2)
}
/// MESH_OT_reorder_vertices_spatial core: permutation sorting verts
/// along a space-filling curve; `order[new_index] = old_index`.
pub fn reorder_vertices_spatial(positions: &[[f32; 3]]) -> Vec<usize> {
    if positions.is_empty() { return Vec::new(); }
    let mut min = [f32::INFINITY; 3]; let mut max = [f32::NEG_INFINITY; 3];
    for p in positions { for k in 0..3 { min[k] = min[k].min(p[k]); max[k] = max[k].max(p[k]); } }
    let extent = (0..3).map(|k| max[k] - min[k]).fold(0.0f32, f32::max).max(1e-12);
    let scale = 2097151.0 / extent;
    let mut order: Vec<usize> = (0..positions.len()).collect();
    order.sort_by_key(|&i| morton_code(positions[i], min, scale));
    order
}
pub const OPERATOR_REORDER: (&str, &str, &str) = (
    "MESH_OT_reorder_vertices_spatial", "Reorder Vertices",
    "Reorder vertices to improve cache locality");

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn mirrored_names() {
        assert_eq!(create_mirrored_name("Arm.L", true), "Arm.R");
        assert_eq!(create_mirrored_name("Arm_R", true), "Arm_L");
        assert_eq!(create_mirrored_name("Spine", true), "Spine.R");
        assert_eq!(create_mirrored_name("Spine", false), "Spine");
    }
    #[test] fn mirror_faces() {
        let faces = vec![vec![0, 1, 2], vec![3, 5, 4]];
        let partners = vec![3, 4, 5, 0, 1, 2];
        assert_eq!(mesh_get_x_mirror_faces(&faces, &partners), vec![1, 0]);
    }
    #[test] fn pick_and_reorder() {
        assert_eq!(ed_mesh_pick_vert(&[[0.0,0.0],[10.0,0.0]], [9.0,1.0], 5.0), Some(1));
        let order = reorder_vertices_spatial(&[[1.0,0.0,0.0],[0.0,0.0,0.0],[0.5,0.0,0.0]]);
        assert_eq!(order[0], 1);
    }
}
