//! Inserts every face of every shape into the silhouette occluder grid.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WSFillGrid.cpp";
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
pub struct WSFillGrid { pub polygon_id: u32 }
impl WSFillGrid {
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
    #[test]
    fn ids_continue_across_fills() {
        let face = FaceInput { vertices: vec![[0.0; 3]], normal: [0.0, 0.0, 1.0] };
        let shapes = vec![vec![face]];
        let mut grid = Grid::default();
        let mut f = WSFillGrid::default();
        assert!(f.fill_grid(Some(&mut grid), Some(&shapes)));
        assert!(f.fill_grid(Some(&mut grid), Some(&shapes)));
        assert_eq!(grid.occluders.iter().map(|o| o.id).collect::<Vec<_>>(), vec![0, 1]);
        assert!(!f.fill_grid(None, None));
    }
}
