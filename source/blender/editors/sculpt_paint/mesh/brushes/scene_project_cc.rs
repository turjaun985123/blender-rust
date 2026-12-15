//! Scene project: raycast vertices onto target objects along the brush normal.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/scene_project.cc";
pub const ORIGINAL_LINES: u32 = 465;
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

pub const BVH_RAYCAST_DIST_MAX: f32 = 1.0e30;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectRayDirection { ViewNormal, PlaneNormal }
/// Ray direction: -view_normal or -sculpt_normal per brush setting.
pub fn calc_normal(kind: ProjectRayDirection, view_normal: Vec3,
                   sculpt_normal: Vec3) -> Vec3 {
    match kind {
        ProjectRayDirection::ViewNormal => scale(view_normal, -1.0),
        ProjectRayDirection::PlaneNormal => scale(sculpt_normal, -1.0),
    }
}
pub fn absolute_min_distance(d1: f32, d2: f32) -> f32 {
    if d1.abs() < d2.abs() { d1 } else { d2 }
}
/// One target object: forward hits keep +distance, bidirectional backward
/// hits keep -distance; the smallest absolute distance wins. Vertices with
/// zero factor are skipped. Raycasting itself is upstream (stand-in hits).
pub fn object_raycast(hits_forward: &[Option<f32>], hits_backward: &[Option<f32>],
    bidirectional: bool, factors: &[f32], best_hit_distances: &mut [f32]) {
    for i in 0..best_hit_distances.len() {
        if factors.get(i).copied().unwrap_or(0.0) == 0.0 { continue; }
        if let Some(Some(d)) = hits_forward.get(i) {
            best_hit_distances[i] = absolute_min_distance(best_hit_distances[i], *d);
        }
        if bidirectional {
            if let Some(Some(d)) = hits_backward.get(i) {
                best_hit_distances[i] =
                    absolute_min_distance(best_hit_distances[i], -*d);
            }
        }
    }
}
/// All targets: start at BVH_RAYCAST_DIST_MAX; no hit becomes 0 (no
/// displacement), hits are reduced by minimum_distance.
pub fn scene_raycast(targets: &[(&[Option<f32>], &[Option<f32>])],
    bidirectional: bool, minimum_distance: f32, factors: &[f32],
    count: usize) -> Vec<f32> {
    let mut best = vec![BVH_RAYCAST_DIST_MAX; count];
    for (fwd, bwd) in targets {
        object_raycast(fwd, bwd, bidirectional, factors, &mut best);
    }
    for d in best.iter_mut() {
        if d.abs() == BVH_RAYCAST_DIST_MAX { *d = 0.0; }
        else { *d -= minimum_distance; }
    }
    best
}
/// translation = normal * hit_distance * factor.
pub fn calc_translations(normal: Vec3, factors: &[f32],
                         hit_distances: &[f32]) -> Vec<Vec3> {
    factors.iter().enumerate().map(|(i, &f)| {
        scale(normal, hit_distances.get(i).copied().unwrap_or(0.0) * f)
    }).collect()
}
pub fn calc_node(positions: &mut [Vec3], normal: Vec3, factors: &[f32],
                 hit_distances: &[f32]) {
    let translations = calc_translations(normal, factors, hit_distances);
    let ones = vec![1.0; positions.len()];
    apply_translations(positions, &translations, &ones);
}
pub fn calc_faces(p:&mut[Vec3],n:Vec3,f:&[f32],h:&[f32]){calc_node(p,n,f,h);}
pub fn calc_grids(p:&mut[Vec3],n:Vec3,f:&[f32],h:&[f32]){calc_node(p,n,f,h);}
pub fn calc_bmesh(p:&mut[Vec3],n:Vec3,f:&[f32],h:&[f32]){calc_node(p,n,f,h);}
pub fn do_scene_project_brush(nodes: &mut [Vec<Vec3>], node_factors: &[Vec<f32>],
    node_hit_distances: &[Vec<f32>], kind: ProjectRayDirection,
    view_normal: Vec3, sculpt_normal: Vec3) {
    let normal = calc_normal(kind, view_normal, sculpt_normal);
    for (i, node) in nodes.iter_mut().enumerate() {
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let h: &[f32] = node_hit_distances.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, normal, f, h);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn closest_absolute_hit() {
        let fwd = [Some(5.0), None, Some(2.0)];
        let bwd = [Some(3.0), None, Some(9.0)];
        let d = scene_raycast(&[(&fwd, &bwd)], true, 0.5, &[1.0,1.0,0.0], 3);
        assert_eq!(d, vec![-3.5, 0.0, 0.0]); } // third skipped: zero factor
    #[test] fn normal_choice() {
        assert_eq!(calc_normal(ProjectRayDirection::ViewNormal,
            [0.0,0.0,1.0],[1.0,0.0,0.0]), [0.0,0.0,-1.0]); }
}
