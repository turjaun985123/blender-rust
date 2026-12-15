//! Grab brush: move vertices by the grab delta, optional silhouette falloff; preview lines.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/grab.cc";
pub const ORIGINAL_LINES: u32 = 366;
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

/// Silhouette factors: sign = sign(dot(initial_normal, grab_delta));
/// test_dir = normalize(offset) * sign; factors *= max(dot(test_dir, n), 0).
pub fn calc_silhouette_factors(initial_normal: Vec3, grab_delta: Vec3, offset: Vec3,
                               normals: &[Vec3], factors: &mut [f32]) {
    let sign = dot(initial_normal, grab_delta).signum();
    let test_dir = scale(normalize(offset), sign);
    for (f, &n) in factors.iter_mut().zip(normals) {
        *f *= dot(test_dir, n).max(0.0);
    }
}
pub fn calc_node(positions: &mut [Vec3], offset: Vec3, factors: &[f32],
                 silhouette: Option<(Vec3, Vec3, &[Vec3])>) {
    let mut fs = factors.to_vec();
    if let Some((initial_normal, grab_delta, normals)) = silhouette {
        calc_silhouette_factors(initial_normal, grab_delta, offset, normals, &mut fs);
    }
    let translations = vec![offset; positions.len()];
    apply_translations(positions, &translations, &fs);
}
pub fn calc_faces(p:&mut[Vec3],o:Vec3,f:&[f32]){calc_node(p,o,f,None);}
pub fn calc_grids(p:&mut[Vec3],o:Vec3,f:&[f32]){calc_node(p,o,f,None);}
pub fn calc_bmesh(p:&mut[Vec3],o:Vec3,f:&[f32]){calc_node(p,o,f,None);}
/// grab_delta (already symmetry/anchored upstream) scaled by bstrength.
/// Factors come from original positions upstream.
pub fn do_grab_brush(nodes: &mut [Vec<Vec3>], node_factors: &[Vec<f32>],
                     grab_delta: Vec3, bstrength: f32) -> Vec3 {
    let offset = scale(grab_delta, bstrength);
    for (node, factors) in nodes.iter_mut().zip(node_factors) {
        calc_node(node, offset, factors, None);
    }
    offset
}
/// Geometry preview lines: BFS from the active vertex over mesh neighbours,
/// emitting (from, neighbour) edge pairs; expansion continues only into
/// unvisited neighbours within `radius` of the brush center. Empty when the
/// PBVH is missing, deform modifiers are inactive, or type is not Mesh.
pub fn geometry_preview_lines_update(has_pbvh: bool, deform_modifiers_active: bool,
    kind: PbvhKind, positions: &[Vec3], neighbors: &[Vec<usize>],
    active_vert: usize, radius: f32) -> Vec<(usize, usize)> {
    if !has_pbvh || !deform_modifiers_active || kind != PbvhKind::Mesh {
        return Vec::new();
    }
    if active_vert >= positions.len() { return Vec::new(); }
    let brush_co = positions[active_vert];
    let radius_sq = radius * radius;
    let mut preview = Vec::new();
    let mut visited = vec![false; positions.len()];
    let mut queue = std::collections::VecDeque::from([active_vert]);
    while let Some(from) = queue.pop_front() {
        let ns: &[usize] = neighbors.get(from).map(|v| v.as_slice()).unwrap_or(&[]);
        for &neighbor in ns {
            if neighbor >= positions.len() { continue; }
            preview.push((from, neighbor));
            if visited[neighbor] { continue; }
            visited[neighbor] = true;
            if length_squared(sub(brush_co, positions[neighbor])) < radius_sq {
                queue.push_back(neighbor);
            }
        }
    }
    preview
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn silhouette_kills_back_faces() {
        let mut f = vec![1.0, 1.0];
        calc_silhouette_factors([0.0,0.0,1.0],[0.0,0.0,1.0],[0.0,0.0,2.0],
            &[[0.0,0.0,1.0],[0.0,0.0,-1.0]], &mut f);
        assert_eq!(f, vec![1.0, 0.0]); }
    #[test] fn preview_bfs_radius() {
        let pos = vec![[0.0;3],[1.0,0.0,0.0],[5.0,0.0,0.0]];
        let nb = vec![vec![1],vec![0,2],vec![1]];
        let lines = geometry_preview_lines_update(true,true,PbvhKind::Mesh,
            &pos,&nb,0,2.0);
        assert_eq!(lines, vec![(0,1),(1,0),(1,2)]);
        assert!(geometry_preview_lines_update(false,true,PbvhKind::Mesh,
            &pos,&nb,0,2.0).is_empty()); }
}
