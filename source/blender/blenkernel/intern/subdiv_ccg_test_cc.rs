//! Tests for CCG grid coordinate indexing.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_ccg_test.cc";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

/// CCG key fields used by coordinate indexing (BKE_ccg.hh).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CcgKey {
    pub level: i32,
    pub elem_size: i32,
    pub grid_size: i32,
    pub grid_area: i32,
    pub grid_bytes: i32,
    pub normal_offset: i32,
    pub mask_offset: i32,
    pub has_normals: bool,
    pub has_mask: bool,
}

pub fn ccg_grid_size(level: i32) -> i32 {
    debug_assert!(level > 0);
    (1 << (level - 1)) + 1
}
pub fn ccg_grid_xy_to_index(grid_size: i32, x: i32, y: i32) -> i32 { y * grid_size + x }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubdivCcgCoord {
    pub grid_index: i32,
    pub x: i16,
    pub y: i16,
}

impl SubdivCcgCoord {
    pub fn from_index(key: &CcgKey, index: i32) -> Self {
        let grid_index = index / key.grid_area;
        let index_in_grid = index - grid_index * key.grid_area;
        Self { grid_index,
               x: (index_in_grid % key.grid_size) as i16,
               y: (index_in_grid / key.grid_size) as i16 }
    }
    pub fn to_index(&self, key: &CcgKey) -> i32 {
        key.grid_area * self.grid_index
            + ccg_grid_xy_to_index(key.grid_size, self.x as i32, self.y as i32)
    }
}

fn test_key() -> CcgKey {
    let level = 2;
    let grid_size = ccg_grid_size(level); // 3
    CcgKey { level, elem_size: 4, grid_size, grid_area: grid_size * grid_size,
             grid_bytes: grid_size * grid_size * 4,
             normal_offset: -1, mask_offset: -1, has_normals: false, has_mask: false }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn to_index() {
        let key = test_key();
        let coord = SubdivCcgCoord { grid_index: 2, x: 1, y: 1 };
        // (2 * 9) + (1 * 3) + 1
        assert_eq!(coord.to_index(&key), 22);
    }
    #[test]
    fn constructor_from_index() {
        let key = test_key();
        let coord = SubdivCcgCoord::from_index(&key, 22);
        assert_eq!(coord.grid_index, 2);
        assert_eq!(coord.x, 1);
        assert_eq!(coord.y, 1);
        // Round-trip over a few grids.
        for index in 0..key.grid_area * 5 {
            assert_eq!(SubdivCcgCoord::from_index(&key, index).to_index(&key), index);
        }
    }
}
