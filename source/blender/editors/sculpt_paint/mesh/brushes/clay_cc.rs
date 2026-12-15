//! Clay brush: pull vertices toward an offset brush plane.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/clay.cc";
pub const ORIGINAL_LINES: u32 = 305;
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

pub type Plane = [f32; 4]; // unit normal xyz, d with dot(n,p)+d = side
pub fn plane_from_point_normal(point: Vec3, normal: Vec3) -> Plane {
    [normal[0], normal[1], normal[2], -dot(normal, point)]
}
pub fn plane_point_side(plane: Plane, p: Vec3) -> f32 {
    plane[0]*p[0] + plane[1]*p[1] + plane[2]*p[2] + plane[3]
}
/// Translation to the closest point on the plane: normal * -side.
pub fn calc_closest_to_plane(plane: Plane, positions: &[Vec3]) -> Vec<Vec3> {
    let n = [plane[0], plane[1], plane[2]];
    positions.iter().map(|&p| scale(n, -plane_point_side(plane, p))).collect()
}
/// displace = |initial_radius * plane_offset|, negated when bstrength < 0;
/// plane center = location + normal * scale * displace; strength = |bstrength|.
pub fn clay_plane(location: Vec3, plane_normal: Vec3, initial_radius: f32,
                  plane_offset: f32, scale_factor: f32, bstrength: f32) -> (Plane, f32) {
    let mut displace = (initial_radius.abs() * plane_offset).abs();
    if bstrength < 0.0 { displace = -displace; }
    let center = add(location, scale(plane_normal, scale_factor * displace));
    (plane_from_point_normal(center, plane_normal), bstrength.abs())
}
pub fn calc_node(positions: &mut [Vec3], plane: Plane, strength: f32, factors: &[f32]) {
    let translations = calc_closest_to_plane(plane, positions);
    let scaled: Vec<f32> = factors.iter().map(|f| f * strength).collect();
    apply_translations(positions, &translations, &scaled);
}
pub fn calc_faces(p: &mut [Vec3], plane: Plane, s: f32, f: &[f32]) { calc_node(p, plane, s, f); }
pub fn calc_grids(p: &mut [Vec3], plane: Plane, s: f32, f: &[f32]) { calc_node(p, plane, s, f); }
pub fn calc_bmesh(p: &mut [Vec3], plane: Plane, s: f32, f: &[f32]) { calc_node(p, plane, s, f); }
pub fn do_clay_brush(kind: PbvhKind, nodes: &mut [Vec<Vec3>], node_factors: &[Vec<f32>],
    location: Vec3, plane_normal: Vec3, initial_radius: f32, plane_offset: f32,
    scale_factor: f32, bstrength: f32) -> Plane {
    let _ = kind;
    let (plane, strength) = clay_plane(location, plane_normal, initial_radius,
                                       plane_offset, scale_factor, bstrength);
    for (node, factors) in nodes.iter_mut().zip(node_factors) {
        calc_node(node, plane, strength, factors);
    }
    plane
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn pulls_to_plane() {
        let mut p = vec![[0.0,0.0,2.0]];
        calc_node(&mut p, plane_from_point_normal([0.0;3],[0.0,0.0,1.0]), 1.0, &[0.5]);
        assert_eq!(p[0], [0.0,0.0,1.0]); }
    #[test] fn flip_negates_displace() {
        let (plane, s) = clay_plane([0.0;3],[0.0,0.0,1.0],2.0,0.5,1.0,-0.25);
        assert_eq!(s, 0.25); assert_eq!(plane[3], 1.0); } // center z = -1
}
