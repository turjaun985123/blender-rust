//! Layer brush: capped-height displacement from a base, persistent or per-stroke.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/layer.cc";
pub const ORIGINAL_LINES: u32 = 595;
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
pub struct LayerLocalData {
    pub persistent_positions: Vec<Vec3>, pub persistent_normals: Vec<Vec3>,
    pub positions: Vec<Vec3>, pub local_positions: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>, pub masks: Vec<f32>,
    pub displacement_factors: Vec<f32>, pub translations: Vec<Vec3>,
}
/// disp += factor * strength * (1.05 - |disp|): approaches the cap
/// asymptotically, the 1.05 lets it reach full height.
pub fn offset_displacement_factors(displacement: &mut [f32], factors: &[f32],
                                   strength: f32) {
    for (d, &f) in displacement.iter_mut().zip(factors) {
        *d += f * strength * (1.05 - d.abs());
    }
}
/// Persistent-base invert: reset height toward 0.
pub fn reset_displacement_factors(displacement: &mut [f32], factors: &[f32],
                                  strength: f32) {
    for (d, &f) in displacement.iter_mut().zip(factors) {
        *d += (f * strength * *d).abs() * if *d > 0.0 { -1.0 } else { 1.0 };
    }
}
/// Clamp to [-1,1], or to +/-(1-mask) when masks are present.
pub fn clamp_displacement_factors(displacement: &mut [f32], masks: &[f32]) {
    if masks.is_empty() {
        for d in displacement.iter_mut() { *d = d.clamp(-1.0, 1.0); }
    } else {
        for (d, &m) in displacement.iter_mut().zip(masks) {
            let limit = 1.0 - m;
            *d = d.clamp(-limit, limit);
        }
    }
}
/// translation = (base_pos + base_normal * height * disp - pos) * factor.
pub fn calc_translations(base_positions: &[Vec3], base_normals: &[Vec3],
    positions: &[Vec3], displacement: &[f32], factors: &[f32],
    height: f32) -> Vec<Vec3> {
    positions.iter().enumerate().map(|(i, &p)| {
        let base = base_positions.get(i).copied().unwrap_or(p);
        let normal = base_normals.get(i).copied().unwrap_or([0.0; 3]);
        let disp = displacement.get(i).copied().unwrap_or(0.0);
        let target = add(base, scale(normal, height * disp));
        scale(sub(target, p), factors.get(i).copied().unwrap_or(0.0))
    }).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerMode { Offset, ResetPersistent }
/// One node: update displacement factors, clamp, then move toward the
/// displaced base. `displacement` persists across dabs (stroke cache or
/// persistent attribute upstream).
pub fn calc_node(positions: &mut [Vec3], base_positions: &[Vec3],
    base_normals: &[Vec3], displacement: &mut [f32], factors: &[f32],
    masks: &[f32], strength: f32, height: f32, mode: LayerMode) {
    match mode {
        LayerMode::Offset => offset_displacement_factors(displacement, factors, strength),
        LayerMode::ResetPersistent =>
            reset_displacement_factors(displacement, factors, strength),
    }
    clamp_displacement_factors(displacement, masks);
    let translations = calc_translations(base_positions, base_normals, positions,
                                         displacement, factors, height);
    let ones = vec![1.0; positions.len()];
    apply_translations(positions, &translations, &ones);
}
pub fn calc_faces(p:&mut[Vec3],bp:&[Vec3],bn:&[Vec3],d:&mut[f32],f:&[f32],m:&[f32],
                  s:f32,h:f32,mode:LayerMode){calc_node(p,bp,bn,d,f,m,s,h,mode);}
pub fn calc_grids(p:&mut[Vec3],bp:&[Vec3],bn:&[Vec3],d:&mut[f32],f:&[f32],m:&[f32],
                  s:f32,h:f32,mode:LayerMode){calc_node(p,bp,bn,d,f,m,s,h,mode);}
pub fn calc_bmesh(p:&mut[Vec3],bp:&[Vec3],bn:&[Vec3],d:&mut[f32],f:&[f32],m:&[f32],
                  s:f32,h:f32,mode:LayerMode){calc_node(p,bp,bn,d,f,m,s,h,mode);}
/// Persistent base is used only when the brush flag is set and both
/// persistent position/normal attributes exist upstream.
pub fn use_persistent_base(brush_persistent: bool, has_positions: bool,
                           has_normals: bool) -> bool {
    brush_persistent && has_positions && has_normals
}
pub fn do_layer_brush(nodes: &mut [Vec<Vec3>], node_base_pos: &[Vec<Vec3>],
    node_base_normals: &[Vec<Vec3>], node_displacement: &mut [Vec<f32>],
    node_factors: &[Vec<f32>], node_masks: &[Vec<f32>],
    strength: f32, height: f32, mode: LayerMode) {
    for i in 0..nodes.len() {
        let bp: &[Vec3] = node_base_pos.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let bn: &[Vec3] = node_base_normals.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let m: &[f32] = node_masks.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        if let Some(disp) = node_displacement.get_mut(i) {
            calc_node(&mut nodes[i], bp, bn, disp, f, m, strength, height, mode);
        }
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn offset_approaches_cap() {
        let mut d = vec![0.0];
        offset_displacement_factors(&mut d, &[1.0], 1.0);
        assert!((d[0] - 1.05).abs() < 1e-6);
        clamp_displacement_factors(&mut d, &[]);
        assert_eq!(d[0], 1.0); }
    #[test] fn mask_limits_height() {
        let mut d = vec![1.0];
        clamp_displacement_factors(&mut d, &[0.75]);
        assert_eq!(d[0], 0.25); }
    #[test] fn reset_toward_zero() {
        let mut d = vec![0.8];
        reset_displacement_factors(&mut d, &[1.0], 0.5);
        assert!((d[0] - 0.4).abs() < 1e-6); }
}
