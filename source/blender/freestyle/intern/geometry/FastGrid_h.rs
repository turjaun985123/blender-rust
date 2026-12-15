//! FastGrid.h: dense cell grid declaration over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/FastGrid.h";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:FastGrid";
pub const METHODS: &[&str] = &["clear", "configure", "getCell", "fillCell"];
/// Dense grid: cells stored explicitly (faster, more memory than HashGrid).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FastGrid { pub cells_nb: [u32; 3], pub cells: Vec<Option<u64>> }
impl FastGrid {
    pub fn new() -> Self { Self::default() }
    pub fn cells_size(&self) -> usize { self.cells.len() }
    pub fn index(&self, p: [u32; 3]) -> Option<usize> {
        if p[0] >= self.cells_nb[0] || p[1] >= self.cells_nb[1] || p[2] >= self.cells_nb[2] {
            return None; }
        Some((self.cells_nb[0] * (p[2] * self.cells_nb[1] + p[1]) + p[0]) as usize) }
    pub fn configure_cells(&mut self, cells_nb: [u32; 3]) {
        self.cells_nb = cells_nb;
        self.cells = vec![None; (cells_nb[0] * cells_nb[1] * cells_nb[2]) as usize]; }
    pub fn get_cell(&self, p: [u32; 3]) -> Option<u64> { self.index(p).and_then(|i| self.cells[i]) }
    pub fn fill_cell(&mut self, p: [u32; 3], cell: u64) -> bool {
        match self.index(p) { Some(i) => { self.cells[i] = Some(cell); true } None => false } }
    pub fn clear(&mut self) { self.cells.clear(); self.cells_nb = [0; 3]; }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut g = FastGrid::new(); g.configure_cells([2, 3, 4]);
        assert_eq!(g.cells_size(), 24); assert_eq!(g.index([1, 2, 3]), Some(23));
        assert_eq!(g.index([2, 0, 0]), None);
        assert!(g.fill_cell([1, 0, 0], 9)); assert_eq!(g.get_cell([1, 0, 0]), Some(9));
        assert_eq!(g.get_cell([0, 0, 0]), None); g.clear(); assert_eq!(g.cells_size(), 0); } }
