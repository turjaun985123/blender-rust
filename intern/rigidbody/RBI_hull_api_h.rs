//! Rust mirror of `intern/rigidbody/RBI_hull_api.h` (Blender, GPL-2.0-or-later).
//!
//! Public C interface to Bullet's convex-hull computer. The caller hands in
//! a flat array of 3D points and gets back an opaque hull handle whose
//! vertices, directed edge loops and faces can be enumerated. The concrete
//! type behind the handle is Bullet's `btConvexHullComputer`; the bridge in
//! `rb_convex_hull_api.cpp` (mirrored in `rb_convex_hull_api_cpp.rs`) is
//! the only place that knows that.
//!
//! Conventions carried over from the header:
//! - Indices are plain `int`s; out-of-range indices are undefined behaviour
//!   in C and a panic in the Rust mirror.
//! - A "loop" is one directed half-edge of the hull. Every loop has a
//!   reversed twin loop running the opposite way between the same vertices.
//! - Face enumeration walks the loop ring of a face; `GetFaceLoops` yields
//!   loop indices, `GetFaceVertices` yields the target vertex of each loop.

pub const ORIGINAL_PATH: &str = "intern/rigidbody/RBI_hull_api.h";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

/// Opaque hull handle (`plConvexHull` in C, a pointer to a struct whose
/// only declared member is a dummy `int unused`).
///
/// In Rust the handle is the hull value itself; implementors of
/// [`PlConvexHullApi`] choose the concrete storage.
pub trait PlConvexHull {
    /// `plConvexHullNumVertices`
    fn num_vertices(&self) -> i32;
    /// `plConvexHullNumLoops` — number of directed half-edges.
    fn num_loops(&self) -> i32;
    /// `plConvexHullNumFaces`
    fn num_faces(&self) -> i32;
    /// `plConvexHullGetVertex` — coordinates plus the index the vertex had
    /// in the input array passed to compute.
    fn get_vertex(&self, n: i32) -> ([f32; 3], i32);
    /// `plConvexHullGetLoop` — `(v_from, v_to)` vertex indices of loop `n`.
    fn get_loop(&self, n: i32) -> (i32, i32);
    /// `plConvexHullGetReversedLoopIndex` — index of the twin loop.
    fn get_reversed_loop_index(&self, n: i32) -> i32;
    /// `plConvexHullGetFaceSize` — number of loops (== vertices) in face `n`.
    fn get_face_size(&self, n: i32) -> i32;
    /// `plConvexHullGetFaceLoops` — loop indices around face `n`, in ring
    /// order. The C version writes into a caller buffer sized by
    /// `plConvexHullGetFaceSize`; the mirror returns the vector.
    fn get_face_loops(&self, n: i32) -> Vec<i32>;
    /// `plConvexHullGetFaceVertices` — target vertex of each loop of face
    /// `n`, in ring order.
    fn get_face_vertices(&self, n: i32) -> Vec<i32>;
}

/// The two free functions of the header: construction and destruction.
/// Destruction (`plConvexHullDelete`) is plain `drop` in Rust, so only
/// compute needs a trait method; it is listed in [`FUNCTIONS`] regardless.
pub trait PlConvexHullApi {
    type Hull: PlConvexHull;

    /// `plConvexHullCompute(float (*coords)[3], int count)` — build the
    /// convex hull of `coords`. The C signature takes a raw pointer plus a
    /// count; the mirror takes the slice, whose length is the count.
    fn compute(coords: &[[f32; 3]]) -> Self::Hull;
}

/// Every function the header declares, in declaration order.
pub const FUNCTIONS: &[&str] = &[
    "plConvexHullCompute",
    "plConvexHullDelete",
    "plConvexHullNumVertices",
    "plConvexHullNumLoops",
    "plConvexHullNumFaces",
    "plConvexHullGetVertex",
    "plConvexHullGetLoop",
    "plConvexHullGetReversedLoopIndex",
    "plConvexHullGetFaceSize",
    "plConvexHullGetFaceLoops",
    "plConvexHullGetFaceVertices",
];

/// Include guard of the original header.
pub const INCLUDE_GUARD: &str = "__RB_HULL_API_H__";

/// The declarations sit inside `extern "C"` when compiled as C++.
pub const EXTERN_C: bool = true;

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal hull double proving the trait surface is implementable:
    /// a single triangle face with three loops.
    struct TriangleHull;

    impl PlConvexHull for TriangleHull {
        fn num_vertices(&self) -> i32 {
            3
        }
        fn num_loops(&self) -> i32 {
            3
        }
        fn num_faces(&self) -> i32 {
            1
        }
        fn get_vertex(&self, n: i32) -> ([f32; 3], i32) {
            ([n as f32, 0.0, 0.0], n)
        }
        fn get_loop(&self, n: i32) -> (i32, i32) {
            (n, (n + 1) % 3)
        }
        fn get_reversed_loop_index(&self, n: i32) -> i32 {
            n
        }
        fn get_face_size(&self, _n: i32) -> i32 {
            3
        }
        fn get_face_loops(&self, _n: i32) -> Vec<i32> {
            vec![0, 1, 2]
        }
        fn get_face_vertices(&self, _n: i32) -> Vec<i32> {
            vec![1, 2, 0]
        }
    }

    struct TriangleApi;
    impl PlConvexHullApi for TriangleApi {
        type Hull = TriangleHull;
        fn compute(_coords: &[[f32; 3]]) -> TriangleHull {
            TriangleHull
        }
    }

    #[test]
    fn function_list_matches_header() {
        assert_eq!(FUNCTIONS.len(), 11);
        assert_eq!(FUNCTIONS[0], "plConvexHullCompute");
        assert_eq!(FUNCTIONS[10], "plConvexHullGetFaceVertices");
        assert!(EXTERN_C);
    }

    #[test]
    fn trait_surface() {
        let hull = TriangleApi::compute(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        assert_eq!(hull.num_faces(), 1);
        assert_eq!(hull.get_loop(2), (2, 0));
        assert_eq!(hull.get_face_vertices(0), vec![1, 2, 0]);
        assert_eq!(hull.get_vertex(1), ([1.0, 0.0, 0.0], 1));
    }
}
