//! HashGrid.cpp: clear/configure delegating to Grid over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/HashGrid.cpp";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";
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
pub struct HashGrid { pub config: Option<GridConfig>,
    pub cells: std::collections::BTreeMap<[u32; 3], u64>, pub occluders: Vec<u64> }
impl HashGrid {
    pub fn new() -> Self { Self::default() }
    /// Deletes cells, then Grid::clear (occluders + zeroed geometry).
    pub fn clear(&mut self) { self.cells.clear(); self.occluders.clear(); self.config = None; }
    pub fn configure(&mut self, orig: [f64; 3], size: [f64; 3], nb: u32) -> Result<(), String> {
        self.config = Some(grid_configure(orig, size, nb)?); Ok(()) }
    pub fn get_cell(&self, p: [u32; 3]) -> Option<u64> { self.cells.get(&p).copied() }
    pub fn fill_cell(&mut self, p: [u32; 3], cell: u64) { self.cells.insert(p, cell); }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut g = HashGrid::new();
        g.configure([0.0; 3], [1.0, 1.0, 1.0], 1).unwrap();
        assert_eq!(g.config.unwrap().cells_nb, [2, 2, 2]);
        g.fill_cell([0, 0, 0], 1); g.occluders.push(7);
        g.clear(); assert!(g.cells.is_empty() && g.occluders.is_empty() && g.config.is_none());
        assert!(grid_configure([0.0; 3], [0.0, 0.0, 1.0], 1).is_err()); } }
