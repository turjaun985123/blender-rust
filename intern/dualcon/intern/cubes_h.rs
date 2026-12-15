//! `Cubes`: thin wrapper over the auto-generated marching-cubes
//! tables (triangle count and edge-index triples per sign mask).
//!
//! Dual-contouring conversion (write-only batch DUA2): upstream reads
//! the global `marching_cubes_numtri` / `marching_cubes_tris` arrays;
//! here the tables are borrowed slices (data in
//! `marching_cubes_table_cpp.rs`), so this file stays self-contained.
//! Out-of-range masks return 0 / zero indices instead of upstream's
//! unchecked indexing. `MEM_CXX_CLASS_ALLOC_FUNCS` is omitted.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/cubes.h";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: global tables borrowed as slices; MEM alloc funcs omitted";

/// Number of sign configurations (2^8 corners).
pub const TOTCONF: usize = 256;
/// Maximum triangles in any configuration.
pub const MAX_TRIS: usize = 10;

static EMPTY_NUMTRI: [i32; TOTCONF] = [0; TOTCONF];
static EMPTY_TRIS: [[[i32; 3]; MAX_TRIS]; TOTCONF] = [[[0; 3]; MAX_TRIS]; TOTCONF];

/// Wrapper for marching-cubes data.
#[derive(Clone, Copy, Debug)]
pub struct Cubes<'a> {
    numtri: &'a [i32; TOTCONF],
    tris: &'a [[[i32; 3]; MAX_TRIS]; TOTCONF],
}

impl<'a> Cubes<'a> {
    pub fn new(
        numtri: &'a [i32; TOTCONF],
        tris: &'a [[[i32; 3]; MAX_TRIS]; TOTCONF],
    ) -> Self {
        Self { numtri, tris }
    }

    /// Number of triangles for sign configuration `mask`
    /// (`getNumTriangle`).
    pub fn get_num_triangle(&self, mask: i32) -> i32 {
        self.numtri.get(mask as usize).copied().unwrap_or(0)
    }

    /// Edge-index triple of triangle `index` in configuration `mask`
    /// (`getTriangle`).
    pub fn get_triangle(&self, mask: i32, index: i32) -> [i32; 3] {
        self.tris
            .get(mask as usize)
            .and_then(|conf| conf.get(index as usize))
            .copied()
            .unwrap_or([0; 3])
    }
}

impl Default for Cubes<'static> {
    /// Empty (all-zero) tables.
    fn default() -> Self {
        Self::new(&EMPTY_NUMTRI, &EMPTY_TRIS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_and_out_of_range() {
        let mut numtri = [0i32; TOTCONF];
        numtri[1] = 1;
        numtri[255] = 0;
        let mut tris = [[[0i32; 3]; MAX_TRIS]; TOTCONF];
        tris[1][0] = [0, 8, 3];
        let cubes = Cubes::new(&numtri, &tris);
        assert_eq!(cubes.get_num_triangle(1), 1);
        assert_eq!(cubes.get_triangle(1, 0), [0, 8, 3]);
        assert_eq!(cubes.get_num_triangle(256), 0);
        assert_eq!(cubes.get_triangle(-1, 0), [0; 3]);
        assert_eq!(Cubes::default().get_num_triangle(7), 0);
    }
}
