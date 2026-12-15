//! Crease/blob: pinch toward (or relax away from) the brush center plus normal offset.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/crease.cc";
pub const ORIGINAL_LINES: u32 = 357;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FalloffShape { Sphere, Tube }
/// Project translations onto the plane perpendicular to `normal`.
pub fn project_translations(translations: &mut [Vec3], normal: Vec3) {
    let n = normalize(normal);
    for t in translations.iter_mut() { *t = sub(*t, scale(n, dot(*t, n))); }
}
pub fn translations_from_position(positions: &[Vec3], location: Vec3) -> Vec<Vec3> {
    positions.iter().map(|&p| sub(location, p)).collect()
}
pub fn add_offset_to_translations(translations: &mut [Vec3], factors: &[f32], offset: Vec3) {
    for (t, &f) in translations.iter_mut().zip(factors) { *t = add(*t, scale(offset, f)); }
}
/// crease_correction = pinch_factor^2 / alpha^2 (alpha>0);
/// strength = |bstrength| * correction * (blob ? -1 : 1), so crease always
/// pinches and blob always relaxes even when draw direction is negative.
/// offset = sculpt_normal * scale * radius * bstrength (signed).
pub fn crease_params(sculpt_normal: Vec3, scale_factor: f32, radius: f32, bstrength: f32,
    pinch_factor: f32, brush_alpha: f32, invert_strength: bool) -> (Vec3, f32) {
    let offset = scale(sculpt_normal, scale_factor * radius * bstrength);
    let mut correction = pinch_factor * pinch_factor;
    if brush_alpha > 0.0 { correction /= brush_alpha * brush_alpha; }
    let strength = bstrength.abs() * correction * if invert_strength { -1.0 } else { 1.0 };
    (offset, strength)
}
pub fn calc_node(positions: &mut [Vec3], location: Vec3, view_normal: Vec3,
    sculpt_normal: Vec3, shape: FalloffShape, offset: Vec3, strength: f32,
    factors: &[f32]) {
    let mut translations = translations_from_position(positions, location);
    if shape == FalloffShape::Tube {
        project_translations(&mut translations, view_normal);
    }
    for (t, &f) in translations.iter_mut().zip(factors) { *t = scale(*t, f * strength); }
    project_translations(&mut translations, sculpt_normal);
    add_offset_to_translations(&mut translations, factors, offset);
    let ones = vec![1.0; positions.len()];
    apply_translations(positions, &translations, &ones);
}
pub fn calc_faces(p:&mut[Vec3],l:Vec3,v:Vec3,s:Vec3,sh:FalloffShape,o:Vec3,st:f32,f:&[f32])
    { calc_node(p,l,v,s,sh,o,st,f); }
pub fn calc_grids(p:&mut[Vec3],l:Vec3,v:Vec3,s:Vec3,sh:FalloffShape,o:Vec3,st:f32,f:&[f32])
    { calc_node(p,l,v,s,sh,o,st,f); }
pub fn calc_bmesh(p:&mut[Vec3],l:Vec3,v:Vec3,s:Vec3,sh:FalloffShape,o:Vec3,st:f32,f:&[f32])
    { calc_node(p,l,v,s,sh,o,st,f); }
pub fn do_crease_or_blob_brush(nodes: &mut [Vec<Vec3>], node_factors: &[Vec<f32>],
    location: Vec3, view_normal: Vec3, sculpt_normal: Vec3, shape: FalloffShape,
    scale_factor: f32, radius: f32, bstrength: f32, pinch_factor: f32,
    brush_alpha: f32, invert_strength: bool) {
    let (offset, strength) = crease_params(sculpt_normal, scale_factor, radius,
        bstrength, pinch_factor, brush_alpha, invert_strength);
    for (node, factors) in nodes.iter_mut().zip(node_factors) {
        calc_node(node, location, view_normal, sculpt_normal, shape, offset, strength, factors);
    }
}
pub fn do_crease_brush(nodes: &mut [Vec<Vec3>], nf: &[Vec<f32>], l: Vec3, v: Vec3,
    s: Vec3, sh: FalloffShape, sc: f32, r: f32, b: f32, pf: f32, a: f32) {
    do_crease_or_blob_brush(nodes, nf, l, v, s, sh, sc, r, b, pf, a, false);
}
pub fn do_blob_brush(nodes: &mut [Vec<Vec3>], nf: &[Vec<f32>], l: Vec3, v: Vec3,
    s: Vec3, sh: FalloffShape, sc: f32, r: f32, b: f32, pf: f32, a: f32) {
    do_crease_or_blob_brush(nodes, nf, l, v, s, sh, sc, r, b, pf, a, true);
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn correction_and_sign() {
        let (_, s) = crease_params([0.0,0.0,1.0],1.0,1.0,-0.5,0.5,0.5,false);
        assert_eq!(s, 0.5); // |b| * (0.25/0.25)
        let (_, s2) = crease_params([0.0,0.0,1.0],1.0,1.0,-0.5,0.5,0.5,true);
        assert_eq!(s2, -0.5); }
    #[test] fn pinches_toward_center_in_plane() {
        let mut p = vec![[1.0,0.0,0.0]];
        calc_node(&mut p,[0.0;3],[0.0,0.0,1.0],[0.0,0.0,1.0],
                  FalloffShape::Sphere,[0.0;3],0.5,&[1.0]);
        assert_eq!(p[0], [0.5,0.0,0.0]); }
}
