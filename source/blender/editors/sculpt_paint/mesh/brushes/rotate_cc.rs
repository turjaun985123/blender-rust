//! Rotate brush: rotate vertices around the brush axis by factor-scaled angles.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/rotate.cc";
pub const ORIGINAL_LINES: u32 = 234;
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

/// Mirror-symmetry angle sign flips per pass.
pub const MIRROR_FLIP: [i32; 8] = [1, -1, -1, 1, -1, 1, 1, -1];
pub fn rotate_angle(vertex_rotation: f32, mirror_symmetry_pass: usize) -> f32 {
    vertex_rotation * MIRROR_FLIP[mirror_symmetry_pass % 8] as f32
}
/// translation = rotate(pos-center, axis, angle_i) + center - pos.
pub fn calc_translations(positions: &[Vec3], axis: Vec3, angles: &[f32],
                         center: Vec3) -> Vec<Vec3> {
    let axis = normalize(axis);
    positions.iter().enumerate().map(|(i, &p)| {
        let angle = angles.get(i).copied().unwrap_or(0.0);
        sub(add(rotate_axis(sub(p, center), axis, angle), center), p)
    }).collect()
}
/// Angles are factors scaled by the brush angle.
pub fn calc_node(positions: &mut [Vec3], orig_positions: &[Vec3], axis: Vec3,
                 center: Vec3, angle: f32, factors: &[f32]) {
    let angles: Vec<f32> = factors.iter().map(|f| f * angle).collect();
    let translations = calc_translations(orig_positions, axis, &angles, center);
    let ones = vec![1.0; positions.len()];
    apply_translations(positions, &translations, &ones);
}
pub fn calc_faces(p:&mut[Vec3],o:&[Vec3],ax:Vec3,c:Vec3,a:f32,f:&[f32])
    {calc_node(p,o,ax,c,a,f);}
pub fn calc_grids(p:&mut[Vec3],o:&[Vec3],ax:Vec3,c:Vec3,a:f32,f:&[f32])
    {calc_node(p,o,ax,c,a,f);}
pub fn calc_bmesh(p:&mut[Vec3],o:&[Vec3],ax:Vec3,c:Vec3,a:f32,f:&[f32])
    {calc_node(p,o,ax,c,a,f);}
pub fn do_rotate_brush(nodes: &mut [Vec<Vec3>], node_orig: &[Vec<Vec3>],
    node_factors: &[Vec<f32>], axis: Vec3, center: Vec3,
    vertex_rotation: f32, mirror_symmetry_pass: usize) {
    let angle = rotate_angle(vertex_rotation, mirror_symmetry_pass);
    for (i, node) in nodes.iter_mut().enumerate() {
        let orig: &[Vec3] = node_orig.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, orig, axis, center, angle, f);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn flip_table() {
        assert_eq!(rotate_angle(2.0, 1), -2.0);
        assert_eq!(rotate_angle(2.0, 3), 2.0); }
    #[test] fn quarter_turn() {
        let tr = calc_translations(&[[1.0,0.0,0.0]],[0.0,0.0,1.0],
            &[core::f32::consts::FRAC_PI_2],[0.0;3]);
        assert!((tr[0][0] + 1.0).abs() < 1e-6 && (tr[0][1] - 1.0).abs() < 1e-6); }
}
