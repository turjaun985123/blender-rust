//! Inserts every face of every shape into the occluder grid as a polygon.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WFillGrid.cpp";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";
pub type Vec3 = [f64; 3];
#[derive(Clone, Debug, PartialEq)]
pub struct FaceInput { pub vertices: Vec<Vec3>, pub normal: Vec3 }
#[derive(Clone, Debug, PartialEq)]
pub struct Occluder { pub id: u32, pub vertices: Vec<Vec3>, pub normal: Vec3, pub face_index: usize }
#[derive(Clone, Debug, Default)]
pub struct Grid { pub occluders: Vec<Occluder> }
#[derive(Clone, Debug, Default)]
pub struct WFillGrid { pub polygon_id: u32 }
impl WFillGrid {
    /// `shapes`: face list per shape. No-op returning false if grid or
    /// winged-edge source is absent, matching the null checks upstream.
    pub fn fill_grid(&mut self, grid: Option<&mut Grid>, shapes: Option<&[Vec<FaceInput>]>) -> bool {
        let (Some(grid), Some(shapes)) = (grid, shapes) else { return false };
        let mut face_index = 0usize;
        for faces in shapes {
            for face in faces {
                let id = self.polygon_id; self.polygon_id += 1;
                grid.occluders.push(Occluder { id, vertices: face.vertices.clone(),
                    normal: face.normal, face_index });
                face_index += 1;
            }
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn face() -> FaceInput { FaceInput { vertices: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], normal: [0.0, 0.0, 1.0] } }
    #[test]
    fn fills_all_faces_with_sequential_ids() {
        let mut grid = Grid::default();
        let shapes = vec![vec![face(), face()], vec![face()]];
        let mut filler = WFillGrid::default();
        assert!(filler.fill_grid(Some(&mut grid), Some(&shapes)));
        assert_eq!(grid.occluders.iter().map(|o| o.id).collect::<Vec<_>>(), vec![0, 1, 2]);
        assert_eq!(grid.occluders[2].face_index, 2);
    }
    #[test]
    fn missing_inputs_are_noop() {
        let mut filler = WFillGrid::default();
        assert!(!filler.fill_grid(None, Some(&[])));
        let mut grid = Grid::default();
        assert!(!filler.fill_grid(Some(&mut grid), None));
        assert!(grid.occluders.is_empty());
    }
}
