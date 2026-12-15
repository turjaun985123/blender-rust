//! Rust port of upstream Blender test `tests/python/bl_reorder.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_reorder.py";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written-partial: live bpy operators omitted; subdivided plane and spatial reorder modelled";
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh { pub vertices: Vec<(f64, f64, f64)>, pub faces: Vec<[usize; 4]> }
/// Size-2 plane subdivided `subdivisions` times per side, row-major vertices.
pub fn create_subdivided_plane(subdivisions: usize) -> Mesh {
    let n = subdivisions + 1;
    let mut vertices = Vec::with_capacity(n * n);
    for y in 0..n { for x in 0..n {
        vertices.push((-1.0 + 2.0 * x as f64 / subdivisions as f64,
                       -1.0 + 2.0 * y as f64 / subdivisions as f64, 0.0));
    } }
    let mut faces = Vec::new();
    for y in 0..subdivisions { for x in 0..subdivisions {
        let a = y * n + x; faces.push([a, a + 1, a + 1 + n, a + n]);
    } }
    Mesh { vertices, faces }
}
fn morton_key(v: (f64, f64, f64)) -> u64 {
    fn spread(mut x: u64) -> u64 {
        x &= 0x1f_ffff;
        x = (x | (x << 32)) & 0x1f00000000ffff;
        x = (x | (x << 16)) & 0x1f0000ff0000ff;
        x = (x | (x << 8)) & 0x100f00f00f00f00f;
        x = (x | (x << 4)) & 0x10c30c30c30c30c3;
        x = (x | (x << 2)) & 0x1249249249249249;
        x
    }
    let q = |c: f64| (((c + 1.0) / 2.0).clamp(0.0, 1.0) * ((1 << 21) - 1) as f64) as u64;
    spread(q(v.0)) | (spread(q(v.1)) << 1) | (spread(q(v.2)) << 2)
}
/// `reorder_vertices_spatial`: permute to Morton order, remap face indices.
pub fn reorder_vertices_spatial(mesh: &mut Mesh) {
    let mut order: Vec<usize> = (0..mesh.vertices.len()).collect();
    order.sort_by_key(|&i| morton_key(mesh.vertices[i]));
    let mut remap = vec![0usize; order.len()];
    let mut vertices = Vec::with_capacity(order.len());
    for (new, &old) in order.iter().enumerate() { remap[old] = new; vertices.push(mesh.vertices[old]); }
    mesh.vertices = vertices;
    for face in &mut mesh.faces { for i in face.iter_mut() { *i = remap[*i]; } }
}
pub fn get_vertex_data(mesh: &Mesh) -> (Vec<(f64, f64, f64)>, usize) { (mesh.vertices.clone(), mesh.vertices.len()) }
pub fn unit_test_compare(a: &Mesh, b: &Mesh) -> &'static str {
    let sorted_verts = |m: &Mesh| { let mut v = m.vertices.clone(); v.sort_by(|x, y| x.partial_cmp(y).unwrap()); v };
    let faces_of = |m: &Mesh| {
        let mut fs: Vec<Vec<(i64, i64)>> = m.faces.iter().map(|f| {
            let mut pts: Vec<(i64, i64)> = f.iter()
                .map(|&i| ((m.vertices[i].0 * 1e6) as i64, (m.vertices[i].1 * 1e6) as i64)).collect();
            pts.sort(); pts
        }).collect();
        fs.sort(); fs
    };
    if sorted_verts(a) == sorted_verts(b) && faces_of(a) == faces_of(b) {
        "The geometries are the same up to a change of indices"
    } else { "The geometries differ" }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_spatial_organization_changes_vertex_order() {
        let mut plane = create_subdivided_plane(50);
        let (initial, initial_count) = get_vertex_data(&plane);
        reorder_vertices_spatial(&mut plane);
        let (final_v, final_count) = get_vertex_data(&plane);
        assert_eq!(initial_count, final_count);
        assert_ne!(initial, final_v);
    }
    #[test] fn test_spatial_organization_preserves_topology() {
        let mut plane = create_subdivided_plane(50);
        let reference = plane.clone(); // create_reference_mesh
        reorder_vertices_spatial(&mut plane);
        assert_eq!(unit_test_compare(&plane, &reference),
                   "The geometries are the same up to a change of indices");
    }
}
