//! FastGrid.cpp: dense allocation, indexing, clear over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/FastGrid.cpp";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written";
/// Grid::configure stand-in result: origin, size, cells per axis, cell size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridConfig { pub orig: [f64; 3], pub size: [f64; 3],
    pub cells_nb: [u32; 3], pub cell_size: [f64; 3] }
pub fn grid_configure(orig: [f64; 3], size: [f64; 3], nb: u32) -> Result<GridConfig, String> {
    let mut orig = orig; let mut tmp = size;
    let vol = size[0] * size[1] * size[2];
    if vol == 0.0 {
        let (mut min, mut index, mut nzeros) = (f64::MAX, 0usize, 0);
        for i in 0..3 { if size[i] == 0.0 { nzeros += 1; index = i; }
            if size[i] != 0.0 && min > size[i] { min = size[i]; } }
        if nzeros > 1 { return Err("Warning: the 3D grid has more than one null dimension".into()); }
        tmp[index] = min; orig[index] -= min / 2.0; }
    let edge = (vol / nb as f64).powf(1.0 / 3.0);
    let mut cells_nb = [0u32; 3]; let mut cell_size = [0.0; 3];
    for i in 0..3 { cells_nb[i] = (tmp[i] / edge).floor() as u32 + 1;
        cell_size[i] = tmp[i] / cells_nb[i] as f64; }
    Ok(GridConfig { orig, size: tmp, cells_nb, cell_size }) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FastGrid { pub config: Option<GridConfig>, pub cells: Vec<Option<u64>> }
impl FastGrid {
    pub fn new() -> Self { Self::default() }
    pub fn clear(&mut self) { self.cells.clear(); self.config = None; }
    pub fn configure(&mut self, orig: [f64; 3], size: [f64; 3], nb: u32) -> Result<(), String> {
        let cfg = grid_configure(orig, size, nb)?;
        let n = (cfg.cells_nb[0] * cfg.cells_nb[1] * cfg.cells_nb[2]) as usize;
        self.cells = vec![None; n]; self.config = Some(cfg); Ok(()) }
    fn index(&self, p: [u32; 3]) -> Option<usize> { let c = self.config?;
        if p.iter().zip(c.cells_nb).any(|(a, b)| *a >= b) { return None; }
        Some((c.cells_nb[0] * (p[2] * c.cells_nb[1] + p[1]) + p[0]) as usize) }
    pub fn get_cell(&self, p: [u32; 3]) -> Option<u64> { self.index(p).and_then(|i| self.cells[i]) }
    pub fn fill_cell(&mut self, p: [u32; 3], cell: u64) -> bool {
        match self.index(p) { Some(i) => { self.cells[i] = Some(cell); true } None => false } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut g = FastGrid::new();
        g.configure([0.0; 3], [2.0, 2.0, 2.0], 8).unwrap();
        assert_eq!(g.config.unwrap().cells_nb, [3, 3, 3]);
        assert_eq!(g.cells.len(), 27);
        assert!(g.fill_cell([2, 2, 2], 5)); assert_eq!(g.get_cell([2, 2, 2]), Some(5));
        assert!(!g.fill_cell([3, 0, 0], 5));
        assert!(grid_configure([0.0; 3], [0.0, 0.0, 1.0], 1).is_err());
        g.clear(); assert!(g.cells.is_empty() && g.config.is_none()); } }
