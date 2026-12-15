//! Debug randomization of element order: deterministic seeded permutations
//! applied consistently to topology and attributes, used to expose code
//! that accidentally depends on element ordering. Gated by an env-style flag.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/randomize.cc";
pub const ORIGINAL_LINES: u32 = 331;
pub const STATUS: &str = "written";
use std::sync::atomic::{AtomicBool, Ordering};
static DEBUG_RANDOMIZE: AtomicBool = AtomicBool::new(false);
pub fn set_debug_randomization(enabled: bool) { DEBUG_RANDOMIZE.store(enabled, Ordering::Relaxed); }
pub fn use_debug_randomization() -> bool {
    DEBUG_RANDOMIZE.load(Ordering::Relaxed)
        || std::env::var_os("BLENDER_DEBUG_RANDOMIZE_GEOMETRY").is_some()
}
/// SplitMix64: small deterministic PRNG for permutations.
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Self(seed ^ 0x9E37_79B9_7F4A_7C15) }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize { (self.next_u64() % n.max(1) as u64) as usize }
}
/// Permutation where `perm[new_index] = old_index` (Fisher-Yates).
pub fn get_permutation(size: usize, seed: u64) -> Vec<i32> {
    let mut perm: Vec<i32> = (0..size as i32).collect();
    let mut rng = Rng::new(seed);
    for i in (1..size).rev() { let j = rng.below(i + 1); perm.swap(i, j); }
    perm
}
pub fn invert_permutation(perm: &[i32]) -> Vec<i32> {
    let mut inv = vec![0; perm.len()];
    for (new, &old) in perm.iter().enumerate() { inv[old as usize] = new as i32; } inv
}
pub fn reorder<T: Clone>(data: &[T], perm: &[i32]) -> Vec<T> {
    perm.iter().map(|&old| data[old as usize].clone()).collect()
}
pub fn reorder_attrs(attrs: &mut [(String, Vec<f32>)], perm: &[i32]) {
    for (_, data) in attrs { *data = reorder(data, perm); }
}
/// New offsets when groups (curves/faces) are permuted as whole blocks.
pub fn make_new_offset_indices(offsets: &[i32], group_perm: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let mut new_offsets = vec![0];
    let mut element_perm = Vec::new();
    for &g in group_perm {
        let r = offsets[g as usize]..offsets[g as usize + 1];
        element_perm.extend(r.clone());
        new_offsets.push(new_offsets.last().unwrap() + (r.end - r.start));
    }
    (new_offsets, element_perm)
}
pub type Vec3 = [f32; 3];
fn hash_positions(positions: &[Vec3], extra: u64) -> u64 {
    let mut h = extra ^ (positions.len() as u64).wrapping_mul(0x100_0000_01B3);
    for p in positions { for c in p { h ^= c.to_bits() as u64; h = h.wrapping_mul(0x100_0000_01B3); } }
    h
}
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub positions: Vec<Vec3>, pub edges: Vec<[i32;2]>, pub corner_verts: Vec<i32>,
    pub face_offsets: Vec<i32>, pub vert_attrs: Vec<(String, Vec<f32>)>,
    pub edge_attrs: Vec<(String, Vec<f32>)>, pub face_attrs: Vec<(String, Vec<f32>)>,
    pub corner_attrs: Vec<(String, Vec<f32>)> }
#[derive(Clone, Default, Debug)]
pub struct Curves { pub positions: Vec<Vec3>, pub offsets: Vec<i32>, pub cyclic: Vec<bool>,
    pub point_attrs: Vec<(String, Vec<f32>)>, pub curve_attrs: Vec<(String, Vec<f32>)> }
#[derive(Clone, Default, Debug)]
pub struct PointCloud { pub positions: Vec<Vec3>, pub attrs: Vec<(String, Vec<f32>)> }
#[derive(Clone, Default, Debug)]
pub struct Instances { pub transforms: Vec<[[f32;4];4]>, pub reference_ids: Vec<i32>,
    pub attrs: Vec<(String, Vec<f32>)> }
pub fn seed_from_mesh(mesh: &Mesh) -> u64 { hash_positions(&mesh.positions, mesh.face_offsets.len() as u64) }
pub fn seed_from_pointcloud(p: &PointCloud) -> u64 { hash_positions(&p.positions, 0xA5A5) }
pub fn seed_from_curves(c: &Curves) -> u64 { hash_positions(&c.positions, c.offsets.len() as u64) }
pub fn seed_from_instances(i: &Instances) -> u64 {
    let mut h = i.transforms.len() as u64;
    for t in &i.transforms { h ^= t[0][3].to_bits() as u64; h = h.wrapping_mul(0x100_0000_01B3); } h
}
pub fn debug_randomize_vert_order(mesh: &mut Mesh) {
    if !use_debug_randomization() { return; }
    let perm = get_permutation(mesh.positions.len(), seed_from_mesh(mesh));
    let inv = invert_permutation(&perm);
    mesh.positions = reorder(&mesh.positions, &perm);
    reorder_attrs(&mut mesh.vert_attrs, &perm);
    for e in &mut mesh.edges { e[0] = inv[e[0] as usize]; e[1] = inv[e[1] as usize]; }
    for v in &mut mesh.corner_verts { *v = inv[*v as usize]; }
}
pub fn debug_randomize_edge_order(mesh: &mut Mesh) {
    if !use_debug_randomization() { return; }
    let perm = get_permutation(mesh.edges.len(), seed_from_mesh(mesh) ^ 0xE);
    mesh.edges = reorder(&mesh.edges, &perm);
    reorder_attrs(&mut mesh.edge_attrs, &perm);
}
pub fn debug_randomize_face_order(mesh: &mut Mesh) {
    if !use_debug_randomization() { return; }
    let faces = mesh.face_offsets.len().saturating_sub(1);
    let perm = get_permutation(faces, seed_from_mesh(mesh) ^ 0xF);
    let (new_offsets, corner_perm) = make_new_offset_indices(&mesh.face_offsets, &perm);
    mesh.corner_verts = reorder(&mesh.corner_verts, &corner_perm);
    reorder_attrs(&mut mesh.corner_attrs, &corner_perm);
    reorder_attrs(&mut mesh.face_attrs, &perm);
    mesh.face_offsets = new_offsets;
}
pub fn debug_randomize_mesh_order(mesh: &mut Mesh) {
    debug_randomize_vert_order(mesh);
    debug_randomize_edge_order(mesh);
    debug_randomize_face_order(mesh);
}
pub fn debug_randomize_point_order(points: &mut PointCloud) {
    if !use_debug_randomization() { return; }
    let perm = get_permutation(points.positions.len(), seed_from_pointcloud(points));
    points.positions = reorder(&points.positions, &perm);
    reorder_attrs(&mut points.attrs, &perm);
}
pub fn debug_randomize_curve_order(curves: &mut Curves) {
    if !use_debug_randomization() { return; }
    let n = curves.offsets.len().saturating_sub(1);
    let perm = get_permutation(n, seed_from_curves(curves));
    let (new_offsets, point_perm) = make_new_offset_indices(&curves.offsets, &perm);
    curves.positions = reorder(&curves.positions, &point_perm);
    reorder_attrs(&mut curves.point_attrs, &point_perm);
    curves.cyclic = reorder(&curves.cyclic, &perm);
    reorder_attrs(&mut curves.curve_attrs, &perm);
    curves.offsets = new_offsets;
}
pub fn debug_randomize_instance_order(instances: &mut Instances) {
    if !use_debug_randomization() { return; }
    let perm = get_permutation(instances.transforms.len(), seed_from_instances(instances));
    instances.transforms = reorder(&instances.transforms, &perm);
    instances.reference_ids = reorder(&instances.reference_ids, &perm);
    reorder_attrs(&mut instances.attrs, &perm);
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn permutation_roundtrip_and_disabled_noop() {
        let perm = get_permutation(50, 42);
        let inv = invert_permutation(&perm);
        for (new,&old) in perm.iter().enumerate() { assert_eq!(inv[old as usize], new as i32); }
        assert_eq!(perm, get_permutation(50, 42)); // deterministic
        set_debug_randomization(false);
        let mut p = PointCloud { positions: vec![[0.;3],[1.,0.,0.]], attrs: vec![] };
        // Env var may be set in CI; only assert when gate is off.
        if !use_debug_randomization() {
            debug_randomize_point_order(&mut p);
            assert_eq!(p.positions[1], [1.,0.,0.]);
        }
    }
}
