//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_split_edges.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Upstream is a thin wrapper: tag input edges (optionally verts), call
//! `BM_mesh_edgesplit`, return tagged edges. The split lives in
//! `bmesh_tools` upstream; here it is implemented on a local indexed mesh:
//! faces are grouped by connectivity through untagged edges, and each
//! group beyond the first gets its own copy of a split-edge endpoint, so
//! faces no longer share vertices across the split. With `use_verts`,
//! only tagged vertices are duplicated.
//! Omissions: BMOperator slot plumbing, loop/custom-data duplication.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_split_edges.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

fn face_edges(face: &[usize]) -> Vec<(usize, usize)> {
    (0..face.len()).map(|i| (face[i], face[(i + 1) % face.len()])).collect()
}

fn key(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}

/// `bmo_split_edges_exec` equivalent. Returns the split edges as they exist
/// after the operation (one entry per copy).
pub fn split_edges(
    mesh: &mut Mesh,
    edges: &[(usize, usize)],
    verts: &[usize],
    use_verts: bool,
) -> Vec<(usize, usize)> {
    let tagged: Vec<(usize, usize)> = edges.iter().map(|&(a, b)| key(a, b)).collect();
    let is_tagged = |a: usize, b: usize| tagged.contains(&key(a, b));
    let vert_tagged = |v: usize| !use_verts || verts.contains(&v);

    // Union-find: faces joined by an untagged edge stay in one group and
    // keep sharing vertices; split edges separate groups.
    let nfaces = mesh.faces.len();
    let mut parent: Vec<usize> = (0..nfaces).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for i in 0..nfaces {
        for j in (i + 1)..nfaces {
            let joined = face_edges(&mesh.faces[i]).iter().any(|&(a, b)| {
                !is_tagged(a, b)
                    && face_edges(&mesh.faces[j]).iter().any(|&(c, d)| key(c, d) == key(a, b))
            });
            if joined {
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                if ri != rj {
                    parent[ri] = rj;
                }
            }
        }
    }

    // vertex -> [(group, vertex index used by that group)]
    let mut copies: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    for fi in 0..nfaces {
        let group = find(&mut parent, fi);
        let face = mesh.faces[fi].clone();
        let mut new_face = face.clone();
        for (ci, &v) in face.iter().enumerate() {
            let prev = face[(ci + face.len() - 1) % face.len()];
            let next = face[(ci + 1) % face.len()];
            if !((is_tagged(prev, v) || is_tagged(v, next)) && vert_tagged(v)) {
                continue;
            }
            let entry = copies.entry(v).or_default();
            if let Some(&(_, nv)) = entry.iter().find(|&&(g, _)| g == group) {
                new_face[ci] = nv;
            } else if entry.is_empty() {
                entry.push((group, v)); // first group keeps the original
            } else {
                let co = mesh.verts[v];
                mesh.verts.push(co);
                let nv = mesh.verts.len() - 1;
                entry.push((group, nv));
                new_face[ci] = nv;
            }
        }
        mesh.faces[fi] = new_face;
    }

    let mut out_edges = Vec::new();
    for &(a, b) in &tagged {
        for face in &mesh.faces {
            for (x, y) in face_edges(face) {
                let same = (mesh.verts[x] == mesh.verts[a] && mesh.verts[y] == mesh.verts[b])
                    || (mesh.verts[x] == mesh.verts[b] && mesh.verts[y] == mesh.verts[a]);
                if same && !out_edges.contains(&key(x, y)) {
                    out_edges.push(key(x, y));
                }
            }
        }
    }
    out_edges
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_quads() -> Mesh {
        Mesh {
            verts: vec![
                [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0],
            ],
            faces: vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]],
        }
    }

    #[test]
    fn split_shared_edge_disconnects_faces() {
        let mut mesh = two_quads();
        let out = split_edges(&mut mesh, &[(1, 2)], &[], false);
        assert_eq!(mesh.verts.len(), 8);
        assert_eq!(out.len(), 2);
        assert!(mesh.faces[0].iter().all(|v| !mesh.faces[1].contains(v)));
    }

    #[test]
    fn no_split_edges_is_identity() {
        let mut mesh = two_quads();
        split_edges(&mut mesh, &[], &[], false);
        assert_eq!(mesh.verts.len(), 6);
    }
}
