//! Silhouette-grid filler declaration (sibling of `WFillGrid`).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WSFillGrid.h";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";
pub type Vec3 = [f64; 3];
#[derive(Clone, Debug, PartialEq)]
pub struct FaceInput { pub vertices: Vec<Vec3>, pub normal: Vec3 }
#[derive(Clone, Debug, PartialEq)]
pub struct Occluder { pub id: u32, pub vertices: Vec<Vec3>, pub normal: Vec3, pub face_index: usize }
#[derive(Clone, Debug, Default)]
pub struct Grid { pub occluders: Vec<Occluder> }
impl Grid { pub fn insert_occluder(&mut self, o: Occluder) { self.occluders.push(o); } }
#[derive(Clone, Debug, Default)]
pub struct WSFillGrid { pub grid: Option<usize>, pub winged_edge: Option<usize>, pub polygon_id: u32 }
impl WSFillGrid {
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
    fn defaults_and_setters() {
        let mut f = WSFillGrid::default();
        assert_eq!((f.grid, f.winged_edge, f.polygon_id), (None, None, 0));
        f.set_grid(Some(3)); f.set_grid(None);
        assert_eq!(f.grid, Some(3));
    }
}
