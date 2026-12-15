//! Multires displacement eraser: move grid verts back to the limit surface.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/multires_displacement_eraser.cc";
pub const ORIGINAL_LINES: u32 = 112;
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

/// translations = limit_position - position, scaled by factors * strength;
/// strength = min(bstrength, 1). Limit positions are evaluated from the
/// subdivision surface upstream (stand-in input here).
pub fn eraser_strength(bstrength: f32) -> f32 { bstrength.min(1.0) }
pub fn calc_node(positions: &mut [Vec3], limit_positions: &[Vec3],
                 strength: f32, factors: &[f32]) {
    let translations: Vec<Vec3> = positions.iter().enumerate().map(|(i, &p)| {
        sub(limit_positions.get(i).copied().unwrap_or(p), p)
    }).collect();
    let scaled: Vec<f32> = factors.iter().map(|f| f * strength).collect();
    apply_translations(positions, &translations, &scaled);
}
/// Grids only upstream.
pub fn do_displacement_eraser_brush(nodes: &mut [Vec<Vec3>],
    node_limit_positions: &[Vec<Vec3>], node_factors: &[Vec<f32>],
    bstrength: f32) {
    let strength = eraser_strength(bstrength);
    for (i, node) in nodes.iter_mut().enumerate() {
        let limit: &[Vec3] = node_limit_positions.get(i)
            .map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, limit, strength, f);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn erases_toward_limit() {
        let mut p = vec![[0.0,0.0,2.0]];
        calc_node(&mut p, &[[0.0,0.0,0.0]], eraser_strength(0.5), &[1.0]);
        assert_eq!(p[0], [0.0,0.0,1.0]);
        assert_eq!(eraser_strength(2.0), 1.0); }
}
