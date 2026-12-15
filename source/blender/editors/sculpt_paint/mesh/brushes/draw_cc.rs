//! Draw/nudge/gravity: uniform offset displacement scaled by factors.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/draw.cc";
pub const ORIGINAL_LINES: u32 = 295;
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

pub fn translations_from_offset(offset: Vec3, count: usize) -> Vec<Vec3> {
    vec![offset; count]
}
pub fn calc_node(positions: &mut [Vec3], offset: Vec3, factors: &[f32]) {
    let translations = translations_from_offset(offset, positions.len());
    apply_translations(positions, &translations, factors);
}
pub fn calc_faces(p:&mut[Vec3],o:Vec3,f:&[f32]){calc_node(p,o,f);}
pub fn calc_grids(p:&mut[Vec3],o:Vec3,f:&[f32]){calc_node(p,o,f);}
pub fn calc_bmesh(p:&mut[Vec3],o:Vec3,f:&[f32]){calc_node(p,o,f);}
pub fn offset_positions(kind: PbvhKind, nodes: &mut [Vec<Vec3>],
                        node_factors: &[Vec<f32>], offset: Vec3) {
    let _ = kind;
    for (node, factors) in nodes.iter_mut().zip(node_factors) {
        calc_node(node, offset, factors);
    }
}
/// offset = effective (tilt-adjusted) normal * radius * scale * bstrength.
pub fn draw_offset(effective_normal: Vec3, radius: f32, scale_factor: f32,
                   bstrength: f32) -> Vec3 {
    scale(effective_normal, radius * scale_factor * bstrength)
}
pub fn do_draw_brush(nodes: &mut [Vec<Vec3>], nf: &[Vec<f32>], effective_normal: Vec3,
                     radius: f32, scale_factor: f32, bstrength: f32) {
    offset_positions(PbvhKind::Mesh, nodes, nf,
                     draw_offset(effective_normal, radius, scale_factor, bstrength));
}
/// offset = cross(cross(normal, grab_delta), normal) * bstrength: the grab
/// delta projected onto the tangent plane.
pub fn nudge_offset(sculpt_normal: Vec3, grab_delta: Vec3, bstrength: f32) -> Vec3 {
    scale(cross(cross(sculpt_normal, grab_delta), sculpt_normal), bstrength)
}
pub fn do_nudge_brush(nodes: &mut [Vec<Vec3>], nf: &[Vec<f32>], sculpt_normal: Vec3,
                      grab_delta: Vec3, bstrength: f32) {
    offset_positions(PbvhKind::Mesh, nodes, nf,
                     nudge_offset(sculpt_normal, grab_delta, bstrength));
}
/// offset = gravity_direction * -radius^2 * scale * gravity_factor.
pub fn gravity_offset(gravity_direction: Vec3, radius_squared: f32, scale_factor: f32,
                      gravity_factor: f32) -> Vec3 {
    scale(gravity_direction, -radius_squared * scale_factor * gravity_factor)
}
pub fn do_gravity_brush(nodes: &mut [Vec<Vec3>], nf: &[Vec<f32>], gravity_direction: Vec3,
                        radius_squared: f32, scale_factor: f32, gravity_factor: f32) {
    offset_positions(PbvhKind::Mesh, nodes, nf,
        gravity_offset(gravity_direction, radius_squared, scale_factor, gravity_factor));
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn draw_offset_math() {
        assert_eq!(draw_offset([0.0,0.0,1.0],2.0,0.5,0.25), [0.0,0.0,0.25]); }
    #[test] fn nudge_is_tangential() {
        assert_eq!(nudge_offset([0.0,0.0,1.0],[1.0,0.0,9.0],2.0), [2.0,0.0,0.0]); }
    #[test] fn gravity_sign() {
        assert_eq!(gravity_offset([0.0,0.0,-1.0],4.0,1.0,0.5), [0.0,0.0,2.0]); }
}
