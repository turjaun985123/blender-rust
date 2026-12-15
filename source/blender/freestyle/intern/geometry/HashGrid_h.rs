//! HashGrid.h: sparse map-backed cell grid + GridHasher.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/HashGrid.h";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";
pub const HASH_MUL: u64 = 950706376;
pub const HASH_MOD: u64 = 2147483647;
pub fn grid_hash(p: [u32; 3]) -> u64 {
    let mut res = (p[0] as u64 * HASH_MUL) % HASH_MOD;
    res = (res + p[1] as u64 * HASH_MUL) % HASH_MOD;
    (res + p[2] as u64 * HASH_MUL) % HASH_MOD }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HashGrid { pub cells: std::collections::BTreeMap<[u32; 3], u64>,
    pub cells_nb: [u32; 3] }
impl HashGrid {
    pub fn new() -> Self { Self::default() }
    pub fn get_cell(&self, p: [u32; 3]) -> Option<u64> { self.cells.get(&p).copied() }
    pub fn fill_cell(&mut self, p: [u32; 3], cell: u64) { self.cells.insert(p, cell); }
    pub fn clear(&mut self) { self.cells.clear(); self.cells_nb = [0; 3]; }
    pub fn configure_cells(&mut self, cells_nb: [u32; 3]) { self.cells_nb = cells_nb; }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(grid_hash([0, 0, 0]), 0);
        assert_eq!(grid_hash([1, 0, 0]), HASH_MUL % HASH_MOD);
        let mut g = HashGrid::new(); g.configure_cells([4, 4, 4]);
        assert_eq!(g.get_cell([1, 2, 3]), None);
        g.fill_cell([1, 2, 3], 42); assert_eq!(g.get_cell([1, 2, 3]), Some(42));
        g.fill_cell([1, 2, 3], 43); assert_eq!(g.get_cell([1, 2, 3]), Some(43));
        g.clear(); assert!(g.cells.is_empty()); } }
