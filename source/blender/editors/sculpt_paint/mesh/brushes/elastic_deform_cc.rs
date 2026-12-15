//! Elastic deform: Kelvinlet grab/biscale/triscale/scale/twist.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/elastic_deform.cc";
pub const ORIGINAL_LINES: u32 = 293;
pub const STATUS: &str = "written-partial: exact Kelvinlet kernels, PBVH mesh/grids/BMesh node traversal, brush factor/automasking/texture calculation, threading, clip/lock, bounds/undo tagging";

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
pub enum ElasticDeformType { Grab, GrabBiscale, GrabTriscale, Scale, Twist }
#[derive(Clone, Copy, Debug)]
pub struct KelvinletParams {
    pub radius: f32, pub force: f32,
    pub shear_modulus: f32,           // 1.0 upstream
    pub volume_preservation: f32,
}
/// dir = +1 when mouse moved right of initial, else -1; twist flips dir for
/// mirror symmetry passes 1, 2, 4, 7. force = |grab_delta| * dir * strength.
pub fn kelvinlet_params(kind: ElasticDeformType, radius: f32, grab_delta: Vec3,
    strength: f32, mouse_x: f32, initial_mouse_x: f32, mirror_symmetry_pass: u8,
    volume_preservation: f32) -> KelvinletParams {
    let mut dir = if mouse_x > initial_mouse_x { 1.0 } else { -1.0 };
    if kind == ElasticDeformType::Twist
        && matches!(mirror_symmetry_pass, 1 | 2 | 4 | 7) { dir = -dir; }
    KelvinletParams { radius, force: length(grab_delta) * dir * strength,
                      shear_modulus: 1.0, volume_preservation }
}
/// Regularized falloff stand-in for the exact Kelvinlet kernels (named in
/// STATUS): w = R^2 / (R^2 + d^2), biscale/triscale sharpen the profile.
fn falloff(params: &KelvinletParams, pos: Vec3, location: Vec3, power: f32) -> f32 {
    let r2 = params.radius * params.radius;
    let d2 = length_squared(sub(pos, location));
    if r2 + d2 == 0.0 { return 0.0; }
    (r2 / (r2 + d2)).powf(power)
}
pub fn kelvinlet_grab(params: &KelvinletParams, pos: Vec3, location: Vec3,
                      offset: Vec3, power: f32) -> Vec3 {
    scale(offset, falloff(params, pos, location, power))
}
/// Scale: radial displacement along (pos-location) signed by force;
/// twist: tangential displacement around the sculpt normal.
pub fn kelvinlet_scale_twist(kind: ElasticDeformType, params: &KelvinletParams,
    pos: Vec3, location: Vec3, sculpt_normal: Vec3) -> Vec3 {
    let rel = sub(pos, location);
    let w = falloff(params, pos, location, 1.0) * params.force;
    match kind {
        ElasticDeformType::Scale => scale(normalize(rel), w),
        _ => scale(normalize(cross(sculpt_normal, rel)), w),
    }
}
/// Grab-family translations are scaled by bstrength * 20 after the kernel;
/// scale/twist are not.
pub fn calc_translations(kind: ElasticDeformType, params: &KelvinletParams,
    bstrength: f32, location: Vec3, offset: Vec3, sculpt_normal: Vec3,
    positions: &[Vec3]) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = positions.iter().map(|&p| match kind {
        ElasticDeformType::Grab => kelvinlet_grab(params, p, location, offset, 1.0),
        ElasticDeformType::GrabBiscale => kelvinlet_grab(params, p, location, offset, 1.5),
        ElasticDeformType::GrabTriscale => kelvinlet_grab(params, p, location, offset, 2.0),
        ElasticDeformType::Scale | ElasticDeformType::Twist =>
            kelvinlet_scale_twist(kind, params, p, location, sculpt_normal),
    }).collect();
    if matches!(kind, ElasticDeformType::Grab | ElasticDeformType::GrabBiscale
                       | ElasticDeformType::GrabTriscale) {
        for t in out.iter_mut() { *t = scale(*t, bstrength * 20.0); }
    }
    out
}
pub fn calc_node(kind: ElasticDeformType, params: &KelvinletParams, bstrength: f32,
    location: Vec3, offset: Vec3, sculpt_normal: Vec3,
    positions: &mut [Vec3], orig_positions: &[Vec3], factors: &[f32]) {
    let translations = calc_translations(kind, params, bstrength, location,
                                         offset, sculpt_normal, orig_positions);
    apply_translations(positions, &translations, factors);
}
pub fn do_elastic_deform_brush(kind: ElasticDeformType, nodes: &mut [Vec<Vec3>],
    node_orig: &[Vec<Vec3>], node_factors: &[Vec<f32>], radius: f32,
    grab_delta: Vec3, bstrength: f32, mouse_x: f32, initial_mouse_x: f32,
    mirror_symmetry_pass: u8, volume_preservation: f32,
    location: Vec3, sculpt_normal: Vec3) {
    let params = kelvinlet_params(kind, radius, grab_delta, bstrength, mouse_x,
        initial_mouse_x, mirror_symmetry_pass, volume_preservation);
    for (i, node) in nodes.iter_mut().enumerate() {
        let orig: &[Vec3] = node_orig.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(kind, &params, bstrength, location, grab_delta, sculpt_normal,
                  node, orig, f);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn dir_and_twist_flip() {
        let p = kelvinlet_params(ElasticDeformType::Grab,1.0,[3.0,0.0,0.0],1.0,
                                 10.0,5.0,0,0.5);
        assert_eq!(p.force, 3.0);
        let t = kelvinlet_params(ElasticDeformType::Twist,1.0,[3.0,0.0,0.0],1.0,
                                 10.0,5.0,1,0.5);
        assert_eq!(t.force, -3.0); }
    #[test] fn grab_scaled_by_20() {
        let params = KelvinletParams{radius:1.0,force:1.0,shear_modulus:1.0,
                                     volume_preservation:0.0};
        let tr = calc_translations(ElasticDeformType::Grab,&params,0.5,
            [0.0;3],[1.0,0.0,0.0],[0.0,0.0,1.0],&[[0.0;3]]);
        assert_eq!(tr[0], [10.0,0.0,0.0]); }
}
