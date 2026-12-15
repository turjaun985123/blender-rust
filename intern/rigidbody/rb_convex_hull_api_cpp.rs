//! Rust mirror of `intern/rigidbody/rb_convex_hull_api.cpp`
//! (Blender, GPL-2.0-or-later).
//!
//! The original is a thin bridge over Bullet's `btConvexHullComputer`:
//! compute allocates the computer, runs it over the caller's points with
//! zero shrink/clamp, and hands the pointer back as the opaque
//! `plConvexHull`; every accessor reinterprets the handle and reads the
//! computer's `vertices`, `edges` and `faces` arrays. Face walks follow
//! `Edge::getNextEdgeOfFace()` around the ring starting at
//! `edges[faces[n]]`, and loop indices are pointer differences into the
//! edge array.
//!
//! Mirror strategy (rigidbody convention): the bridge logic is real, the
//! Bullet object is a stand-in. [`BtConvexHullComputer`] holds the same
//! three arrays Bullet exposes — vertices with their original input
//! indices, directed edges with reverse/next-of-face links, and one
//! starting-edge index per face — and each `pl_convex_hull_*` function
//! records the Bullet call it stands for in the hull's call log before
//! reading the stand-in. The hull itself is computed by an exact
//! brute-force face enumeration (every point triple whose plane has all
//! points on one side), which merges coplanar points into polygonal faces like Bullet
//! but is O(n^4), has no shrink/clamp support, and
//! has none of Bullet's degenerate-input repair; that difference is the
//! named omission in `STATUS`.

pub const ORIGINAL_PATH: &str = "intern/rigidbody/rb_convex_hull_api.cpp";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: btConvexHullComputer exact algorithm omitted (degenerate-input repair, shrink/clamp, flat/coplanar hulls); O(n^4) brute-force hull with coplanar-face merging over stand-in arrays, Bullet calls recorded";

/// One directed half-edge, mirroring `btConvexHullComputer::Edge` as the
/// bridge uses it: source/target vertices, the reversed twin edge, and
/// the next edge around the same face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HullEdge {
    pub source_vertex: i32,
    pub target_vertex: i32,
    /// Index of the twin edge (`getReverseEdge()` as an array offset).
    pub reverse_edge: i32,
    /// Index of the next edge of the same face (`getNextEdgeOfFace()`).
    pub next_edge_of_face: i32,
}

/// Stand-in for `btConvexHullComputer` after `compute(...)` has run.
#[derive(Debug, Clone, Default)]
pub struct BtConvexHullComputer {
    /// Hull vertices (`computer->vertices`).
    pub vertices: Vec<[f32; 3]>,
    /// Input index of each hull vertex (`computer->original_vertex_index`).
    pub original_vertex_index: Vec<i32>,
    /// Directed edges (`computer->edges`); the bridge's "loops".
    pub edges: Vec<HullEdge>,
    /// First edge index of each face (`computer->faces`).
    pub faces: Vec<i32>,
    /// Bullet calls this stand-in has recorded, in order.
    pub bullet_calls: Vec<String>,
}

impl BtConvexHullComputer {
    /// `btConvexHullComputer::compute(coords, stride, count, 0, 0)` as the
    /// bridge calls it: stride is `sizeof(*coords)` (12 bytes), shrink and
    /// clamp are both zero.
    fn compute(coords: &[[f32; 3]]) -> Self {
        let mut computer = BtConvexHullComputer {
            bullet_calls: vec![format!(
                "btConvexHullComputer::compute(coords, stride=12, count={}, shrink=0, clamp=0)",
                coords.len()
            )],
            ..Default::default()
        };
        computer.build_hull(coords);
        computer
    }

    /// Brute-force hull: a triple of input points spans a hull face when
    /// every other point lies on one side of its plane. Exact duplicates
    /// keep only their first occurrence, matching the original-index
    /// bookkeeping. Fewer than four distinct, non-coplanar points yield an
    /// empty hull, as does a fully coplanar set (Bullet would still emit
    /// a flat hull; see `STATUS`).
    fn build_hull(&mut self, coords: &[[f32; 3]]) {
        // Dedupe, remembering where each surviving point came from.
        let mut points: Vec<[f32; 3]> = Vec::new();
        let mut origin: Vec<i32> = Vec::new();
        for (i, p) in coords.iter().enumerate() {
            if !points.contains(p) {
                points.push(*p);
                origin.push(i as i32);
            }
        }
        let n = points.len();
        if n < 4 {
            return;
        }

        const EPS: f32 = 1e-6;
        // Supporting planes of the hull, grouped so coplanar points end
        // up on one polygonal face instead of overlapping triangles:
        // (outward unit normal, plane offset, point indices on the plane).
        let mut planes: Vec<([f32; 3], f32, Vec<usize>)> = Vec::new();
        for i in 0..n {
            for j in (i + 1)..n {
                for k in (j + 1)..n {
                    let (a, b, c) = (points[i], points[j], points[k]);
                    let raw = cross(sub(b, a), sub(c, a));
                    let len = dot(raw, raw).sqrt();
                    if len <= EPS {
                        continue; // collinear triple spans no face
                    }
                    let mut normal = [raw[0] / len, raw[1] / len, raw[2] / len];
                    let mut pos = false;
                    let mut neg = false;
                    for (m, p) in points.iter().enumerate() {
                        if m == i || m == j || m == k {
                            continue;
                        }
                        let d = dot(normal, sub(*p, a));
                        if d > EPS {
                            pos = true;
                        } else if d < -EPS {
                            neg = true;
                        }
                        if pos && neg {
                            break;
                        }
                    }
                    if pos == neg {
                        continue; // interior plane, or everything coplanar
                    }
                    if pos {
                        // Interior is along +normal; flip to face outward.
                        normal = [-normal[0], -normal[1], -normal[2]];
                    }
                    let offset = dot(normal, a);
                    let plane_idx = match planes.iter().position(|(pn, po, _)| {
                        dot(*pn, normal) > 1.0 - 1e-4 && (*po - offset).abs() < 1e-4
                    }) {
                        Some(idx) => idx,
                        None => {
                            planes.push((normal, offset, Vec::new()));
                            planes.len() - 1
                        }
                    };
                    let members = &mut planes[plane_idx].2;
                    for idx in [i, j, k] {
                        if !members.contains(&idx) {
                            members.push(idx);
                        }
                    }
                    // Any other point lying in this plane joins the face.
                    for (m, p) in points.iter().enumerate() {
                        if (dot(normal, *p) - offset).abs() <= EPS && !members.contains(&m) {
                            members.push(m);
                        }
                    }
                }
            }
        }
        if planes.is_empty() {
            return;
        }

        // Order each face's points around its centroid, wound so the
        // polygon normal matches the outward plane normal.
        let mut tris: Vec<Vec<usize>> = Vec::new();
        for (normal, _, members) in &planes {
            if members.len() < 3 {
                continue;
            }
            let mut centroid = [0.0f32; 3];
            for &idx in members {
                for axis in 0..3 {
                    centroid[axis] += points[idx][axis] / members.len() as f32;
                }
            }
            let seed = if normal[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let u_raw = cross(*normal, seed);
            let u_len = dot(u_raw, u_raw).sqrt();
            let u = [u_raw[0] / u_len, u_raw[1] / u_len, u_raw[2] / u_len];
            let v = cross(*normal, u);
            let mut ring = members.clone();
            ring.sort_by(|&x, &y| {
                let angle = |idx: usize| {
                    let d = sub(points[idx], centroid);
                    dot(d, v).atan2(dot(d, u))
                };
                angle(x).partial_cmp(&angle(y)).unwrap()
            });
            // Newell normal of the ring; reverse if it faces inward.
            let mut newell = [0.0f32; 3];
            for e in 0..ring.len() {
                let p = points[ring[e]];
                let q = points[ring[(e + 1) % ring.len()]];
                newell[0] += (p[1] - q[1]) * (p[2] + q[2]);
                newell[1] += (p[2] - q[2]) * (p[0] + q[0]);
                newell[2] += (p[0] - q[0]) * (p[1] + q[1]);
            }
            if dot(newell, *normal) < 0.0 {
                ring.reverse();
            }
            tris.push(ring);
        }
        if tris.is_empty() {
            return;
        }

        // Compact to the vertices actually on the hull, in first-use order.
        let mut remap = vec![usize::MAX; n];
        for tri in &tris {
            for &idx in tri {
                if remap[idx] == usize::MAX {
                    remap[idx] = self.vertices.len();
                    self.vertices.push(points[idx]);
                    self.original_vertex_index.push(origin[idx]);
                }
            }
        }

        // Edges: one per face side, linked in ring order; twins matched
        // by reversed endpoints afterwards.
        for tri in &tris {
            let base = self.edges.len() as i32;
            self.faces.push(base);
            for e in 0..tri.len() {
                self.edges.push(HullEdge {
                    source_vertex: remap[tri[e]] as i32,
                    target_vertex: remap[tri[(e + 1) % tri.len()]] as i32,
                    reverse_edge: -1,
                    next_edge_of_face: base + ((e + 1) % tri.len()) as i32,
                });
            }
        }
        for e in 0..self.edges.len() {
            let (from, to) = (self.edges[e].source_vertex, self.edges[e].target_vertex);
            if let Some(twin) = self
                .edges
                .iter()
                .position(|o| o.source_vertex == to && o.target_vertex == from)
            {
                self.edges[e].reverse_edge = twin as i32;
            }
        }
    }

    fn record(&mut self, call: &str) {
        self.bullet_calls.push(call.to_string());
    }

    /// Walk the loop ring of face `n` exactly as the bridge does: start at
    /// `edges[faces[n]]`, follow next-of-face until back at the start.
    fn face_ring(&self, n: i32) -> Vec<i32> {
        let start = self.faces[n as usize];
        let mut ring = Vec::new();
        let mut edge = start;
        loop {
            ring.push(edge);
            edge = self.edges[edge as usize].next_edge_of_face;
            if edge == start {
                break;
            }
        }
        ring
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The opaque handle: in C a `plConvexHull` pointer reinterpreted to and
/// from `btConvexHullComputer *`; here the stand-in value itself.
pub type PlConvexHull = BtConvexHullComputer;

/// `plConvexHullCompute(float (*coords)[3], int count)`.
pub fn pl_convex_hull_compute(coords: &[[f32; 3]]) -> PlConvexHull {
    BtConvexHullComputer::compute(coords)
}

/// `plConvexHullDelete` — `delete computer`; plain drop in Rust, kept as a
/// named function so call sites mirror the original.
pub fn pl_convex_hull_delete(_hull: PlConvexHull) {}

/// `plConvexHullNumVertices` — `computer->vertices.size()`.
pub fn pl_convex_hull_num_vertices(hull: &mut PlConvexHull) -> i32 {
    hull.record("btConvexHullComputer::vertices.size()");
    hull.vertices.len() as i32
}

/// `plConvexHullNumLoops` — `computer->edges.size()`.
pub fn pl_convex_hull_num_loops(hull: &mut PlConvexHull) -> i32 {
    hull.record("btConvexHullComputer::edges.size()");
    hull.edges.len() as i32
}

/// `plConvexHullNumFaces` — `computer->faces.size()`.
pub fn pl_convex_hull_num_faces(hull: &mut PlConvexHull) -> i32 {
    hull.record("btConvexHullComputer::faces.size()");
    hull.faces.len() as i32
}

/// `plConvexHullGetVertex` — coordinates and original input index of
/// vertex `n`. Out-of-range `n` panics (undefined behaviour in C).
pub fn pl_convex_hull_get_vertex(hull: &mut PlConvexHull, n: i32) -> ([f32; 3], i32) {
    hull.record("btConvexHullComputer::vertices[n], original_vertex_index[n]");
    (
        hull.vertices[n as usize],
        hull.original_vertex_index[n as usize],
    )
}

/// `plConvexHullGetLoop` — `(v_from, v_to)` of loop `n`, via
/// `edges[n].getSourceVertex()` / `getTargetVertex()`.
pub fn pl_convex_hull_get_loop(hull: &mut PlConvexHull, n: i32) -> (i32, i32) {
    hull.record("btConvexHullComputer::Edge::getSourceVertex()/getTargetVertex()");
    let edge = hull.edges[n as usize];
    (edge.source_vertex, edge.target_vertex)
}

/// `plConvexHullGetReversedLoopIndex` — `edges[n].getReverseEdge() -
/// &edges[0]`, i.e. the twin edge's array index.
pub fn pl_convex_hull_get_reversed_loop_index(hull: &mut PlConvexHull, n: i32) -> i32 {
    hull.record("btConvexHullComputer::Edge::getReverseEdge() - &edges[0]");
    hull.edges[n as usize].reverse_edge
}

/// `plConvexHullGetFaceSize` — count of the face's loop ring.
pub fn pl_convex_hull_get_face_size(hull: &mut PlConvexHull, n: i32) -> i32 {
    hull.record("walk Edge::getNextEdgeOfFace() from edges[faces[n]] (count)");
    hull.face_ring(n).len() as i32
}

/// `plConvexHullGetFaceLoops` — loop indices around face `n`
/// (`loops[count] = e - &edges[0]` in C).
pub fn pl_convex_hull_get_face_loops(hull: &mut PlConvexHull, n: i32) -> Vec<i32> {
    hull.record("walk Edge::getNextEdgeOfFace() from edges[faces[n]] (loop indices)");
    hull.face_ring(n)
}

/// `plConvexHullGetFaceVertices` — target vertex of each loop of face `n`.
pub fn pl_convex_hull_get_face_vertices(hull: &mut PlConvexHull, n: i32) -> Vec<i32> {
    hull.record("walk Edge::getNextEdgeOfFace() from edges[faces[n]] (target vertices)");
    hull.face_ring(n)
        .iter()
        .map(|&e| hull.edges[e as usize].target_vertex)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unit tetrahedron: 4 vertices, 4 triangular faces, 12 loops.
    fn tetrahedron() -> PlConvexHull {
        pl_convex_hull_compute(&[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ])
    }

    #[test]
    fn tetrahedron_counts() {
        let mut hull = tetrahedron();
        assert_eq!(pl_convex_hull_num_vertices(&mut hull), 4);
        assert_eq!(pl_convex_hull_num_faces(&mut hull), 4);
        assert_eq!(pl_convex_hull_num_loops(&mut hull), 12);
        for f in 0..4 {
            assert_eq!(pl_convex_hull_get_face_size(&mut hull, f), 3);
            assert_eq!(pl_convex_hull_get_face_loops(&mut hull, f).len(), 3);
            assert_eq!(pl_convex_hull_get_face_vertices(&mut hull, f).len(), 3);
        }
    }

    #[test]
    fn loops_have_reversed_twins() {
        let mut hull = tetrahedron();
        for n in 0..pl_convex_hull_num_loops(&mut hull) {
            let (from, to) = pl_convex_hull_get_loop(&mut hull, n);
            let twin = pl_convex_hull_get_reversed_loop_index(&mut hull, n);
            assert!(twin >= 0 && twin != n);
            assert_eq!(pl_convex_hull_get_loop(&mut hull, twin), (to, from));
            assert_eq!(pl_convex_hull_get_reversed_loop_index(&mut hull, twin), n);
        }
    }

    #[test]
    fn interior_and_duplicate_points_are_dropped() {
        let mut hull = pl_convex_hull_compute(&[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [0.0, 0.0, 2.0],
            [0.25, 0.25, 0.25], // interior
            [2.0, 0.0, 0.0],    // duplicate of index 1
        ]);
        assert_eq!(pl_convex_hull_num_vertices(&mut hull), 4);
        let originals: Vec<i32> = (0..4)
            .map(|n| pl_convex_hull_get_vertex(&mut hull, n).1)
            .collect();
        assert!(!originals.contains(&4) && !originals.contains(&5));
        assert!(hull.bullet_calls[0].contains("btConvexHullComputer::compute"));
    }

    #[test]
    fn cube_faces_are_quads() {
        let mut pts = Vec::new();
        for x in [0.0f32, 1.0] {
            for y in [0.0f32, 1.0] {
                for z in [0.0f32, 1.0] {
                    pts.push([x, y, z]);
                }
            }
        }
        let mut hull = pl_convex_hull_compute(&pts);
        assert_eq!(pl_convex_hull_num_vertices(&mut hull), 8);
        // Coplanar corners merge into 6 quad faces, 24 loops.
        assert_eq!(pl_convex_hull_num_faces(&mut hull), 6);
        assert_eq!(pl_convex_hull_num_loops(&mut hull), 24);
        for f in 0..6 {
            assert_eq!(pl_convex_hull_get_face_size(&mut hull, f), 4);
        }
        pl_convex_hull_delete(hull);
    }

    #[test]
    fn degenerate_inputs_are_empty() {
        let mut hull = pl_convex_hull_compute(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
        assert_eq!(pl_convex_hull_num_vertices(&mut hull), 0);
        assert_eq!(pl_convex_hull_num_faces(&mut hull), 0);
        let mut flat = pl_convex_hull_compute(&[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ]);
        assert_eq!(pl_convex_hull_num_faces(&mut flat), 0);
    }
}
