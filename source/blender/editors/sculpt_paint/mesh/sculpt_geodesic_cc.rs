//! Geodesic distances over the mesh surface (Dijkstra-like propagation).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_geodesic.cc";
pub const ORIGINAL_LINES: u32 = 193;
pub const STATUS: &str = "written-partial: upstream triangle-unfolding distance update approximated by edge-length Dijkstra over stand-in topology";
pub type Float3 = [f32; 3];
pub const SCULPT_GEODESIC_VERTEX_NONE: i32 = -1;
fn dist(a: Float3, b: Float3) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
/// Test/add a candidate distance for `v2` reached from `v1`; returns true if
/// improved. Mirrors the upstream helper's role.
pub fn sculpt_geodesic_mesh_test_dist_add(dists: &mut [f32], positions: &[Float3],
    v1: i32, v2: i32) -> bool {
    if v1 < 0 || v2 < 0 { return false; }
    let (v1, v2) = (v1 as usize, v2 as usize);
    if dists.get(v1).copied().unwrap_or(f32::MAX) == f32::MAX { return false; }
    let candidate = dists[v1] + dist(positions[v1], positions[v2]);
    if candidate < dists[v2] {
        dists[v2] = candidate;
        true
    } else { false }
}
/// Distances to the closest initial vert, capped by `limit_radius`
/// (`f32::MAX` = unlimited); hidden faces are not traversed and
/// unreachable verts keep `f32::MAX`.
pub fn distances_create(positions: &[Float3], edges: &[[i32; 2]],
    faces: &[(usize, usize)], corner_verts: &[i32],
    vert_to_edge_map: &[Vec<i32>], edge_to_face_map: &[Vec<i32>],
    hide_poly: &[bool], initial_verts: &[i32], limit_radius: f32) -> Vec<f32> {
    let n = positions.len();
    let mut dists = vec![f32::MAX; n];
    // Edge is traversable if any adjacent face is visible (or it has none).
    let edge_ok = |e: usize| -> bool {
        match edge_to_face_map.get(e) {
            Some(fs) if !fs.is_empty() => fs.iter().any(|&f| {
                f < 0 || !hide_poly.get(f as usize).copied().unwrap_or(false)
            }),
            _ => true,
        }
    };
    let _ = (faces, corner_verts);
    let mut queue: Vec<i32> = Vec::new();
    for &v in initial_verts {
        if v >= 0 && (v as usize) < n && dists[v as usize] != 0.0 {
            dists[v as usize] = 0.0;
            queue.push(v);
        }
    }
    // Relaxation passes (small stand-in; upstream uses a priority queue).
    let mut head = 0;
    while head < queue.len() {
        let v = queue[head];
        head += 1;
        if dists[v as usize] > limit_radius { continue; }
        if let Some(edge_ids) = vert_to_edge_map.get(v as usize) {
            for &e in edge_ids {
                if e < 0 || !edge_ok(e as usize) { continue; }
                let edge = edges[e as usize];
                let other = if edge[0] == v { edge[1] } else { edge[0] };
                if other >= 0 && (other as usize) < n
                    && sculpt_geodesic_mesh_test_dist_add(&mut dists, positions, v, other)
                    && dists[other as usize] <= limit_radius {
                    queue.push(other);
                }
            }
        }
    }
    if limit_radius != f32::MAX {
        for d in dists.iter_mut() {
            if *d > limit_radius { *d = f32::MAX; }
        }
    }
    dists
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_distances_and_limit() {
        let pos = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [9.0, 0.0, 0.0]];
        let edges = vec![[0, 1], [1, 2]];
        let v2e = vec![vec![0], vec![0, 1], vec![1], vec![]];
        let d = distances_create(&pos, &edges, &[], &[], &v2e, &[], &[], &[0], f32::MAX);
        assert_eq!(d, vec![0.0, 1.0, 3.0, f32::MAX]);
        let d2 = distances_create(&pos, &edges, &[], &[], &v2e, &[], &[], &[0], 1.5);
        assert_eq!(d2[2], f32::MAX);
    }
}
