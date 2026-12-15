//! Clay thumb: tilted-plane clay accumulating a front angle over the stroke.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/clay_thumb.cc";
pub const ORIGINAL_LINES: u32 = 265;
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

pub type Plane = [f32; 4];
pub fn plane_from_point_normal(point: Vec3, normal: Vec3) -> Plane {
    [normal[0], normal[1], normal[2], -dot(normal, point)]
}
/// Translations toward the tilted plane (closest point minus position).
pub fn calc_translations_to_plane(positions: &[Vec3], plane: Plane) -> Vec<Vec3> {
    let n = [plane[0], plane[1], plane[2]];
    positions.iter().map(|&p| {
        let side = dot(n, p) + plane[3];
        scale(n, -side)
    }).collect()
}
#[derive(Clone, Debug, Default)]
pub struct ClayThumbState {
    pub front_angle: f32,               // degrees, 0..=60
    pub pressure_stabilizer: Vec<f32>,  // recent pressure samples
}
impl ClayThumbState {
    /// First daub of a symmetry pass: reset angle, brush delayed (returns
    /// false). Main pass: front_angle += 0.8 clamped to [0, 60].
    pub fn advance(&mut self, first_step: bool, main_pass: bool) -> bool {
        if first_step { self.front_angle = 0.0; return false; }
        if main_pass {
            self.front_angle = (self.front_angle + 0.8).clamp(0.0, 60.0);
        }
        true
    }
}
/// Mean of the pressure stabilizer samples.
pub fn clay_thumb_get_stabilized_pressure(samples: &[f32]) -> f32 {
    if samples.is_empty() { return 0.0; }
    samples.iter().sum::<f32>() / samples.len() as f32
}
/// Local frame axes: x = cross(normal, grab_delta), y = cross(normal, x),
/// z = normal. Tilted normal = plane_normal rotated about x by -front_angle.
pub fn tilted_plane(location: Vec3, plane_normal: Vec3, normal: Vec3,
                    grab_delta: Vec3, front_angle_deg: f32) -> Plane {
    let x_axis = normalize(cross(normal, grab_delta));
    let tilted = rotate_axis(plane_normal, x_axis, -front_angle_deg.to_radians());
    plane_from_point_normal(location, tilted)
}
pub fn calc_node(positions: &mut [Vec3], plane: Plane, strength: f32, factors: &[f32]) {
    let translations = calc_translations_to_plane(positions, plane);
    let scaled: Vec<f32> = factors.iter().map(|f| f * strength).collect();
    apply_translations(positions, &translations, &scaled);
}
pub fn calc_faces(p:&mut[Vec3],pl:Plane,s:f32,f:&[f32]){calc_node(p,pl,s,f);}
pub fn calc_grids(p:&mut[Vec3],pl:Plane,s:f32,f:&[f32]){calc_node(p,pl,s,f);}
pub fn calc_bmesh(p:&mut[Vec3],pl:Plane,s:f32,f:&[f32]){calc_node(p,pl,s,f);}
/// clay_strength = bstrength * stabilized pressure. False when delayed or
/// grab delta is zero.
pub fn do_clay_thumb_brush(state: &mut ClayThumbState, first_step: bool, main_pass: bool,
    nodes: &mut [Vec<Vec3>], node_factors: &[Vec<f32>], location: Vec3,
    plane_normal: Vec3, normal: Vec3, grab_delta: Vec3, bstrength: f32) -> bool {
    if !state.advance(first_step, main_pass) { return false; }
    if is_zero(grab_delta) { return false; }
    let plane = tilted_plane(location, plane_normal, normal, grab_delta, state.front_angle);
    let strength = bstrength * clay_thumb_get_stabilized_pressure(&state.pressure_stabilizer);
    for (node, factors) in nodes.iter_mut().zip(node_factors) {
        calc_node(node, plane, strength, factors);
    }
    true
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn angle_accumulates_and_clamps() {
        let mut s = ClayThumbState::default();
        assert!(!s.advance(true, true)); assert_eq!(s.front_angle, 0.0);
        for _ in 0..100 { assert!(s.advance(false, true)); }
        assert_eq!(s.front_angle, 60.0); }
    #[test] fn stabilized_pressure() {
        assert_eq!(clay_thumb_get_stabilized_pressure(&[0.5, 1.0]), 0.75); }
}
