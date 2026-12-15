//! Relax face sets / topology relax: neighbour relaxation respecting face-set borders.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/relax.cc";
pub const ORIGINAL_LINES: u32 = 904;
pub const STATUS: &str = "written-partial: PBVH mesh/grids/BMesh node traversal, brush factor/automasking/texture calculation, threading, clip/lock, bounds/undo tagging";

pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn length_squared(a: Vec3) -> f32 { dot(a, a) }
pub fn length(a: Vec3) -> f32 { length_squared(a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a); if l > 0.0 { scale(a, 1.0/l) } else { [0.0; 3] }
}
pub fn is_zero(a: Vec3) -> bool { a == [0.0; 3] }
/// Rotate `v` around unit `axis` by `angle` radians (Rodrigues).
pub fn rotate_axis(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    add(add(scale(v, c), scale(cross(axis, v), s)),
        scale(axis, dot(axis, v) * (1.0 - c)))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbvhKind { Mesh, Grids, BMesh }
#[derive(Clone, Debug, Default)]
pub struct LocalData {
    pub positions: Vec<Vec3>, pub local_positions: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>, pub translations: Vec<Vec3>,
}
/// Apply translations scaled per-vertex by factors (clip/lock upstream).
pub fn apply_translations(positions: &mut [Vec3], translations: &[Vec3], factors: &[f32]) {
    for i in 0..positions.len().min(translations.len()) {
        let f = factors.get(i).copied().unwrap_or(1.0);
        positions[i] = add(positions[i], scale(translations[i], f));
    }
}
pub fn scale_factors(factors: &mut [f32], s: f32) { for f in factors { *f *= s; } }

/// Every third stroke iteration: uniform strengths (topology-like). Otherwise
/// the first two iterations use min(strength*1.5, 1), the last two strength.
pub fn iteration_strengths(strength: f32, stroke_iteration: i32) -> [f32; 4] {
    if stroke_iteration % 3 == 0 { return [strength; 4]; }
    let modified = (strength * 1.5).min(1.0);
    [modified, modified, strength, strength]
}
/// Relax translations stand-in for smooth::calc_relaxed_translations_*:
/// move toward the neighbour average projected onto the tangent plane
/// (normal component removed), scaled by factor. Boundary/face-set filtering
/// of neighbours happens upstream via the neighbour lists given here.
pub fn relaxed_translations(positions: &[Vec3], normals: &[Vec3],
    neighbors: &[Vec<usize>], factors: &[f32]) -> Vec<Vec3> {
    positions.iter().enumerate().map(|(i, &p)| {
        let ns: &[usize] = neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let valid: Vec<Vec3> = ns.iter()
            .filter_map(|&j| positions.get(j).copied()).collect();
        if valid.is_empty() { return [0.0; 3]; }
        let mut sum = [0.0; 3];
        for v in &valid { sum = add(sum, *v); }
        let avg = scale(sum, 1.0 / valid.len() as f32);
        let mut t = sub(avg, p);
        let n = normalize(normals.get(i).copied().unwrap_or([0.0; 3]));
        t = sub(t, scale(n, dot(t, n)));
        scale(t, factors.get(i).copied().unwrap_or(0.0))
    }).collect()
}
/// Face-set filter: when relaxing face sets, vertices whose incident faces
/// span multiple face sets (border verts) keep factor 0 upstream; here the
/// caller passes `unique_face_set` flags.
pub fn filter_unique_face_sets(unique_face_set: &[bool], relax_face_sets: bool,
                               factors: &mut [f32]) {
    if !relax_face_sets { return; }
    for (f, &unique) in factors.iter_mut().zip(unique_face_set) {
        if !unique { *f = 0.0; }
    }
}
pub fn apply_positions(positions: &mut [Vec3], translations: &[Vec3]) {
    let ones = vec![1.0; positions.len()];
    apply_translations(positions, translations, &ones);
}
fn relax_pass(nodes: &mut [Vec<Vec3>], node_normals: &[Vec<Vec3>],
    node_neighbors: &[Vec<Vec<usize>>], node_factors: &[Vec<f32>],
    node_unique: &[Vec<bool>], strength: f32, relax_face_sets: bool) {
    for i in 0..nodes.len() {
        let normals: &[Vec3] = node_normals.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let ns: &[Vec<usize>] = node_neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let unique: &[bool] = node_unique.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let mut factors: Vec<f32> = node_factors.get(i)
            .map(|v| v.iter().map(|f| f * strength).collect()).unwrap_or_default();
        factors.resize(nodes[i].len(), 0.0);
        filter_unique_face_sets(unique, relax_face_sets, &mut factors);
        let translations = relaxed_translations(&nodes[i], normals, ns, &factors);
        apply_positions(&mut nodes[i], &translations);
    }
}
/// Four iterations; each pass strength is squared (strength*strength)
/// upstream. relax_face_sets is false on every third stroke iteration.
pub fn do_relax_face_sets_brush(nodes: &mut [Vec<Vec3>], node_normals: &[Vec<Vec3>],
    node_neighbors: &[Vec<Vec<usize>>], node_factors: &[Vec<f32>],
    node_unique: &[Vec<bool>], bstrength: f32, iteration_count: i32) {
    let strengths = iteration_strengths(bstrength, iteration_count);
    let relax_face_sets = iteration_count % 3 != 0;
    for strength in strengths {
        relax_pass(nodes, node_normals, node_neighbors, node_factors,
                   node_unique, strength * strength, relax_face_sets);
    }
}
/// Topology relax: four passes at full strength, no face-set filtering;
/// first dab of a symmetry pass cancels (false).
pub fn do_topology_relax_brush(first_step: bool, nodes: &mut [Vec<Vec3>],
    node_normals: &[Vec<Vec3>], node_neighbors: &[Vec<Vec<usize>>],
    node_factors: &[Vec<f32>], bstrength: f32) -> bool {
    if first_step { return false; }
    for _ in 0..4 {
        relax_pass(nodes, node_normals, node_neighbors, node_factors,
                   &[], bstrength, false);
    }
    true
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn strengths_schedule() {
        assert_eq!(iteration_strengths(0.5, 3), [0.5; 4]);
        assert_eq!(iteration_strengths(0.5, 1), [0.75, 0.75, 0.5, 0.5]);
        assert_eq!(iteration_strengths(0.9, 2), [1.0, 1.0, 0.9, 0.9]); }
    #[test] fn tangent_relax() {
        let pos = vec![[0.0,0.0,1.0],[1.0,0.0,0.0],[-1.0,0.0,0.0]];
        let n = vec![[0.0,0.0,1.0]; 3];
        let nb = vec![vec![1,2],vec![],vec![]];
        let t = relaxed_translations(&pos, &n, &nb, &[1.0,1.0,1.0]);
        assert_eq!(t[0], [0.0; 3]); } // average is straight below: normal-only
}
