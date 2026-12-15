//! Snake hook: grab with pinch, rake rotation, optional elastic (Kelvinlet) deform.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/snake_hook.cc";
pub const ORIGINAL_LINES: u32 = 428;
pub const STATUS: &str = "written-partial: exact Kelvinlet triscale kernel and rake quaternion, PBVH mesh/grids/BMesh node traversal, brush factor/automasking/texture calculation, threading, clip/lock, bounds/undo tagging";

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

#[derive(Clone, Copy, Debug, Default)]
pub struct SculptProjectVector {
    pub plane: Vec3, pub len_sq: f32, pub len_sq_inv_neg: f32, pub is_valid: bool,
}
/// Cache -1/|plane|^2; valid when len_sq > FLT_EPSILON.
pub fn sculpt_project_v3_cache_init(plane: Vec3) -> SculptProjectVector {
    let len_sq = length_squared(plane);
    let is_valid = len_sq > f32::EPSILON;
    SculptProjectVector { plane, len_sq, is_valid,
        len_sq_inv_neg: if is_valid { -1.0 / len_sq } else { 0.0 } }
}
/// r_vec += plane * dot(vec, plane) * len_sq_inv_neg (project off plane dir).
pub fn sculpt_project_v3(spvc: &SculptProjectVector, vec: Vec3, r_vec: &mut Vec3) {
    *r_vec = add(*r_vec, scale(spvc.plane, dot(vec, spvc.plane) * spvc.len_sq_inv_neg));
}
/// Rake rotation stand-in: rotate (v-center) about `axis` by angle*factor.
/// Upstream uses a quaternion power of the rake rotation.
pub fn sculpt_rake_rotate(axis: Vec3, angle: f32, center: Vec3, v: Vec3,
                         factor: f32) -> Vec3 {
    let rotated = add(rotate_axis(sub(v, center), normalize(axis), angle * factor),
                      center);
    sub(rotated, v)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FalloffShape { Sphere, Tube }
/// Pinch influence; skipped when crease_pinch_factor == 0.5.
/// pinch = 2*(0.5-factor)*|grab_delta|/radius; positive pinch fades by
/// min(1, |delta|/radius)^2 so close verts are not pinched to nothing.
pub fn calc_pinch_influence(crease_pinch_factor: f32, radius: f32,
    grab_delta: Vec3, spvc: &SculptProjectVector, shape: FalloffShape,
    view_normal: Vec3, location: Vec3, positions: &[Vec3], factors: &[f32],
    translations: &mut [Vec3]) {
    if crease_pinch_factor == 0.5 { return; }
    let pinch = 2.0 * (0.5 - crease_pinch_factor) * length(grab_delta) / radius;
    for i in 0..positions.len() {
        let mut delta = sub(positions[i], location);
        if shape == FalloffShape::Tube {
            let n = normalize(view_normal);
            delta = sub(delta, scale(n, dot(delta, n)));
        }
        delta = add(delta, grab_delta);
        sculpt_project_v3(spvc, delta, &mut delta);
        let delta_init = delta;
        let mut pinch_fade = pinch * factors.get(i).copied().unwrap_or(0.0);
        if pinch > 0.0 {
            let t = (length(delta) / radius).min(1.0);
            pinch_fade *= t * t;
        }
        delta = scale(delta, 1.0 + pinch_fade);
        translations[i] = add(translations[i], sub(delta_init, delta));
    }
}
pub fn calc_rake_rotation_influence(axis: Vec3, angle: f32, location: Vec3,
    positions: &[Vec3], factors: &[f32], translations: &mut [Vec3]) {
    for i in 0..positions.len() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        translations[i] = add(translations[i],
            sculpt_rake_rotate(axis, angle, location, positions[i], f));
    }
}
/// Elastic deform: Kelvinlet grab-triscale with params (radius, bstrength,
/// 1.0, 0.4); kernel approximated by a regularized falloff (STATUS), result
/// scaled by factors (which were scaled by bstrength*20 upstream).
pub fn calc_kelvinet_translation(radius: f32, location: Vec3,
    positions: &[Vec3], factors: &[f32], translations: &mut [Vec3]) {
    let r2 = radius * radius;
    for i in 0..positions.len() {
        let d2 = length_squared(sub(positions[i], location));
        let w = if r2 + d2 > 0.0 { (r2 / (r2 + d2)).powf(2.0) } else { 0.0 };
        translations[i] = scale(translations[i],
            w * factors.get(i).copied().unwrap_or(0.0));
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnakeHookDeformType { Falloff, Elastic }
pub struct SnakeHookParams {
    pub grab_delta: Vec3, pub location: Vec3, pub radius: f32,
    pub bstrength: f32, pub crease_pinch_factor: f32,
    pub shape: FalloffShape, pub view_normal: Vec3,
    pub deform: SnakeHookDeformType,
    pub rake: Option<(Vec3, f32)>, // axis, angle
}
pub fn calc_node(positions: &mut [Vec3], factors: &[f32], params: &SnakeHookParams) {
    let spvc = sculpt_project_v3_cache_init(params.grab_delta);
    let mut translations = vec![params.grab_delta; positions.len()];
    if params.deform == SnakeHookDeformType::Elastic {
        // Factors scaled by bstrength*20 upstream for the elastic path.
        let scaled: Vec<f32> = factors.iter()
            .map(|f| f * params.bstrength * 20.0).collect();
        calc_kelvinet_translation(params.radius, params.location, positions,
                                  &scaled, &mut translations);
        let ones = vec![1.0; positions.len()];
        apply_translations(positions, &translations, &ones);
        return;
    }
    for (t, &f) in translations.iter_mut().zip(factors) { *t = scale(*t, f); }
    calc_pinch_influence(params.crease_pinch_factor, params.radius,
        params.grab_delta, &spvc, params.shape, params.view_normal,
        params.location, positions, factors, &mut translations);
    if let Some((axis, angle)) = params.rake {
        calc_rake_rotation_influence(axis, angle, params.location, positions,
                                     factors, &mut translations);
    }
    let ones = vec![1.0; positions.len()];
    apply_translations(positions, &translations, &ones);
}
pub fn calc_faces(p:&mut[Vec3],f:&[f32],pr:&SnakeHookParams){calc_node(p,f,pr);}
pub fn calc_grids(p:&mut[Vec3],f:&[f32],pr:&SnakeHookParams){calc_node(p,f,pr);}
pub fn calc_bmesh(p:&mut[Vec3],f:&[f32],pr:&SnakeHookParams){calc_node(p,f,pr);}
/// bstrength >= 0 upstream; grab_delta from grab_delta_get.
pub fn do_snake_hook_brush(nodes: &mut [Vec<Vec3>], node_factors: &[Vec<f32>],
                           params: &SnakeHookParams) {
    debug_assert!(params.bstrength >= 0.0);
    for (node, factors) in nodes.iter_mut().zip(node_factors) {
        calc_node(node, factors, params);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn project_cache() {
        let spvc = sculpt_project_v3_cache_init([2.0,0.0,0.0]);
        assert!(spvc.is_valid && spvc.len_sq_inv_neg == -0.25);
        let mut v = [1.0,1.0,0.0];
        sculpt_project_v3(&spvc, v, &mut v);
        assert_eq!(v, [0.0,1.0,0.0]); }
    #[test] fn pinch_half_is_noop() {
        let spvc = sculpt_project_v3_cache_init([1.0,0.0,0.0]);
        let mut tr = vec![[0.0;3]];
        calc_pinch_influence(0.5,1.0,[1.0,0.0,0.0],&spvc,FalloffShape::Sphere,
            [0.0,0.0,1.0],[0.0;3],&[[1.0,0.0,0.0]],&[1.0],&mut tr);
        assert_eq!(tr[0], [0.0;3]); }
}
