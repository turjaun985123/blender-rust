//! Clay strips: cube-tip clay along the stroke, z-profile and plane trim.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/clay_strips.cc";
pub const ORIGINAL_LINES: u32 = 467;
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
/// Brush-local frame: axes + origin (inverse transform applied upstream when
/// gathering local positions; axes here are the pre-inversion frame).
#[derive(Clone, Copy, Debug)]
pub struct LocalFrame { pub x: Vec3, pub y: Vec3, pub z: Vec3, pub origin: Vec3 }
/// x = cross(tip_normal, grab_delta); y = cross(tip_normal, x); z = tip_normal,
/// negated when not flipped so below-plane vertices get positive local z.
/// y is scaled by tip_scale_x in the scaled matrix upstream.
pub fn calc_local_matrix(tip_normal: Vec3, grab_delta: Vec3, plane_center: Vec3,
                         flip: bool, tip_scale_x: f32) -> LocalFrame {
    let x = normalize(cross(tip_normal, grab_delta));
    let y = scale(normalize(cross(tip_normal, x)), tip_scale_x);
    let mut z = normalize(tip_normal);
    if !flip { z = scale(z, -1.0); }
    LocalFrame { x, y, z, origin: plane_center }
}
/// Local coordinates of a point in the frame, divided by brush radius.
pub fn local_position(frame: &LocalFrame, p: Vec3, radius: f32) -> Vec3 {
    let d = sub(p, frame.origin);
    let inv = if radius != 0.0 { 1.0 / radius } else { 0.0 };
    [dot(d, normalize(frame.x)) * inv,
     dot(d, normalize(frame.y)) * inv,
     dot(d, frame.z) * inv]
}
/// factors *= max(0, z * (1-z)): parabolic profile, zero outside z in [0,1].
pub fn apply_z_axis_factors(z_positions: &[f32], factors: &mut [f32]) {
    for (f, &z) in factors.iter_mut().zip(z_positions) {
        *f *= (z * (1.0 - z)).max(0.0);
    }
}
/// Plane trim: vertices with local z above the threshold are ignored.
pub fn apply_plane_trim_factors(use_plane_trim: bool, plane_trim: f32,
                                z_positions: &[f32], factors: &mut [f32]) {
    if !use_plane_trim { return; }
    for (f, &z) in factors.iter_mut().zip(z_positions) {
        if z > plane_trim { *f = 0.0; }
    }
}
/// Node-mask sampling parameters: initial radius is radius*sqrt(2), plane
/// displaced by radius*plane_offset*(flip ? -1 : 1) along the normal; the
/// mask is empty when grab delta or plane normal is zero.
pub fn calc_node_mask_params(radius: f32, plane_offset: f32, flip: bool,
    grab_delta: Vec3, plane_normal: Vec3, plane_center: Vec3, scale_factor: f32)
    -> Option<(f32, Vec3)> {
    if is_zero(grab_delta) || is_zero(plane_normal) { return None; }
    let displace = radius * plane_offset * if flip { -1.0 } else { 1.0 };
    let center = add(plane_center, scale(plane_normal, scale_factor * displace));
    Some((radius * core::f32::consts::SQRT_2, center))
}
pub fn calc_node(positions: &mut [Vec3], offset: Vec3, local: &[Vec3],
                 factors_in: &[f32], use_plane_trim: bool, plane_trim: f32) {
    let z: Vec<f32> = local.iter().map(|p| p[2]).collect();
    let mut factors = factors_in.to_vec();
    apply_z_axis_factors(&z, &mut factors);
    apply_plane_trim_factors(use_plane_trim, plane_trim, &z, &mut factors);
    let translations = vec![offset; positions.len()];
    apply_translations(positions, &translations, &factors);
}
pub fn calc_faces(p:&mut[Vec3],o:Vec3,l:&[Vec3],f:&[f32],t:bool,pt:f32){calc_node(p,o,l,f,t,pt);}
pub fn calc_grids(p:&mut[Vec3],o:Vec3,l:&[Vec3],f:&[f32],t:bool,pt:f32){calc_node(p,o,l,f,t,pt);}
pub fn calc_bmesh(p:&mut[Vec3],o:Vec3,l:&[Vec3],f:&[f32],t:bool,pt:f32){calc_node(p,o,l,f,t,pt);}
/// offset = plane_normal * bstrength * radius. Returns false if grab is zero.
pub fn do_clay_strips_brush(nodes: &mut [Vec<Vec3>], node_local: &[Vec<Vec3>],
    node_factors: &[Vec<f32>], plane_normal: Vec3, bstrength: f32, radius: f32,
    grab_delta: Vec3, use_plane_trim: bool, plane_trim: f32) -> bool {
    if is_zero(grab_delta) { return false; }
    let offset = scale(plane_normal, bstrength * radius);
    for (i, node) in nodes.iter_mut().enumerate() {
        let l: &[Vec3] = node_local.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, offset, l, f, use_plane_trim, plane_trim);
    }
    true
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn z_profile() { let mut f = vec![1.0,1.0,1.0];
        apply_z_axis_factors(&[0.5, 1.5, 0.0], &mut f);
        assert_eq!(f, vec![0.25, 0.0, 0.0]); }
    #[test] fn trim() { let mut f = vec![1.0,1.0];
        apply_plane_trim_factors(true, 0.5, &[0.25,0.75], &mut f);
        assert_eq!(f, vec![1.0,0.0]); }
    #[test] fn degenerate_mask() {
        assert!(calc_node_mask_params(1.0,0.0,false,[0.0;3],[0.0,0.0,1.0],[0.0;3],1.0).is_none()); }
}
