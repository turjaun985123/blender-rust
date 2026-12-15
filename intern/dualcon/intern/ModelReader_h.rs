//! `ModelReader`: the abstract input interface the octree scan
//! converter reads triangles through (sequential triangle/vertex
//! stream plus bounding box and counts).
//!
//! Dual-contouring conversion (write-only batch DUA2): the upstream
//! pure-virtual class becomes a trait. Pointer/bool returns become
//! `Option`; the concrete reader is in `dualcon_c_api_cpp.rs`.
//! `MEM_CXX_CLASS_ALLOC_FUNCS` has no Rust counterpart and is omitted.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/ModelReader.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written-partial: MEM alloc funcs omitted; pointer/bool returns as Option";

/// Triangle stand-in (full type in `GeoCommon_h.rs`; self-contained
/// copy so this file stands alone).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Triangle {
    pub vt: [[f32; 3]; 3],
}

/// Virtual input reader. Implementations stream triangles from the
/// current position; [`ModelReader::reset`] rewinds.
pub trait ModelReader {
    /// Next triangle with vertex coordinates, `None` at end of stream
    /// (upstream `Triangle *getNextTriangle()`, null at end).
    fn get_next_triangle(&mut self) -> Option<Triangle>;

    /// Next triangle as three indices (upstream `int
    /// getNextTriangle(int t[3])`, 0 at end of stream).
    fn get_next_triangle_indices(&mut self) -> Option<[i32; 3]>;

    /// Bounding box: returns `(origin, size)` where `size` is the
    /// root-cube edge length (upstream fills `origin[3]` and returns
    /// the size).
    fn get_bounding_box(&mut self) -> ([f32; 3], f32);

    /// Total number of triangles.
    fn get_num_triangles(&self) -> i32;

    /// Storage size in bytes (upstream `sizeof` of the reader).
    fn get_memory(&self) -> i32;

    /// Reset reading position to the start.
    fn reset(&mut self);

    /// Number of vertices (explicit-vertex models).
    fn get_num_vertices(&self) -> i32;

    /// Next vertex coordinate (explicit-vertex models).
    fn get_next_vertex(&mut self) -> Option<[f32; 3]>;

    /// Print reader info; no-op by default (upstream stub in the
    /// concrete reader).
    fn print_info(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    struct OneTri {
        done: bool,
    }

    impl ModelReader for OneTri {
        fn get_next_triangle(&mut self) -> Option<Triangle> {
            if self.done {
                None
            } else {
                self.done = true;
                Some(Triangle {
                    vt: [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                })
            }
        }
        fn get_next_triangle_indices(&mut self) -> Option<[i32; 3]> {
            None
        }
        fn get_bounding_box(&mut self) -> ([f32; 3], f32) {
            ([0.0; 3], 1.0)
        }
        fn get_num_triangles(&self) -> i32 {
            1
        }
        fn get_memory(&self) -> i32 {
            core::mem::size_of::<Self>() as i32
        }
        fn reset(&mut self) {
            self.done = false;
        }
        fn get_num_vertices(&self) -> i32 {
            3
        }
        fn get_next_vertex(&mut self) -> Option<[f32; 3]> {
            None
        }
    }

    #[test]
    fn trait_stream_and_reset() {
        let mut r = OneTri { done: false };
        assert!(r.get_next_triangle().is_some());
        assert!(r.get_next_triangle().is_none());
        r.reset();
        assert!(r.get_next_triangle().is_some());
        assert_eq!(r.get_num_triangles(), 1);
        assert_eq!(r.get_bounding_box().1, 1.0);
    }
}
