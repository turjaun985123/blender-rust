//! Boundary-info tests: a closed cube has no boundary, an open grid's rim
//! is its boundary, and a 1D strip is all boundary. The mesh primitives and
//! `create_boundary_info` are reproduced over plain face lists: an edge used
//! by exactly one face is a boundary edge, its endpoints boundary verts.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_boundary_tests.cc";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct Mesh { pub verts_num: usize, pub faces: Vec<[i32; 4]>, pub edges_num: usize }
#[derive(Clone, Debug, Default)]
pub struct BoundaryInfoCache { pub verts: Vec<bool>, pub edges: Vec<(i32, i32)> }

fn ordered(a: i32, b: i32) -> (i32, i32) { if a <= b { (a, b) } else { (b, a) } }

pub fn create_boundary_info(mesh: &Mesh) -> BoundaryInfoCache {
    let mut counts: Vec<((i32, i32), usize)> = Vec::new();
    for face in &mesh.faces {
        for i in 0..4 {
            let e = ordered(face[i], face[(i + 1) % 4]);
            match counts.iter_mut().find(|(k, _)| *k == e) {
                Some((_, c)) => *c += 1,
                None => counts.push((e, 1)),
            }
        }
    }
    let mut info = BoundaryInfoCache { verts: vec![false; mesh.verts_num], edges: Vec::new() };
    for (e, c) in counts {
        if c == 1 {
            info.edges.push(e);
            info.verts[e.0 as usize] = true;
            info.verts[e.1 as usize] = true;
        }
    }
    info
}

/// Grid primitive: `verts_x * verts_y` verts, quad faces between them.
pub fn create_grid_mesh(verts_x: usize, verts_y: usize) -> Mesh {
    let mut faces = Vec::new();
    let idx = |x: usize, y: usize| (y * verts_x + x) as i32;
    for y in 0..verts_y.saturating_sub(1) {
        for x in 0..verts_x.saturating_sub(1) {
            faces.push([idx(x, y), idx(x + 1, y), idx(x + 1, y + 1), idx(x, y + 1)]);
        }
    }
    let edges_num = (verts_x - 1) * verts_y + verts_x * (verts_y - 1);
    Mesh { verts_num: verts_x * verts_y, faces, edges_num }
}

/// Closed cuboid stand-in: 8 corners, 6 quad faces (subdivision upstream
/// only adds interior face verts, still no boundary).
pub fn create_cuboid_mesh() -> Mesh {
    let faces = vec![
        [0, 1, 2, 3], [4, 7, 6, 5], [0, 4, 5, 1],
        [1, 5, 6, 2], [2, 6, 7, 3], [3, 7, 4, 0],
    ];
    Mesh { verts_num: 8, faces, edges_num: 12 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_boundary_info_cube() {
        let mesh = create_cuboid_mesh();
        let info = create_boundary_info(&mesh);
        assert_eq!(info.verts.len(), mesh.verts_num);
        assert_eq!(info.verts.iter().filter(|v| !**v).count(), mesh.verts_num);
        assert_eq!(info.edges.len(), 0);
    }
    #[test]
    fn create_boundary_info_grid() {
        let mesh = create_grid_mesh(3, 3);
        let info = create_boundary_info(&mesh);
        assert_eq!(info.verts.len(), mesh.verts_num);
        assert_eq!(info.verts.iter().filter(|v| **v).count(), 8);
        assert_eq!(info.edges.len(), 8);
        assert_ne!(info.edges.len(), mesh.edges_num);
    }
    #[test]
    fn create_boundary_info_1d_strip() {
        let mesh = create_grid_mesh(3, 2);
        let info = create_boundary_info(&mesh);
        assert_eq!(info.verts.len(), mesh.verts_num);
        assert_eq!(info.verts.iter().filter(|v| **v).count(), mesh.verts_num);
        assert_eq!(info.edges.len(), 6);
        assert_ne!(info.edges.len(), mesh.edges_num);
    }
}
