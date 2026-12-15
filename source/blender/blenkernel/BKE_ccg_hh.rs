//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_ccg.hh` (commit 7d892b4e).
//! Catmull-Clark grid (CCG) element layout and accessors.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_ccg.hh";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written";

/// Layout key for CCG grid elements. Each element is a flat `f32`
/// array: coordinate (3), optional extra layers, optional normal (3),
/// optional mask (1). Offsets here are in `f32` units; upstream
/// stores byte offsets (`elem_size`, `grid_bytes`, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CcgKey {
    pub level: i32,
    /// Number of `f32`s in each element.
    pub elem_floats: i32,
    /// Number of elements along each side of the grid.
    pub grid_size: i32,
    /// Number of elements in the grid (grid size squared).
    pub grid_area: i32,
    /// Offset of the normal (last three floats unless disabled).
    pub normal_offset: i32,
    /// Offset of the mask value; only valid if `has_mask`.
    pub mask_offset: i32,
    pub has_normals: bool,
    pub has_mask: bool,
}
impl CcgKey {
    pub fn new(level: i32, extra_layers: i32, has_normals: bool, has_mask: bool) -> Self {
        let grid_size = ccg_grid_size(level);
        let mut offset = 3 + extra_layers;
        let mask_offset = if has_mask { let o = offset; offset += 1; o } else { 0 };
        let normal_offset = if has_normals { let o = offset; offset += 3; o } else { 0 };
        Self {
            level, elem_floats: offset, grid_size, grid_area: grid_size * grid_size,
            normal_offset, mask_offset, has_normals, has_mask,
        }
    }
    /// Bytes in each element (upstream `elem_size`).
    pub fn elem_size(&self) -> i32 { self.elem_floats * 4 }
    /// Bytes in each grid (upstream `grid_bytes`).
    pub fn grid_bytes(&self) -> i32 { self.grid_area * self.elem_size() }
    pub fn alloc_grid(&self) -> Vec<f32> {
        vec![0.0; (self.grid_area * self.elem_floats) as usize]
    }
}
/// Element coordinate.
pub fn ccg_elem_co<'a>(_key: &CcgKey, elem: &'a [f32]) -> &'a [f32; 3] {
    elem[..3].try_into().unwrap()
}
pub fn ccg_elem_co_mut<'a>(_key: &CcgKey, elem: &'a mut [f32]) -> &'a mut [f32; 3] {
    (&mut elem[..3]).try_into().unwrap()
}
/// Element normal. Panics if normals are disabled, as upstream asserts.
pub fn ccg_elem_no<'a>(key: &CcgKey, elem: &'a [f32]) -> &'a [f32; 3] {
    assert!(key.has_normals);
    let o = key.normal_offset as usize;
    elem[o..o + 3].try_into().unwrap()
}
pub fn ccg_elem_no_mut<'a>(key: &CcgKey, elem: &'a mut [f32]) -> &'a mut [f32; 3] {
    assert!(key.has_normals);
    let o = key.normal_offset as usize;
    (&mut elem[o..o + 3]).try_into().unwrap()
}
/// Element mask value. Panics if mask is disabled.
pub fn ccg_elem_mask<'a>(key: &CcgKey, elem: &'a [f32]) -> &'a f32 {
    assert!(key.has_mask);
    &elem[key.mask_offset as usize]
}
pub fn ccg_elem_mask_mut<'a>(key: &CcgKey, elem: &'a mut [f32]) -> &'a mut f32 {
    assert!(key.has_mask);
    &mut elem[key.mask_offset as usize]
}
/// Element at `offset` elements from the grid start.
pub fn ccg_elem_offset<'a>(key: &CcgKey, grid: &'a [f32], offset: i32) -> &'a [f32] {
    let start = (offset * key.elem_floats) as usize;
    &grid[start..start + key.elem_floats as usize]
}
pub fn ccg_elem_offset_mut<'a>(key: &CcgKey, grid: &'a mut [f32], offset: i32) -> &'a mut [f32] {
    let start = (offset * key.elem_floats) as usize;
    &mut grid[start..start + key.elem_floats as usize]
}
pub fn ccg_grid_xy_to_index(grid_size: i32, x: i32, y: i32) -> i32 {
    y * grid_size + x
}
pub fn ccg_grid_elem<'a>(key: &CcgKey, grid: &'a [f32], x: i32, y: i32) -> &'a [f32] {
    ccg_elem_offset(key, grid, ccg_grid_xy_to_index(key.grid_size, x, y))
}
pub fn ccg_grid_elem_mut<'a>(key: &CcgKey, grid: &'a mut [f32], x: i32, y: i32) -> &'a mut [f32] {
    ccg_elem_offset_mut(key, grid, ccg_grid_xy_to_index(key.grid_size, x, y))
}
pub fn ccg_grid_elem_co<'a>(key: &CcgKey, grid: &'a [f32], x: i32, y: i32) -> &'a [f32; 3] {
    ccg_elem_co(key, ccg_grid_elem(key, grid, x, y))
}
pub fn ccg_grid_elem_no<'a>(key: &CcgKey, grid: &'a [f32], x: i32, y: i32) -> &'a [f32; 3] {
    ccg_elem_no(key, ccg_grid_elem(key, grid, x, y))
}
pub fn ccg_grid_elem_mask<'a>(key: &CcgKey, grid: &'a [f32], x: i32, y: i32) -> &'a f32 {
    ccg_elem_mask(key, ccg_grid_elem(key, grid, x, y))
}
pub fn ccg_elem_offset_co<'a>(key: &CcgKey, grid: &'a [f32], offset: i32) -> &'a [f32; 3] {
    ccg_elem_co(key, ccg_elem_offset(key, grid, offset))
}
/// Grid size for a subdivision level.
pub fn ccg_grid_size(level: i32) -> i32 {
    assert!(level > 0);
    (1 << (level - 1)) + 1
}
pub fn ccg_grid_factor(low_level: i32, high_level: i32) -> i32 {
    assert!(low_level > 0 && high_level > 0);
    assert!(low_level <= high_level);
    1 << (high_level - low_level)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_access() {
        assert_eq!(ccg_grid_size(1), 2);
        assert_eq!(ccg_grid_size(3), 5);
        assert_eq!(ccg_grid_factor(1, 3), 4);
        let key = CcgKey::new(2, 0, true, true);
        assert_eq!(key.grid_size, 3);
        let mut grid = key.alloc_grid();
        *ccg_elem_co_mut(&key, ccg_grid_elem_mut(&key, &mut grid, 1, 2)) = [1.0, 2.0, 3.0];
        *ccg_elem_mask_mut(&key, ccg_grid_elem_mut(&key, &mut grid, 1, 2)) = 0.5;
        assert_eq!(ccg_grid_elem_co(&key, &grid, 1, 2), &[1.0, 2.0, 3.0]);
        assert_eq!(*ccg_grid_elem_mask(&key, &grid, 1, 2), 0.5);
        assert_eq!(ccg_grid_elem_no(&key, &grid, 0, 0), &[0.0; 3]);
    }
}
