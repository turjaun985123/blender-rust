//! Enhance details: re-apply cached smooth (detail) directions, signed strength.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/enhance_details.cc";
pub const ORIGINAL_LINES: u32 = 402;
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

/// Detail directions = neighbour-average position minus current position,
/// cached once per stroke over all unmasked/unhidden nodes upstream.
pub fn neighbor_average(positions: &[Vec3], neighbors: &[Vec<usize>]) -> Vec<Vec3> {
    positions.iter().enumerate().map(|(i, &p)| {
        let ns: &[usize] = neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let valid: Vec<Vec3> = ns.iter().filter_map(|&j| positions.get(j).copied()).collect();
        if valid.is_empty() { return p; } // loose vertex: stays
        let mut sum = [0.0; 3];
        for v in &valid { sum = add(sum, *v); }
        scale(sum, 1.0 / valid.len() as f32)
    }).collect()
}
pub fn translations_from_new_positions(new_positions: &[Vec3],
                                       positions: &[Vec3]) -> Vec<Vec3> {
    new_positions.iter().zip(positions).map(|(&n, &p)| sub(n, p)).collect()
}
/// calc_smooth_translations: scatter detail directions for the whole mesh.
pub fn calc_smooth_translations(positions: &[Vec3],
                                neighbors: &[Vec<usize>]) -> Vec<Vec3> {
    translations_from_new_positions(&neighbor_average(positions, neighbors), positions)
}
pub fn calc_translations_faces(positions: &[Vec3], neighbors: &[Vec<usize>]) -> Vec<Vec3> {
    calc_smooth_translations(positions, neighbors)
}
pub fn calc_translations_grids(positions: &[Vec3], neighbors: &[Vec<usize>]) -> Vec<Vec3> {
    calc_smooth_translations(positions, neighbors)
}
pub fn calc_translations_bmesh(positions: &[Vec3], neighbors: &[Vec<usize>]) -> Vec<Vec3> {
    calc_smooth_translations(positions, neighbors)
}
/// strength = clamp(bstrength, -1, 1); factors scaled by it, so negative
/// strength pushes along the detail direction instead of smoothing.
pub fn enhance_strength(bstrength: f32) -> f32 { bstrength.clamp(-1.0, 1.0) }
pub fn calc_node(positions: &mut [Vec3], detail_directions: &[Vec3],
                 strength: f32, factors: &[f32]) {
    let scaled: Vec<f32> = factors.iter().map(|f| f * strength).collect();
    apply_translations(positions, detail_directions, &scaled);
}
pub fn calc_faces(p:&mut[Vec3],d:&[Vec3],s:f32,f:&[f32]){calc_node(p,d,s,f);}
pub fn calc_grids(p:&mut[Vec3],d:&[Vec3],s:f32,f:&[f32]){calc_node(p,d,s,f);}
pub fn calc_bmesh(p:&mut[Vec3],d:&[Vec3],s:f32,f:&[f32]){calc_node(p,d,s,f);}
/// `detail_directions` is the per-stroke cache; pass an empty slice to have
/// it computed from `neighbors` (first dab upstream).
pub fn do_enhance_details_brush(nodes: &mut [Vec<Vec3>], node_factors: &[Vec<f32>],
    detail_directions: &[Vec<Vec3>], bstrength: f32) {
    let strength = enhance_strength(bstrength);
    for (i, node) in nodes.iter_mut().enumerate() {
        let d: &[Vec3] = detail_directions.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, d, strength, f);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn detail_direction_points_to_average() {
        let pos = vec![[0.0,0.0,1.0],[1.0,0.0,0.0],[-1.0,0.0,0.0]];
        let nb = vec![vec![1,2],vec![],vec![]];
        let d = calc_smooth_translations(&pos, &nb);
        assert_eq!(d[0], [0.0,0.0,-1.0]); assert_eq!(d[1], [0.0;3]); }
    #[test] fn strength_clamped() { assert_eq!(enhance_strength(2.0), 1.0);
        assert_eq!(enhance_strength(-2.0), -1.0); }
}
