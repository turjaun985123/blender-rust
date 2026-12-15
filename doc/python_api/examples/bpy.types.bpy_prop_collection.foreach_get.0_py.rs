//! foreach_get example: bulk-read vertex coordinates into a flat list.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.bpy_prop_collection.foreach_get.0.py";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial: bpy mesh vertex collection access (flatten/unflatten logic written)";
pub const ATTRIBUTE: &str = "co"; pub const COMPONENTS: usize = 3;
/// `coords = [0.0] * len(collection) * 3`, then foreach_get fills it;
/// the loop shows the equivalent per-vertex assignment.
pub fn foreach_get_coords(vertices: &[[f64; 3]]) -> Vec<f64> {
    let mut coords = vec![0.0; vertices.len() * COMPONENTS];
    for (i, vert) in vertices.iter().enumerate() {
        coords[i * 3] = vert[0]; coords[i * 3 + 1] = vert[1]; coords[i * 3 + 2] = vert[2]; }
    coords }
pub fn coords_at(coords: &[f64], i: usize) -> [f64; 3] {
    [coords[i * 3], coords[i * 3 + 1], coords[i * 3 + 2]] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn flatten() { let coords = foreach_get_coords(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        assert_eq!(coords, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(coords_at(&coords, 1), [4.0, 5.0, 6.0]); } }
