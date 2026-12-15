// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_removedoubles.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Weld/merge family on a local indexed mesh with per-corner UVs:
// `weld_verts` (target map, optional centroid, degenerate face cleanup
// splitting faces that collapse), `pointmerge` (+ facedata averaging),
// `average_vert_facedata`, `collapse` (edge collapse to midpoint/target,
// UV-aware variant), `collapse_uvs`, and find/remove doubles by distance
// with clustering (keep-verts preference, centroid test) or by connected
// topology. KD-tree search is replaced by a spatial hash grid with the
// same neighbourhood semantics.
// Omissions: BMOperator slot plumbing, non-UV custom-data layers,
// selection-history repair.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_removedoubles.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1022;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
    /// Per-corner UVs parallel to `faces` (may be empty).
    pub loop_uvs: Vec<Vec<[f32; 2]>>,
    /// Per-vertex float data (stand-in for averaged vert data layers).
    pub vert_data: Vec<f32>,
}

fn dist_sq(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
}

/// Resolve a weld target through chains (target of a target), with cycle
/// protection. Upstream resolves via repeated map lookups.
fn resolve_target(map: &HashMap<usize, usize>, mut v: usize) -> usize {
    let mut seen = Vec::new();
    while let Some(&t) = map.get(&v) {
        if t == v || seen.contains(&t) {
            break;
        }
        seen.push(v);
        v = t;
    }
    v
}

/// Clean a face after remapping: drop consecutive duplicate corners; if a
/// vertex repeats non-consecutively the face would self-touch, so split
/// it at the repeat into sub-faces (upstream `remdoubles_splitface` idea),
/// keeping pieces with at least 3 distinct corners.
fn clean_face(face: &[usize], uvs: Option<&[[f32; 2]]>) -> Vec<(Vec<usize>, Vec<[f32; 2]>)> {
    let mut corners: Vec<usize> = Vec::new();
    let mut corner_uvs: Vec<[f32; 2]> = Vec::new();
    for (i, &v) in face.iter().enumerate() {
        if corners.last() != Some(&v) {
            corners.push(v);
            if let Some(uv) = uvs {
                corner_uvs.push(uv[i]);
            }
        }
    }
    if corners.len() > 1 && corners.first() == corners.last() {
        corners.pop();
        corner_uvs.pop();
    }
    // Split at repeated vertices.
    let mut pieces = Vec::new();
    let mut start = 0;
    loop {
        let mut split_at = None;
        for i in start..corners.len() {
            if let Some(j) = (start..i).find(|&j| corners[j] == corners[i]) {
                split_at = Some((j, i));
                break;
            }
        }
        match split_at {
            None => {
                let piece: Vec<usize> = corners[start..].to_vec();
                if piece.len() >= 3 {
                    pieces.push((piece, corner_uvs[start..].to_vec()));
                }
                break;
            }
            Some((j, i)) => {
                let piece: Vec<usize> = corners[j..i].to_vec();
                if piece.len() >= 3 {
                    pieces.push((piece, corner_uvs[j..i].to_vec()));
                }
                // Continue with the remainder, dropping the inner loop.
                let mut rest: Vec<usize> = corners[start..=j].to_vec();
                rest.extend_from_slice(&corners[i + 1..]);
                let mut rest_uvs: Vec<[f32; 2]> = corner_uvs[start..=j].to_vec();
                if !corner_uvs.is_empty() {
                    rest_uvs.extend_from_slice(&corner_uvs[i + 1..]);
                }
                corners = rest;
                corner_uvs = rest_uvs;
                start = 0;
                if corners.len() < 3 {
                    break;
                }
            }
        }
    }
    pieces
}

/// Compact mesh: drop unreferenced verts, remap faces/UVs/data.
fn compact(mesh: &mut Mesh, keep: &[bool]) {
    let mut remap = vec![usize::MAX; mesh.verts.len()];
    let mut verts = Vec::new();
    let mut data = Vec::new();
    for (i, &co) in mesh.verts.iter().enumerate() {
        if keep.get(i).copied().unwrap_or(false) {
            remap[i] = verts.len();
            verts.push(co);
            if i < mesh.vert_data.len() {
                data.push(mesh.vert_data[i]);
            }
        }
    }
    mesh.verts = verts;
    if !mesh.vert_data.is_empty() {
        mesh.vert_data = data;
    }
    for face in &mut mesh.faces {
        for v in face.iter_mut() {
            *v = remap[*v];
        }
    }
}

/// `bmo_weld_verts_exec`: weld each source vert onto its target.
/// `use_centroid` moves targets to the centroid of their group;
/// `average_vert_data` averages `vert_data` over the group.
pub fn weld_verts(
    mesh: &mut Mesh,
    target_map: &HashMap<usize, usize>,
    use_centroid: bool,
    average_vert_data: bool,
) {
    // Groups: target -> members (including target itself).
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for (&src, _) in target_map {
        let target = resolve_target(target_map, src);
        if target != src {
            groups.entry(target).or_default().push(src);
        }
    }
    for (&target, members) in &groups {
        if use_centroid {
            let mut centroid = mesh.verts[target];
            for &m in members {
                for k in 0..3 {
                    centroid[k] += mesh.verts[m][k];
                }
            }
            let count = (members.len() + 1) as f32;
            mesh.verts[target] = centroid.map(|c| c / count);
        }
        if average_vert_data && target < mesh.vert_data.len() {
            let sum: f32 = mesh.vert_data[target]
                + members.iter().filter_map(|&m| mesh.vert_data.get(m)).sum::<f32>();
            mesh.vert_data[target] = sum / (members.len() + 1) as f32;
        }
    }
    let remap = |v: usize| resolve_target(target_map, v);
    let mut new_faces = Vec::new();
    let mut new_uvs = Vec::new();
    for (fi, face) in mesh.faces.iter().enumerate() {
        let mapped: Vec<usize> = face.iter().map(|&v| remap(v)).collect();
        let uvs = mesh.loop_uvs.get(fi).map(|u| u.as_slice());
        for (piece, piece_uvs) in clean_face(&mapped, uvs) {
            new_faces.push(piece);
            if !mesh.loop_uvs.is_empty() {
                new_uvs.push(piece_uvs);
            }
        }
    }
    mesh.faces = new_faces;
    if !mesh.loop_uvs.is_empty() {
        mesh.loop_uvs = new_uvs;
    }
    let mut keep = vec![false; mesh.verts.len()];
    for face in &mesh.faces {
        for &v in face {
            keep[v] = true;
        }
    }
    // Weld targets stay even if isolated (upstream keeps target verts).
    for &target in groups.keys() {
        keep[target] = true;
    }
    compact(mesh, &keep);
}

/// Average loop UVs of all corners at each of `verts` onto every corner
/// (facedata averaging core).
fn average_facedata(mesh: &mut Mesh, verts: &[usize]) {
    if mesh.loop_uvs.is_empty() {
        return;
    }
    let mut sums: HashMap<usize, ([f32; 2], usize)> = HashMap::new();
    for (fi, face) in mesh.faces.iter().enumerate() {
        for (ci, &v) in face.iter().enumerate() {
            if verts.contains(&v) {
                let entry = sums.entry(v).or_insert(([0.0; 2], 0));
                entry.0[0] += mesh.loop_uvs[fi][ci][0];
                entry.0[1] += mesh.loop_uvs[fi][ci][1];
                entry.1 += 1;
            }
        }
    }
    for (fi, face) in mesh.faces.iter().enumerate() {
        for (ci, &v) in face.iter().enumerate() {
            if let Some((sum, count)) = sums.get(&v) {
                mesh.loop_uvs[fi][ci] = [sum[0] / *count as f32, sum[1] / *count as f32];
            }
        }
    }
}

/// `bmo_pointmerge_facedata_exec`: average facedata of `verts` onto the
/// target vert's corners.
pub fn pointmerge_facedata(mesh: &mut Mesh, verts: &[usize], vert_target: usize) {
    if mesh.loop_uvs.is_empty() {
        return;
    }
    let mut sum = [0.0f32; 2];
    let mut count = 0usize;
    for (fi, face) in mesh.faces.iter().enumerate() {
        for (ci, &v) in face.iter().enumerate() {
            if verts.contains(&v) {
                sum[0] += mesh.loop_uvs[fi][ci][0];
                sum[1] += mesh.loop_uvs[fi][ci][1];
                count += 1;
            }
        }
    }
    if count == 0 {
        return;
    }
    let avg = [sum[0] / count as f32, sum[1] / count as f32];
    for (fi, face) in mesh.faces.iter().enumerate() {
        for (ci, &v) in face.iter().enumerate() {
            if v == vert_target {
                mesh.loop_uvs[fi][ci] = avg;
            }
        }
    }
}

/// `bmo_average_vert_facedata_exec`.
pub fn average_vert_facedata(mesh: &mut Mesh, verts: &[usize]) {
    average_facedata(mesh, verts);
}

/// `bmo_pointmerge_exec`: merge `verts` at `merge_co`, or snap onto
/// `vert_target` when given (explicit snap keeps target position).
pub fn pointmerge(
    mesh: &mut Mesh,
    verts: &[usize],
    merge_co: [f32; 3],
    vert_target: Option<usize>,
) {
    if verts.is_empty() {
        return;
    }
    let target = vert_target.unwrap_or(verts[0]);
    if vert_target.is_none() {
        mesh.verts[target] = merge_co;
    }
    let map: HashMap<usize, usize> =
        verts.iter().filter(|&&v| v != target).map(|&v| (v, target)).collect();
    weld_verts(mesh, &map, false, true);
}

/// `bmo_collapse_exec`: collapse each edge to its midpoint (or, with
/// `uvs`, merge UVs first so seams collapse consistently).
pub fn collapse(mesh: &mut Mesh, edges: &[(usize, usize)], uvs: bool) {
    if uvs {
        collapse_uvs(mesh, edges);
    }
    let mut map: HashMap<usize, usize> = HashMap::new();
    for &(a, b) in edges {
        let (ra, rb) = (resolve_target(&map, a), resolve_target(&map, b));
        if ra == rb {
            continue;
        }
        // Midpoint of the two current representatives.
        for k in 0..3 {
            mesh.verts[ra][k] = (mesh.verts[ra][k] + mesh.verts[rb][k]) / 2.0;
        }
        map.insert(rb, ra);
    }
    weld_verts(mesh, &map, false, true);
}

/// `bmo_collapse_uvs_exec`: average UVs across each collapsed edge's
/// endpoints so the collapse does not tear the UV map.
pub fn collapse_uvs(mesh: &mut Mesh, edges: &[(usize, usize)]) {
    let mut verts: Vec<usize> = Vec::new();
    for &(a, b) in edges {
        for v in [a, b] {
            if !verts.contains(&v) {
                verts.push(v);
            }
        }
    }
    average_facedata(mesh, &verts);
}

/// Spatial-hash neighbour search: pairs within `dist`.
fn pairs_within(positions: &[[f32; 3]], dist: f32) -> Vec<(usize, usize)> {
    let cell = if dist > 0.0 { dist } else { 1.0 };
    let mut grid: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    for (i, co) in positions.iter().enumerate() {
        let key = co.map(|c| (c / cell).floor() as i32);
        grid.entry(key).or_default().push(i);
    }
    let dist_sq_max = dist * dist;
    let mut pairs = Vec::new();
    for (i, co) in positions.iter().enumerate() {
        let base = co.map(|c| (c / cell).floor() as i32);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let key = [base[0] + dx, base[1] + dy, base[2] + dz];
                    if let Some(bucket) = grid.get(&key) {
                        for &j in bucket {
                            if j > i && dist_sq(*co, positions[j]) <= dist_sq_max {
                                pairs.push((i, j));
                            }
                        }
                    }
                }
            }
        }
    }
    pairs
}

/// Cluster duplicate verts by distance. Returns target per input index
/// (itself when not a duplicate). `keep` marks preferred survivors;
/// clusters are validated against their centroid (upstream behaviour:
/// members farther than `dist` from the centroid are split off).
pub fn find_doubles_by_distance(
    mesh: &Mesh,
    verts: &[usize],
    dist: f32,
    keep: &[usize],
) -> HashMap<usize, usize> {
    let positions: Vec<[f32; 3]> = verts.iter().map(|&v| mesh.verts[v]).collect();
    let pairs = pairs_within(&positions, dist);
    // Union-find over input indices.
    let mut parent: Vec<usize> = (0..verts.len()).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for (a, b) in pairs {
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        if ra != rb {
            parent[ra] = rb;
        }
    }
    let mut clusters: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..verts.len() {
        clusters.entry(find(&mut parent, i)).or_default().push(i);
    }
    let mut out = HashMap::new();
    for cluster in clusters.values() {
        if cluster.len() < 2 {
            continue;
        }
        // Centroid test: drop members too far from the cluster centroid.
        let mut centroid = [0.0f32; 3];
        for &i in cluster {
            for k in 0..3 {
                centroid[k] += positions[i][k];
            }
        }
        centroid = centroid.map(|c| c / cluster.len() as f32);
        let members: Vec<usize> = cluster
            .iter()
            .copied()
            .filter(|&i| dist_sq(positions[i], centroid) <= dist * dist)
            .collect();
        if members.len() < 2 {
            continue;
        }
        // Target: a keep-vert if present, else first member.
        let target_idx = members
            .iter()
            .copied()
            .find(|&i| keep.contains(&verts[i]))
            .unwrap_or(members[0]);
        for &i in &members {
            if i != target_idx {
                out.insert(verts[i], verts[target_idx]);
            }
        }
    }
    out
}

/// Connected variant: only duplicates joined by an edge path through
/// duplicate verts (upstream connected search) are merged.
pub fn find_doubles_by_distance_connected(
    mesh: &Mesh,
    verts: &[usize],
    dist: f32,
    keep: &[usize],
) -> HashMap<usize, usize> {
    let mut map = find_doubles_by_distance(mesh, verts, dist, keep);
    // Keep only pairs connected by a mesh edge (directly or via other
    // duplicates in the same group).
    let edges: Vec<(usize, usize)> = {
        let mut out = Vec::new();
        for face in &mesh.faces {
            for i in 0..face.len() {
                out.push((face[i], face[(i + 1) % face.len()]));
            }
        }
        out
    };
    // Decide connectivity against the unfiltered map first (`retain`
    // would borrow `map` mutably while the BFS reads it).
    let connected: std::collections::HashSet<usize> = map
        .iter()
        .filter(|&(&src, &target)| {
            // BFS from src through verts that are duplicates of the same target.
            let mut stack = vec![src];
            let mut seen = vec![src];
            while let Some(cur) = stack.pop() {
                if cur == target {
                    return true;
                }
                for &(a, b) in &edges {
                    let next = if a == cur { Some(b) } else if b == cur { Some(a) } else { None };
                    if let Some(n) = next {
                        if !seen.contains(&n)
                            && (n == target || map.get(&n) == Some(&target))
                        {
                            seen.push(n);
                            stack.push(n);
                        }
                    }
                }
            }
            false
        })
        .map(|(&src, _)| src)
        .collect();
    map.retain(|src, _| connected.contains(src));
    map
}

/// `bmo_find_doubles_exec`: return the target map without welding.
pub fn find_doubles(
    mesh: &Mesh,
    verts: &[usize],
    dist: f32,
    keep: &[usize],
    use_connected: bool,
) -> HashMap<usize, usize> {
    if use_connected {
        find_doubles_by_distance_connected(mesh, verts, dist, keep)
    } else {
        find_doubles_by_distance(mesh, verts, dist, keep)
    }
}

/// `bmo_remove_doubles_exec`: find then weld (centroid positioning).
pub fn remove_doubles(
    mesh: &mut Mesh,
    verts: &[usize],
    dist: f32,
    keep: &[usize],
    use_connected: bool,
) -> usize {
    let map = find_doubles(mesh, verts, dist, keep, use_connected);
    let count = map.len();
    weld_verts(mesh, &map, true, true);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_quads_sharing_seam() -> Mesh {
        // Two quads with duplicated seam verts 1/2 and 4/5 at same spots.
        Mesh {
            verts: vec![
                [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0],
                [2.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0], [2.0, 1.0, 0.0],
            ],
            faces: vec![vec![0, 1, 4, 6], vec![2, 3, 7, 5]],
            loop_uvs: Vec::new(),
            vert_data: Vec::new(),
        }
    }

    #[test]
    fn remove_doubles_welds_seam() {
        let mut mesh = two_quads_sharing_seam();
        let all: Vec<usize> = (0..8).collect();
        let removed = remove_doubles(&mut mesh, &all, 0.001, &[], false);
        assert_eq!(removed, 2);
        assert_eq!(mesh.verts.len(), 6);
        assert_eq!(mesh.faces.len(), 2);
    }

    #[test]
    fn keep_vert_is_target() {
        let mesh = two_quads_sharing_seam();
        let all: Vec<usize> = (0..8).collect();
        let map = find_doubles(&mesh, &all, 0.001, &[2], false);
        assert_eq!(map.get(&1), Some(&2));
    }

    #[test]
    fn collapse_edge_to_midpoint() {
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2]],
            ..Default::default()
        };
        collapse(&mut mesh, &[(0, 1)], false);
        assert!(mesh.faces.is_empty()); // triangle degenerated away
        assert!(mesh.verts.iter().any(|v| *v == [1.0, 0.0, 0.0]));
    }

    #[test]
    fn pointmerge_at_location() {
        let mut mesh = two_quads_sharing_seam();
        pointmerge(&mut mesh, &[1, 2], [1.5, 0.0, 0.0], None);
        assert!(mesh.verts.iter().any(|v| *v == [1.5, 0.0, 0.0]));
    }
}
