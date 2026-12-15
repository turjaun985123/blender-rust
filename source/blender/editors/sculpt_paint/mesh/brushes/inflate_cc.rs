//! Inflate brush: displace along each vertex normal.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/inflate.cc";
pub const ORIGINAL_LINES: u32 = 263;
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

/// scale = cache scale (vec3) * radius * bstrength, applied component-wise
/// to the gathered normals.
pub fn inflate_scale(cache_scale: Vec3, radius: f32, bstrength: f32) -> Vec3 {
    scale(cache_scale, radius * bstrength)
}
pub fn apply_scale(translations: &mut [Vec3], scale_vec: Vec3) {
    for t in translations.iter_mut() {
        *t = [t[0]*scale_vec[0], t[1]*scale_vec[1], t[2]*scale_vec[2]];
    }
}
pub fn calc_node(positions: &mut [Vec3], normals: &[Vec3], scale_vec: Vec3,
                 factors: &[f32]) {
    let mut translations: Vec<Vec3> = normals.to_vec();
    translations.resize(positions.len(), [0.0; 3]);
    apply_scale(&mut translations, scale_vec);
    apply_translations(positions, &translations, factors);
}
pub fn calc_faces(p:&mut[Vec3],n:&[Vec3],s:Vec3,f:&[f32]){calc_node(p,n,s,f);}
pub fn calc_grids(p:&mut[Vec3],n:&[Vec3],s:Vec3,f:&[f32]){calc_node(p,n,s,f);}
pub fn calc_bmesh(p:&mut[Vec3],n:&[Vec3],s:Vec3,f:&[f32]){calc_node(p,n,s,f);}
pub fn do_inflate_brush(nodes: &mut [Vec<Vec3>], node_normals: &[Vec<Vec3>],
    node_factors: &[Vec<f32>], cache_scale: Vec3, radius: f32, bstrength: f32) {
    let s = inflate_scale(cache_scale, radius, bstrength);
    for (i, node) in nodes.iter_mut().enumerate() {
        let n: &[Vec3] = node_normals.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, n, s, f);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn inflates_along_normal() {
        let mut p = vec![[1.0,0.0,0.0]];
        calc_node(&mut p, &[[1.0,0.0,0.0]], inflate_scale([1.0;3],2.0,0.5), &[0.5]);
        assert_eq!(p[0], [1.5,0.0,0.0]); }
}
