//! Smooth mask brush: iterated neighbour-average smoothing of mask values.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/smooth_mask.cc";
pub const ORIGINAL_LINES: u32 = 341;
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

pub const MAX_ITERATIONS: i32 = 4;
/// Same strength split as the smooth brush: full passes plus fractional last.
pub fn iteration_strengths(strength: f32) -> Vec<f32> {
    let clamped = strength.min(1.0);
    let count = (clamped * MAX_ITERATIONS as f32) as usize;
    let last = MAX_ITERATIONS as f32
        * (clamped - count as f32 / MAX_ITERATIONS as f32);
    let mut result = vec![1.0; count];
    result.push(last);
    result
}
#[derive(Clone, Debug, Default)]
pub struct SmoothMaskLocalData {
    pub positions: Vec<Vec3>, pub local_positions: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>,
    pub new_masks: Vec<f32>, pub neighbor_offsets: Vec<i32>,
    pub neighbor_data: Vec<i32>,
}
/// Neighbour-average mask values (isolated verts keep their mask).
pub fn mask_averages(masks: &[f32], neighbors: &[Vec<usize>]) -> Vec<f32> {
    masks.iter().enumerate().map(|(i, &m)| {
        let ns: &[usize] = neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let valid: Vec<f32> = ns.iter()
            .filter_map(|&j| masks.get(j).copied()).collect();
        if valid.is_empty() { m }
        else { valid.iter().sum::<f32>() / valid.len() as f32 }
    }).collect()
}
/// mix: mask = interpolate(mask, average, factor), then clamp to [0,1].
pub fn mix_new_masks(averages: &[f32], factors: &[f32], masks: &mut [f32]) {
    for i in 0..masks.len() {
        let avg = averages.get(i).copied().unwrap_or(masks[i]);
        let f = factors.get(i).copied().unwrap_or(0.0);
        masks[i] += (avg - masks[i]) * f;
    }
}
pub fn clamp_mask(masks: &mut [f32]) {
    for m in masks { *m = m.clamp(0.0, 1.0); }
}
/// One pass from a snapshot of the masks.
pub fn smooth_mask_pass(masks: &mut [f32], neighbors: &[Vec<usize>],
                        strength: f32, factors: &[f32]) {
    let averages = mask_averages(masks, neighbors);
    let scaled: Vec<f32> = factors.iter().map(|f| f * strength).collect();
    mix_new_masks(&averages, &scaled, masks);
    clamp_mask(masks);
}
pub fn apply_masks_faces(m:&mut[f32],nb:&[Vec<usize>],s:f32,f:&[f32])
    {smooth_mask_pass(m,nb,s,f);}
pub fn calc_grids(m:&mut[f32],nb:&[Vec<usize>],s:f32,f:&[f32])
    {smooth_mask_pass(m,nb,s,f);}
pub fn calc_bmesh(m:&mut[f32],nb:&[Vec<usize>],s:f32,f:&[f32])
    {smooth_mask_pass(m,nb,s,f);}
pub fn do_smooth_mask_brush(kind: PbvhKind, node_masks: &mut [Vec<f32>],
    node_neighbors: &[Vec<Vec<usize>>], node_factors: &[Vec<f32>],
    brush_strength: f32) {
    let _ = kind;
    for strength in iteration_strengths(brush_strength) {
        for (i, masks) in node_masks.iter_mut().enumerate() {
            let nb: &[Vec<usize>] = node_neighbors.get(i)
                .map(|v| v.as_slice()).unwrap_or(&[]);
            let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
            smooth_mask_pass(masks, nb, strength, f);
        }
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn strength_split() {
        assert_eq!(iteration_strengths(0.75), vec![1.0,1.0,1.0,0.0]); }
    #[test] fn mask_smooths_and_clamps() {
        let mut m = vec![1.0, 0.0, 0.0];
        let nb = vec![vec![1,2],vec![],vec![]];
        smooth_mask_pass(&mut m, &nb, 1.0, &[1.0,1.0,1.0]);
        assert_eq!(m, vec![0.0,0.0,0.0]); }
}
