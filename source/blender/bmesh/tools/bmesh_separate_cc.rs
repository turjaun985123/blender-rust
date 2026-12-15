//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_separate.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//!
//! Disconnects the faces matched by a filter from all other faces, so
//! the two sets share no vertices (and therefore no edges).
//!
//! Omissions / model differences: this port is self-contained, so it
//! carries its own minimal mesh (vertices + polygonal faces) instead of
//! the real BMesh. There are no explicit edge/loop objects, disk/radial
//! cycles or custom-data layers: upstream's radial scan collecting the
//! loops to split (`BM_face_loop_separate_multi`) becomes a scan of the
//! matched faces for the shared vertex, and a duplicated vertex copies
//! position and tag only. The filter is evaluated once per face and
//! cached, where upstream re-evaluates it during the radial scan, so a
//! filter with side effects / changing answers behaves differently.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_separate.cc";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vert {
    pub co: [f32; 3],
    /// Element tag (`BM_ELEM_TAG`); used as scratch by the algorithm.
    pub tag: bool,
}

impl Vert {
    pub fn new(co: [f32; 3]) -> Self {
        Self { co, tag: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    /// Corner vertex indices, in winding order.
    pub verts: Vec<usize>,
    pub tag: bool,
}

impl Face {
    pub fn new(verts: Vec<usize>) -> Self {
        Self { verts, tag: false }
    }
}

/// Minimal polygon mesh: the slice of BMesh this tool needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub faces: Vec<Face>,
}

/// What one separation did (upstream returns nothing; reported here so
/// callers and tests need not diff the mesh).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeparateStats {
    pub faces_matched: usize,
    pub faces_unmatched: usize,
    /// Vertices duplicated because both sets used them.
    pub verts_split: usize,
}

/// Split all faces matching `filter` away from the rest
/// (`BM_mesh_separate_faces`). `filter` receives the face index; it is
/// the closure form of upstream's filter function + user data.
///
/// Vertex tags are clobbered, as upstream: every vertex starts tagged,
/// vertices of unmatched faces are untagged, and a matched face corner
/// found on an untagged (hence shared) vertex is moved to a fresh copy
/// of that vertex, shared by all matched faces using it.
pub fn bm_mesh_separate_faces(
    mesh: &mut Mesh,
    filter: &mut dyn FnMut(usize) -> bool,
) -> SeparateStats {
    // Partition face indices: matched first, unmatched after, in the
    // same spirit as upstream's two-ended fill of one array (order
    // within each part is not preserved upstream either).
    let mut matched: Vec<usize> = Vec::new();
    let mut unmatched: Vec<usize> = Vec::new();
    for fi in 0..mesh.faces.len() {
        if filter(fi) {
            matched.push(fi);
        } else {
            unmatched.push(fi);
        }
    }
    let mut stats = SeparateStats {
        faces_matched: matched.len(),
        faces_unmatched: unmatched.len(),
        verts_split: 0,
    };
    if matched.is_empty() || unmatched.is_empty() {
        return stats;
    }

    // Enable all vertex tags, then clear those used by unmatched faces.
    // A vertex still tagged afterwards is used only by matched faces.
    for v in &mut mesh.verts {
        v.tag = true;
    }
    for &fi in &unmatched {
        for &vi in &mesh.faces[fi].verts {
            if let Some(v) = mesh.verts.get_mut(vi) {
                v.tag = false;
            }
        }
    }

    // Walk matched faces; the first time a shared (untagged) vertex is
    // met, duplicate it and move every matched corner on it to the
    // copy, then re-tag the original so it is split only once.
    for &fi in &matched {
        let corners = mesh.faces[fi].verts.clone();
        for vi in corners {
            let shared = mesh.verts.get(vi).is_some_and(|v| !v.tag);
            if !shared {
                continue;
            }
            mesh.verts[vi].tag = true;
            let copy = mesh.verts[vi];
            let new_vi = mesh.verts.len();
            mesh.verts.push(copy);
            stats.verts_split += 1;
            for &mfi in &matched {
                for corner in &mut mesh.faces[mfi].verts {
                    if *corner == vi {
                        *corner = new_vi;
                    }
                }
            }
        }
    }
    stats
}

impl Mesh {
    pub fn separate_faces(&mut self, filter: &mut dyn FnMut(usize) -> bool) -> SeparateStats {
        bm_mesh_separate_faces(self, filter)
    }

    /// Vertices used by both a matched and an unmatched face; zero
    /// after a successful separation.
    pub fn shared_verts(&self, is_matched: impl Fn(usize) -> bool) -> Vec<usize> {
        let mut in_matched = vec![false; self.verts.len()];
        let mut in_unmatched = vec![false; self.verts.len()];
        for (fi, face) in self.faces.iter().enumerate() {
            let set = if is_matched(fi) {
                &mut in_matched
            } else {
                &mut in_unmatched
            };
            for &vi in &face.verts {
                if vi < set.len() {
                    set[vi] = true;
                }
            }
        }
        (0..self.verts.len())
            .filter(|&vi| in_matched[vi] && in_unmatched[vi])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two quads sharing the edge between verts 1 and 2.
    fn two_quads() -> Mesh {
        Mesh {
            verts: vec![
                Vert::new([0.0, 0.0, 0.0]),
                Vert::new([1.0, 0.0, 0.0]),
                Vert::new([1.0, 1.0, 0.0]),
                Vert::new([0.0, 1.0, 0.0]),
                Vert::new([2.0, 0.0, 0.0]),
                Vert::new([2.0, 1.0, 0.0]),
            ],
            faces: vec![Face::new(vec![0, 1, 2, 3]), Face::new(vec![1, 4, 5, 2])],
        }
    }

    #[test]
    fn shared_edge_verts_are_duplicated() {
        let mut mesh = two_quads();
        let stats = mesh.separate_faces(&mut |fi| fi == 0);
        assert_eq!(stats.faces_matched, 1);
        assert_eq!(stats.verts_split, 2);
        assert_eq!(mesh.verts.len(), 8);
        assert!(mesh.shared_verts(|fi| fi == 0).is_empty());
        // Copies keep the original positions.
        let moved: Vec<[f32; 3]> = mesh.faces[0].verts.iter().map(|&vi| mesh.verts[vi].co).collect();
        assert_eq!(
            moved,
            vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0]
            ]
        );
        // Unmatched face untouched.
        assert_eq!(mesh.faces[1].verts, vec![1, 4, 5, 2]);
    }

    #[test]
    fn matched_faces_keep_sharing_with_each_other() {
        // Three quads in a strip; separate the first two from the third.
        // The vertex shared only by the two matched quads must not split,
        // the two shared with the third split once each and both matched
        // faces move to the same copy.
        let mut mesh = Mesh {
            verts: (0..8)
                .map(|i| Vert::new([(i / 2) as f32, (i % 2) as f32, 0.0]))
                .collect(),
            faces: vec![
                Face::new(vec![0, 2, 3, 1]),
                Face::new(vec![2, 4, 5, 3]),
                Face::new(vec![4, 6, 7, 5]),
            ],
        };
        let stats = mesh.separate_faces(&mut |fi| fi < 2);
        assert_eq!(stats.verts_split, 2);
        assert!(mesh.shared_verts(|fi| fi < 2).is_empty());
        // Matched pair still shares its common edge vertices.
        assert_eq!(mesh.faces[0].verts[1], mesh.faces[1].verts[0]);
        assert_eq!(mesh.faces[0].verts[2], mesh.faces[1].verts[3]);
    }

    #[test]
    fn all_or_none_matched_is_a_no_op() {
        let mut mesh = two_quads();
        let stats = mesh.separate_faces(&mut |_| true);
        assert_eq!(stats.verts_split, 0);
        assert_eq!(mesh.verts.len(), 6);

        let mut mesh = two_quads();
        let stats = mesh.separate_faces(&mut |_| false);
        assert_eq!(stats.faces_matched, 0);
        assert_eq!(mesh.verts.len(), 6);
    }

    #[test]
    fn loose_and_unshared_verts_are_left_alone() {
        let mut mesh = two_quads();
        mesh.verts.push(Vert::new([9.0, 9.0, 9.0])); // loose vertex
        mesh.faces.push(Face::new(vec![6, 6, 6])); // degenerate, matched
        let stats = mesh.separate_faces(&mut |fi| fi == 2);
        assert_eq!(stats.verts_split, 0);
        assert_eq!(mesh.faces[2].verts, vec![6, 6, 6]);
    }
}
