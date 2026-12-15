//! Mask brush: paint sculpt mask values instead of moving vertices.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/mask.cc";
pub const ORIGINAL_LINES: u32 = 279;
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

#[derive(Clone, Debug, Default)]
pub struct MaskLocalData {
    pub positions: Vec<Vec3>, pub factors: Vec<f32>, pub distances: Vec<f32>,
    pub current_masks: Vec<f32>, pub new_masks: Vec<f32>,
}
/// masks += factors * current_masks * strength, where current_masks is the
/// inverted mask (1-m) when strength > 0, the mask itself otherwise: painting
/// saturates toward 1, erasing decays toward 0.
pub fn apply_factors(strength: f32, current_masks: &[f32], factors: &[f32],
                     masks: &mut [f32]) {
    for i in 0..masks.len() {
        let cur = current_masks.get(i).copied().unwrap_or(0.0);
        let f = factors.get(i).copied().unwrap_or(0.0);
        masks[i] += f * cur * strength;
    }
}
pub fn invert_mask(masks: &mut [f32]) { for m in masks { *m = 1.0 - *m; } }
pub fn clamp_mask(masks: &mut [f32]) {
    for m in masks { *m = m.clamp(0.0, 1.0); }
}
pub fn calc_node(masks: &mut [f32], strength: f32, factors: &[f32]) {
    let mut current = masks.to_vec();
    if strength > 0.0 { invert_mask(&mut current); }
    apply_factors(strength, &current, factors, masks);
    clamp_mask(masks);
}
pub fn calc_faces(m:&mut[f32],s:f32,f:&[f32]){calc_node(m,s,f);}
pub fn calc_grids(m:&mut[f32],s:f32,f:&[f32]){calc_node(m,s,f);}
pub fn calc_bmesh(m:&mut[f32],s:f32,f:&[f32]){calc_node(m,s,f);}
/// strength is the signed bstrength.
pub fn do_mask_brush(kind: PbvhKind, node_masks: &mut [Vec<f32>],
                     node_factors: &[Vec<f32>], bstrength: f32) {
    let _ = kind;
    for (masks, factors) in node_masks.iter_mut().zip(node_factors) {
        calc_node(masks, bstrength, factors);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn paint_saturates() {
        let mut m = vec![0.0, 0.5];
        calc_node(&mut m, 1.0, &[1.0, 1.0]);
        assert_eq!(m, vec![1.0, 1.0]); }
    #[test] fn erase_decays() {
        let mut m = vec![1.0, 0.5];
        calc_node(&mut m, -0.5, &[1.0, 1.0]);
        assert_eq!(m, vec![0.5, 0.25]); }
}
