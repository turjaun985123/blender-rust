//! Grid.h: Cell, visitors, Grid, VirtualOccludersSet over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/Grid.h";
pub const ORIGINAL_LINES: u32 = 398;
pub const STATUS: &str = "written";
pub const MEM_TAGS: &[&str] = &["Freestyle:Cell","Freestyle:GridVisitor","Freestyle:Grid",
    "Freestyle:VirtualOccludersSet"];
pub type Vec3r = [f64; 3]; pub type Vec3u = [u32; 3];
pub type OccludersSet = Vec<u64>;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell { pub orig: Vec3r, pub occluders: OccludersSet }
impl Cell {
    pub fn new(orig: Vec3r) -> Self { Self { orig, occluders: Vec::new() } }
    pub fn add_occluder(&mut self, o: Option<u64>) { if let Some(o) = o { self.occluders.push(o); } }
    pub fn get_origin(&self) -> Vec3r { self.orig }
}
pub trait GridVisitor {
    fn discover_cell(&mut self, _cell: &Cell) {}
    fn examine_occluder(&mut self, _occ: u64) {}
    fn finish_cell(&mut self, _cell: &Cell) {}
    fn stop(&self) -> bool { false }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AllOccludersGridVisitor { pub occluders: OccludersSet }
impl AllOccludersGridVisitor { pub fn clear(&mut self) { self.occluders.clear(); } }
impl GridVisitor for AllOccludersGridVisitor {
    fn examine_occluder(&mut self, occ: u64) { self.occluders.push(occ); } }
#[derive(Clone, Debug, PartialEq)]
pub struct FirstIntersectionGridVisitor { pub u: f64, pub v: f64, pub t: f64,
    pub occluder: Option<u64>, pub ray_org: Vec3r, pub ray_dir: Vec3r,
    pub cell_size: Vec3r, pub current_cell_orig: Option<Vec3r> }
impl FirstIntersectionGridVisitor {
    pub fn new(ray_org: Vec3r, ray_dir: Vec3r, cell_size: Vec3r) -> Self {
        Self { u: 0.0, v: 0.0, t: f64::MAX, occluder: None, ray_org, ray_dir,
               cell_size, current_cell_orig: None } }
}
impl GridVisitor for FirstIntersectionGridVisitor {
    fn discover_cell(&mut self, cell: &Cell) { self.current_cell_orig = Some(cell.orig); }
    fn stop(&self) -> bool { self.occluder.is_some() } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid { pub timestamp: u32, pub cells_nb: Vec3u, pub cell_size: Vec3r,
    pub size: Vec3r, pub orig: Vec3r, pub ray_dir: Vec3r, pub current_cell: Vec3u,
    pub pt: Vec3r, pub t_end: f64, pub t: f64, pub occluders: OccludersSet,
    pub cells: std::collections::BTreeMap<Vec3u, Cell>,
    pub seen: std::collections::BTreeMap<u64, u32> }
impl Grid {
    pub fn new() -> Self { Self::default() }
    pub fn get_cell_coordinates(&self, p: Vec3r) -> Vec3u {
        let mut res = [0u32; 3];
        for i in 0..3 { let tmp = ((p[i] - self.orig[i]) / self.cell_size[i]) as i64;
            res[i] = if tmp < 0 { 0 }
                else if tmp as u32 >= self.cells_nb[i] { self.cells_nb[i] - 1 }
                else { tmp as u32 }; }
        res }
    pub fn get_cell(&self, coord: Vec3u) -> Option<&Cell> { self.cells.get(&coord) }
    pub fn get_cell_at_point(&self, p: Vec3r) -> Option<&Cell> {
        self.get_cell(self.get_cell_coordinates(p)) }
    pub fn fill_cell(&mut self, coord: Vec3u, cell: Cell) { self.cells.insert(coord, cell); }
    pub fn get_cell_origin(&self, coord: Vec3u) -> Vec3r {
        [self.orig[0] + coord[0] as f64 * self.cell_size[0],
         self.orig[1] + coord[1] as f64 * self.cell_size[1],
         self.orig[2] + coord[2] as f64 * self.cell_size[2]] }
    pub fn get_cell_box(&self, coord: Vec3u) -> (Vec3r, Vec3r) {
        let mn = self.get_cell_origin(coord);
        (mn, [mn[0]+self.cell_size[0], mn[1]+self.cell_size[1], mn[2]+self.cell_size[2]]) }
    pub fn add_occluder(&mut self, o: u64) { self.occluders.push(o); }
    pub fn get_origin(&self) -> Vec3r { self.orig }
    pub fn grid_size(&self) -> Vec3r { self.size }
    pub fn get_cell_size(&self) -> Vec3r { self.cell_size }
    pub fn display_debug(&self) -> String {
        format!("Cells nb: {:?}\nCell size: {:?}\nOrigin: {:?}\nOccluders nb: {}",
                self.cells_nb, self.cell_size, self.orig, self.occluders.len()) }
    /// castRayInternal: walk cells, examine each occluder once per timestamp.
    pub fn cast_ray_internal<V: GridVisitor>(&mut self, visitor: &mut V,
                                             next: &dyn Fn(&mut Grid) -> bool) {
        loop {
            if let Some(cell) = self.cells.get(&self.current_cell).cloned() {
                visitor.discover_cell(&cell);
                for occ in &cell.occluders {
                    if self.seen.get(occ) != Some(&self.timestamp) {
                        self.seen.insert(*occ, self.timestamp);
                        visitor.examine_occluder(*occ); } }
                visitor.finish_cell(&cell); }
            if visitor.stop() || !next(self) { break; } } }
}
/// Walks occluders cell by cell without building a set (stand-in iterator).
#[derive(Clone, Debug, PartialEq)]
pub struct VirtualOccludersSet { pub cells: Vec<OccludersSet>, pub cell_idx: usize, pub idx: usize }
impl VirtualOccludersSet {
    pub fn new(cells: Vec<OccludersSet>) -> Self { Self { cells, cell_idx: 0, idx: 0 } }
    fn first_from_next_cell(&mut self) -> Option<u64> {
        while self.cell_idx < self.cells.len() {
            if !self.cells[self.cell_idx].is_empty() {
                self.idx = 0; return self.next(); }
            self.cell_idx += 1; }
        None }
    pub fn begin(&mut self) -> Option<u64> { self.cell_idx = 0; self.idx = 0;
        if self.cells.is_empty() || self.cells[0].is_empty() { self.first_from_next_cell() }
        else { self.next() } }
    pub fn next(&mut self) -> Option<u64> { self.next_stop(false) }
    pub fn next_stop(&mut self, stop_on_new_cell: bool) -> Option<u64> {
        if self.cell_idx >= self.cells.len() { return None; }
        if self.idx < self.cells[self.cell_idx].len() {
            let v = self.cells[self.cell_idx][self.idx]; self.idx += 1; return Some(v); }
        self.cell_idx += 1; self.idx = 0;
        if stop_on_new_cell { return None; }
        self.first_from_next_cell() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut g = Grid::new();
        g.orig = [0.0; 3]; g.cell_size = [1.0; 3]; g.cells_nb = [2, 2, 2]; g.size = [2.0; 3];
        assert_eq!(g.get_cell_coordinates([0.5, 1.5, 9.0]), [0, 1, 1]);
        assert_eq!(g.get_cell_coordinates([-1.0, 0.0, 0.0]), [0, 0, 0]);
        assert_eq!(g.get_cell_box([1, 0, 0]), ([1.0,0.0,0.0], [2.0,1.0,1.0]));
        let mut cell = Cell::new([0.0; 3]); cell.add_occluder(Some(5)); cell.add_occluder(None);
        g.fill_cell([0, 0, 0], cell); g.timestamp = 1; g.current_cell = [0, 0, 0];
        let mut vis = AllOccludersGridVisitor::default();
        g.cast_ray_internal(&mut vis, &|_| false);
        assert_eq!(vis.occluders, vec![5]);
        let mut vos = VirtualOccludersSet::new(vec![vec![1, 2], vec![], vec![3]]);
        assert_eq!(vos.begin(), Some(1)); assert_eq!(vos.next(), Some(2));
        assert_eq!(vos.next(), Some(3)); assert_eq!(vos.next(), None); } }
