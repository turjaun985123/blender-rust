//! Pinch brush: pull vertices toward the center in the stroke XZ plane (Y removed).
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/pinch.cc";
pub const ORIGINAL_LINES: u32 = 342;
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

/// Stroke frame: x = cross(plane_normal, grab_delta), y = cross(normal, x),
/// z = plane_normal; stroke_xz = (normalize(x), normalize(z)).
pub fn stroke_xz(plane_normal: Vec3, grab_delta: Vec3) -> [Vec3; 2] {
    let x = cross(plane_normal, grab_delta);
    [normalize(x), normalize(plane_normal)]
}
/// disp_center = location - pos; translation = x*dot(disp,x) + z*dot(disp,z).
pub fn calc_translations(positions: &[Vec3], location: Vec3,
                         stroke_xz: [Vec3; 2]) -> Vec<Vec3> {
    positions.iter().map(|&p| {
        let disp = sub(location, p);
        add(scale(stroke_xz[0], dot(disp, stroke_xz[0])),
            scale(stroke_xz[1], dot(disp, stroke_xz[1])))
    }).collect()
}
pub fn calc_node(positions: &mut [Vec3], location: Vec3, stroke_xz: [Vec3; 2],
                 strength: f32, factors: &[f32]) {
    let translations = calc_translations(positions, location, stroke_xz);
    let scaled: Vec<f32> = factors.iter().map(|f| f * strength).collect();
    apply_translations(positions, &translations, &scaled);
}
pub fn calc_faces(p:&mut[Vec3],l:Vec3,xz:[Vec3;2],s:f32,f:&[f32]){calc_node(p,l,xz,s,f);}
pub fn calc_grids(p:&mut[Vec3],l:Vec3,xz:[Vec3;2],s:f32,f:&[f32]){calc_node(p,l,xz,s,f);}
pub fn calc_bmesh(p:&mut[Vec3],l:Vec3,xz:[Vec3;2],s:f32,f:&[f32]){calc_node(p,l,xz,s,f);}
/// Delayed first dab / zero grab delta cancel upstream (returns false);
/// strength is the signed bstrength (negative magnifies).
pub fn do_pinch_brush(first_step: bool, nodes: &mut [Vec<Vec3>],
    node_factors: &[Vec<f32>], location: Vec3, plane_normal: Vec3,
    grab_delta: Vec3, bstrength: f32) -> bool {
    if first_step || is_zero(grab_delta) { return false; }
    let xz = stroke_xz(plane_normal, grab_delta);
    for (node, factors) in nodes.iter_mut().zip(node_factors) {
        calc_node(node, location, xz, bstrength, factors);
    }
    true
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn y_component_removed() {
        // normal +z, grab +y => x = cross(z,y) = -x; xz plane is XZ.
        let xz = stroke_xz([0.0,0.0,1.0],[0.0,1.0,0.0]);
        let tr = calc_translations(&[[1.0,5.0,2.0]],[0.0;3],xz);
        assert_eq!(tr[0], [-1.0,0.0,-2.0]); }
}
