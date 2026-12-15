//! BMesh topology rake: directional neighbour-average smoothing along the stroke.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/bmesh_topology_rake.cc";
pub const ORIGINAL_LINES: u32 = 134;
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

/// Direction = grab delta with the sculpt-normal component removed, normalized.
/// Zero when there is no usable grab data (brush cancels upstream).
pub fn rake_direction(grab_delta: Vec3, sculpt_normal: Vec3) -> Vec3 {
    normalize(sub(grab_delta, scale(sculpt_normal, dot(sculpt_normal, grab_delta))))
}
/// iterations = 3; count = int(3*strength)+1; factor = 3*strength/count.
/// Strength is clamped to [0,1] first. Returns (count, per-iteration factor).
pub fn iteration_params(input_strength: f32) -> (usize, f32) {
    let strength = input_strength.clamp(0.0, 1.0);
    let iterations = 3.0f32;
    let count = (iterations * strength) as usize + 1;
    (count, iterations * strength / count as f32)
}
/// Directional four-neighbour average stand-in: average of the (up to) four
/// neighbours whose offset from `pos` best aligns with `direction`, plus the
/// vertex itself when it has no neighbours. Exact upstream selection lives in
/// the smooth module (named omission via STATUS factor calculation).
pub fn four_neighbor_average(pos: Vec3, neighbors: &[Vec3], direction: Vec3) -> Vec3 {
    if neighbors.is_empty() { return pos; }
    let mut scored: Vec<(f32, Vec3)> = neighbors.iter()
        .map(|&n| (dot(normalize(sub(n, pos)), direction), n)).collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(core::cmp::Ordering::Equal));
    let take = scored.len().min(4);
    let mut sum = [0.0; 3];
    for (_, n) in &scored[..take] { sum = add(sum, *n); }
    scale(sum, 1.0 / take as f32)
}
pub fn calc_translations(positions: &[Vec3], neighbors: &[Vec<Vec3>],
                         direction: Vec3) -> Vec<Vec3> {
    positions.iter().enumerate().map(|(i, &p)| {
        let ns: &[Vec3] = neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        sub(four_neighbor_average(p, ns, direction), p)
    }).collect()
}
pub fn calc_bmesh(positions: &mut [Vec3], neighbors: &[Vec<Vec3>], direction: Vec3,
                  strength: f32, factors: &[f32]) {
    let translations = calc_translations(positions, neighbors, direction);
    let scaled: Vec<f32> = factors.iter().map(|f| f * strength).collect();
    apply_translations(positions, &translations, &scaled);
}
/// Returns false when cancelled (zero direction). Each iteration re-reads
/// positions; per-iteration strength is factor * pressure.
pub fn do_bmesh_topology_rake_brush(nodes: &mut [Vec<Vec3>],
    node_neighbors: &[Vec<Vec<Vec3>>], node_factors: &[Vec<f32>],
    grab_delta: Vec3, sculpt_normal: Vec3, input_strength: f32, pressure: f32) -> bool {
    let direction = rake_direction(grab_delta, sculpt_normal);
    if is_zero(direction) { return false; }
    let (count, factor) = iteration_params(input_strength);
    for _ in 0..count {
        for (i, node) in nodes.iter_mut().enumerate() {
            let ns: &[Vec<Vec3>] = node_neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
            let fs: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
            calc_bmesh(node, ns, direction, factor * pressure, fs);
        }
    }
    true
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn direction_is_tangential() {
        assert_eq!(rake_direction([1.0,0.0,5.0],[0.0,0.0,1.0]), [1.0,0.0,0.0]); }
    #[test] fn params() { assert_eq!(iteration_params(1.0), (4, 0.75));
        assert_eq!(iteration_params(0.0), (1, 0.0));
        assert_eq!(iteration_params(2.0), (4, 0.75)); }
    #[test] fn cancels_without_grab() {
        let mut n = vec![vec![[0.0;3]]];
        assert!(!do_bmesh_topology_rake_brush(&mut n,&[],&[],[0.0;3],[0.0,0.0,1.0],1.0,1.0)); }
}
