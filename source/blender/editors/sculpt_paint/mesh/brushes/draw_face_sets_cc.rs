//! Draw face sets: paint a face-set id where the brush factor passes the fade threshold.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/draw_face_sets.cc";
pub const ORIGINAL_LINES: u32 = 367;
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

/// Verified from sculpt_face_set.hh.
pub const FACE_SET_MIN_FADE: f32 = 0.05;
pub const FACE_SET_NONE_ID: i32 = -1;
#[derive(Clone, Debug, Default)]
pub struct MeshLocalData {
    pub positions: Vec<Vec3>, pub normals: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>,
}
#[derive(Clone, Debug, Default)]
pub struct GridLocalData {
    pub face_indices: Vec<usize>, pub positions: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>,
}
#[derive(Clone, Debug, Default)]
pub struct BMeshLocalData {
    pub positions: Vec<Vec3>, pub normals: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>,
}
/// Face center = average of corner positions.
pub fn face_center(corners: &[Vec3]) -> Vec3 {
    if corners.is_empty() { return [0.0; 3]; }
    let mut sum = [0.0; 3];
    for c in corners { sum = add(sum, *c); }
    scale(sum, 1.0 / corners.len() as f32)
}
/// Newell normal of a polygon (normalized).
pub fn face_normal(corners: &[Vec3]) -> Vec3 {
    let mut n = [0.0; 3];
    for i in 0..corners.len() {
        n = add(n, cross(corners[i], corners[(i + 1) % corners.len()]));
    }
    normalize(n)
}
pub fn calc_face_normals(faces: &[Vec<Vec3>]) -> Vec<Vec3> {
    faces.iter().map(|f| face_normal(f)).collect()
}
/// Assign the id where factor > FACE_SET_MIN_FADE (strictly greater).
pub fn apply_face_set(face_set_id: i32, face_indices: &[usize], factors: &[f32],
                      face_sets: &mut [i32]) -> usize {
    let mut changed = 0;
    for (i, &face) in face_indices.iter().enumerate() {
        if factors.get(i).copied().unwrap_or(0.0) > FACE_SET_MIN_FADE {
            if let Some(slot) = face_sets.get_mut(face) {
                *slot = face_set_id; changed += 1;
            }
        }
    }
    changed
}
/// Factors are scaled by brush strength before the threshold test.
pub fn calc_faces(face_set_id: i32, strength: f32, face_indices: &[usize],
                  factors: &[f32], face_sets: &mut [i32]) -> usize {
    let scaled: Vec<f32> = factors.iter().map(|f| f * strength).collect();
    apply_face_set(face_set_id, face_indices, &scaled, face_sets)
}
pub fn calc_grids(face_set_id: i32, strength: f32, face_indices: &[usize],
                  factors: &[f32], face_sets: &mut [i32]) -> usize {
    calc_faces(face_set_id, strength, face_indices, factors, face_sets)
}
pub fn calc_bmesh(face_set_id: i32, strength: f32, face_indices: &[usize],
                  factors: &[f32], face_sets: &mut [i32]) -> usize {
    calc_faces(face_set_id, strength, face_indices, factors, face_sets)
}
/// Resolve the id to paint: if none chosen yet, inverting picks the active
/// face set from the mesh, otherwise the next available id is created.
pub fn resolve_paint_face_set(current: i32, invert: bool, active_id: i32,
                              next_available_id: i32) -> i32 {
    if current != FACE_SET_NONE_ID { return current; }
    if invert { active_id } else { next_available_id }
}
pub fn do_draw_face_sets_brush(kind: PbvhKind, strength: f32, face_set_id: i32,
    node_face_indices: &[Vec<usize>], node_factors: &[Vec<f32>],
    face_sets: &mut [i32]) -> usize {
    let mut changed = 0;
    for (indices, factors) in node_face_indices.iter().zip(node_factors) {
        changed += match kind {
            PbvhKind::Mesh => calc_faces(face_set_id, strength, indices, factors, face_sets),
            PbvhKind::Grids => calc_grids(face_set_id, strength, indices, factors, face_sets),
            PbvhKind::BMesh => calc_bmesh(face_set_id, strength, indices, factors, face_sets),
        };
    }
    changed
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn threshold_is_strict() {
        let mut sets = vec![0, 0, 0];
        let n = apply_face_set(7, &[0,1,2], &[0.05, 0.051, 0.0], &mut sets);
        assert_eq!((n, sets), (1, vec![0,7,0])); }
    #[test] fn resolve_id() {
        assert_eq!(resolve_paint_face_set(-1, true, 3, 9), 3);
        assert_eq!(resolve_paint_face_set(-1, false, 3, 9), 9);
        assert_eq!(resolve_paint_face_set(4, true, 3, 9), 4); }
    #[test] fn normal_of_xy_quad() {
        let q = vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]];
        assert_eq!(face_normal(&q), [0.0,0.0,1.0]);
        assert_eq!(face_center(&q), [0.5,0.5,0.0]); }
}
