//! foreach_set example: zero every Z coordinate in bulk, write back.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.bpy_prop_collection.foreach_set.0.py";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial: bpy mesh vertex collection access (flatten/zero/write-back logic written)";
pub const ATTRIBUTE: &str = "co"; pub const COMPONENTS: usize = 3;
pub fn foreach_get_coords(vertices: &[[f64; 3]]) -> Vec<f64> {
    vertices.iter().flat_map(|v| v.iter().copied()).collect() }
/// `for i in range(2, len(coords), 3): coords[i] = 0.0` — flatten all Z.
pub fn zero_z(coords: &mut [f64]) { let mut i = 2; while i < coords.len() { coords[i] = 0.0; i += 3; } }
pub fn foreach_set_coords(coords: &[f64], vertices: &mut [[f64; 3]]) {
    for (i, vert) in vertices.iter_mut().enumerate() {
        *vert = [coords[i * 3], coords[i * 3 + 1], coords[i * 3 + 2]]; } }
/// Whole example: get, zero Z, set (per-vertex loop shown equivalent).
pub fn example(vertices: &mut [[f64; 3]]) { let mut coords = foreach_get_coords(vertices);
    zero_z(&mut coords); foreach_set_coords(&coords, vertices); }
#[cfg(test)] mod tests { use super::*;
    #[test] fn flattens_z() { let mut verts = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
        example(&mut verts); assert_eq!(verts, [[1.0, 2.0, 0.0], [4.0, 5.0, 0.0]]); } }
