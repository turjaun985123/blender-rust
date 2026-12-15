//! Filler inserting winged-edge faces as grid occluders (declaration).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WFillGrid.h";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";
pub type Vec3 = [f64; 3];
#[derive(Clone, Debug, PartialEq)]
pub struct FaceInput { pub vertices: Vec<Vec3>, pub normal: Vec3 }
#[derive(Clone, Debug, PartialEq)]
pub struct Occluder { pub id: u32, pub vertices: Vec<Vec3>, pub normal: Vec3, pub face_index: usize }
#[derive(Clone, Debug, Default)]
pub struct Grid { pub occluders: Vec<Occluder> }
impl Grid { pub fn insert_occluder(&mut self, o: Occluder) { self.occluders.push(o); } }
/// Optional references are indices into caller-owned stores; `None` = null.
#[derive(Clone, Debug, Default)]
pub struct WFillGrid { pub grid: Option<usize>, pub winged_edge: Option<usize>, pub polygon_id: u32 }
impl WFillGrid {
    pub fn new(grid: Option<usize>, winged_edge: Option<usize>) -> Self {
        Self { grid, winged_edge, polygon_id: 0 }
    }
    pub fn set_winged_edge(&mut self, we: Option<usize>) { if we.is_some() { self.winged_edge = we; } }
    pub fn set_grid(&mut self, grid: Option<usize>) { if grid.is_some() { self.grid = grid; } }
    pub fn next_polygon_id(&mut self) -> u32 { let id = self.polygon_id; self.polygon_id += 1; id }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn setters_ignore_none() {
        let mut f = WFillGrid::new(Some(1), Some(2));
        f.set_grid(None); f.set_winged_edge(None);
        assert_eq!((f.grid, f.winged_edge), (Some(1), Some(2)));
        assert_eq!((f.next_polygon_id(), f.next_polygon_id()), (0, 1));
    }
}
