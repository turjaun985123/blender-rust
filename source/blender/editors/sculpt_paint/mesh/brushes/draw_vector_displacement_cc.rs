//! Vector displacement: texture RGB as XYZ displacement through the brush matrix.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/draw_vector_displacement.cc";
pub const ORIGINAL_LINES: u32 = 379;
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

/// Column-major-ish 3x3 as three column axes.
pub type Mat3 = [Vec3; 3];
pub fn mat_from_scale(s: Vec3) -> Mat3 {
    [[s[0],0.0,0.0],[0.0,s[1],0.0],[0.0,0.0,s[2]]]
}
pub fn mat_identity() -> Mat3 { mat_from_scale([1.0,1.0,1.0]) }
pub fn transform_direction(m: &Mat3, v: Vec3) -> Vec3 {
    add(add(scale(m[0], v[0]), scale(m[1], v[1])), scale(m[2], v[2]))
}
pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    [transform_direction(a, b[0]), transform_direction(a, b[1]),
     transform_direction(a, b[2])]
}
pub fn safe_divide(numer: Vec3, denom: Vec3) -> Vec3 {
    let mut out = [0.0; 3];
    for i in 0..3 { out[i] = if denom[i] != 0.0 { numer[i] / denom[i] } else { 0.0 }; }
    out
}
pub const PAINT_SYMM_X: u8 = 1;
pub const PAINT_SYMM_Y: u8 = 2;
pub const PAINT_SYMM_Z: u8 = 4;
/// scale = safe_divide(1, size^2) * bstrength, xy negated when bstrength<0;
/// matrix = mirror_sign * radial_rotation * inverse(brush_local) * scale.
pub fn calc_vertex_displacement_matrix(size: Vec3, bstrength: f32,
    brush_local_mat_inv: &Mat3, radial_rotation: Option<&Mat3>,
    mirror_symmetry_pass: u8) -> Mat3 {
    let mut s = scale(safe_divide([1.0;3],
        [size[0]*size[0], size[1]*size[1], size[2]*size[2]]), bstrength);
    if bstrength < 0.0 { s[0] *= -1.0; s[1] *= -1.0; }
    let mirror_sign = [
        if mirror_symmetry_pass & PAINT_SYMM_X != 0 { -1.0 } else { 1.0 },
        if mirror_symmetry_pass & PAINT_SYMM_Y != 0 { -1.0 } else { 1.0 },
        if mirror_symmetry_pass & PAINT_SYMM_Z != 0 { -1.0 } else { 1.0 },
    ];
    let rotation = radial_rotation.copied().unwrap_or_else(mat_identity);
    mat_mul(&mat_from_scale(mirror_sign),
        &mat_mul(&rotation, &mat_mul(brush_local_mat_inv, &mat_from_scale(s))))
}
pub fn transform_directions(mat: &Mat3, translations: &mut [Vec3]) {
    for t in translations.iter_mut() { *t = transform_direction(mat, *t); }
}
/// Texture RGBA samples become XYZ colors (alpha dropped).
pub fn calc_brush_texture_colors(rgba: &[[f32; 4]]) -> Vec<Vec3> {
    rgba.iter().map(|c| [c[0], c[1], c[2]]).collect()
}
pub fn calc_node(positions: &mut [Vec3], texture_rgba: &[[f32; 4]],
                 displacement_mat: &Mat3, factors: &[f32]) {
    let mut translations = calc_brush_texture_colors(texture_rgba);
    translations.resize(positions.len(), [0.0; 3]);
    transform_directions(displacement_mat, &mut translations);
    apply_translations(positions, &translations, factors);
}
pub fn calc_faces(p:&mut[Vec3],t:&[[f32;4]],m:&Mat3,f:&[f32]){calc_node(p,t,m,f);}
pub fn calc_grids(p:&mut[Vec3],t:&[[f32;4]],m:&Mat3,f:&[f32]){calc_node(p,t,m,f);}
pub fn calc_bmesh(p:&mut[Vec3],t:&[[f32;4]],m:&Mat3,f:&[f32]){calc_node(p,t,m,f);}
pub fn do_draw_vector_displacement_brush(nodes: &mut [Vec<Vec3>],
    node_texture: &[Vec<[f32; 4]>], node_factors: &[Vec<f32>],
    size: Vec3, bstrength: f32, brush_local_mat_inv: &Mat3,
    radial_rotation: Option<&Mat3>, mirror_symmetry_pass: u8) {
    let mat = calc_vertex_displacement_matrix(size, bstrength, brush_local_mat_inv,
                                              radial_rotation, mirror_symmetry_pass);
    for (i, node) in nodes.iter_mut().enumerate() {
        let tex: &[[f32;4]] = node_texture.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, tex, &mat, f);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn scale_and_xy_flip() {
        let m = calc_vertex_displacement_matrix([2.0,1.0,1.0], -1.0,
            &mat_identity(), None, 0);
        // scale = (-1/4, -1, -1); xy negated -> (0.25, 1, -1)
        assert_eq!(transform_direction(&m, [1.0,1.0,1.0]), [0.25,1.0,-1.0]); }
    #[test] fn mirror_sign() {
        let m = calc_vertex_displacement_matrix([1.0;3], 1.0, &mat_identity(),
            None, PAINT_SYMM_X);
        assert_eq!(transform_direction(&m, [1.0,0.0,0.0]), [-1.0,0.0,0.0]); }
}
