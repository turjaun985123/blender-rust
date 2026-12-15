//! Paint-mask evaluation over CCG grids: maps a ptex face + UV to the
//! per-corner grid paint mask and samples it nearest-neighbour.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_ccg_mask.cc";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written-partial: CustomData CD_GRID_PAINT_MASK layer lookup replaced by an explicit optional mask slice";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PolyCornerIndex {
    pub face_index: i32,
    pub corner: i32,
}

/// One corner's paint mask grid; empty data reads as zero.
#[derive(Clone, Debug, Default)]
pub struct GridPaintMask {
    pub level: i32,
    pub data: Vec<f32>,
}

pub fn grid_size_from_level(level: i32) -> i32 { (1 << (level - 1)) + 1 }

/// Rotate a quad UV into the quadrant of its nearest corner
/// (subdiv_inline.hh), returning corner index and corner-local UV.
pub fn rotate_quad_to_corner(u: f32, v: f32) -> (i32, f32, f32) {
    if u <= 0.5 && v <= 0.5 {
        (0, 2.0 * u, 2.0 * v)
    } else if u > 0.5 && v <= 0.5 {
        (1, 2.0 * v, 2.0 * (1.0 - u))
    } else if u > 0.5 && v > 0.5 {
        (2, 2.0 * (1.0 - u), 2.0 * (1.0 - v))
    } else {
        (3, 2.0 * (1.0 - v), 2.0 * u)
    }
}

pub fn ptex_face_uv_to_grid_uv(u: f32, v: f32) -> (f32, f32) { (1.0 - v, 1.0 - u) }

pub struct GridPaintMaskData {
    /// Face corner offsets (size = faces + 1).
    pub faces: Vec<i32>,
    pub grid_paint_mask: Vec<GridPaintMask>,
    /// Indexed by ptex face; quads map to their first corner.
    pub ptex_face_corner: Vec<PolyCornerIndex>,
}

pub struct SubdivCcgMaskEvaluator {
    pub data: Option<Box<GridPaintMaskData>>,
}

pub fn count_num_ptex_faces(faces: &[i32]) -> i32 {
    faces.windows(2).map(|w| { let size = w[1] - w[0]; if size == 4 { 1 } else { size } }).sum()
}

fn mask_data_init_mapping(data: &mut GridPaintMaskData) {
    let mut mapping = Vec::with_capacity(count_num_ptex_faces(&data.faces) as usize);
    for face_index in 0..data.faces.len().saturating_sub(1) {
        let size = data.faces[face_index + 1] - data.faces[face_index];
        if size == 4 {
            mapping.push(PolyCornerIndex { face_index: face_index as i32, corner: 0 });
        } else {
            for corner in 0..size {
                mapping.push(PolyCornerIndex { face_index: face_index as i32, corner });
            }
        }
    }
    data.ptex_face_corner = mapping;
}

/// Resolve ptex face + UV to (mask grid index, grid u, grid v, corner).
fn mask_get_grid_and_coord(data: &GridPaintMaskData, ptex_face_index: i32,
                           u: f32, v: f32) -> (usize, f32, f32, i32) {
    let poly_corner = data.ptex_face_corner[ptex_face_index as usize];
    let face_start = data.faces[poly_corner.face_index as usize];
    let face_size = data.faces[poly_corner.face_index as usize + 1] - face_start;
    let start_grid_index = face_start + poly_corner.corner;
    if face_size == 4 {
        let (corner, corner_u, corner_v) = rotate_quad_to_corner(u, v);
        let (grid_u, grid_v) = ptex_face_uv_to_grid_uv(corner_u, corner_v);
        ((start_grid_index + corner) as usize, grid_u, grid_v, corner)
    } else {
        let (grid_u, grid_v) = ptex_face_uv_to_grid_uv(u, v);
        (start_grid_index as usize, grid_u, grid_v, 0)
    }
}

pub fn read_mask_grid(mask_grid: &GridPaintMask, grid_u: f32, grid_v: f32) -> f32 {
    if mask_grid.data.is_empty() { return 0.0; }
    let grid_size = grid_size_from_level(mask_grid.level);
    let x = (grid_u * (grid_size - 1) as f32).round() as i32;
    let y = (grid_v * (grid_size - 1) as f32).round() as i32;
    mask_grid.data[(y * grid_size + x) as usize]
}

impl SubdivCcgMaskEvaluator {
    pub fn eval_mask(&self, ptex_face_index: i32, u: f32, v: f32) -> f32 {
        let Some(data) = &self.data else { return 0.0; };
        let (grid_index, grid_u, grid_v, _corner) =
            mask_get_grid_and_coord(data, ptex_face_index, u, v);
        read_mask_grid(&data.grid_paint_mask[grid_index], grid_u, grid_v)
    }
    /// Free the evaluator data (not the evaluator itself).
    pub fn free(&mut self) { self.data = None; }
}

/// Initialise from paint masks; false when the mesh has no mask layer.
pub fn subdiv_ccg_mask_init_from_paint(evaluator: &mut SubdivCcgMaskEvaluator,
                                       faces: &[i32],
                                       grid_paint_mask: Option<Vec<GridPaintMask>>) -> bool {
    let Some(grid_paint_mask) = grid_paint_mask else { return false; };
    let mut data = Box::new(GridPaintMaskData {
        faces: faces.to_vec(), grid_paint_mask, ptex_face_corner: Vec::new(),
    });
    mask_data_init_mapping(&mut data);
    evaluator.data = Some(data);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quad_and_triangle_mapping_and_sampling() {
        // One quad (corners 0..4) and one triangle (4..7).
        let faces = [0, 4, 7];
        assert_eq!(count_num_ptex_faces(&faces), 1 + 3);
        let masks: Vec<GridPaintMask> = (0..7).map(|i| GridPaintMask {
            level: 2, data: vec![i as f32; 9],
        }).collect();
        let mut evaluator = SubdivCcgMaskEvaluator { data: None };
        assert!(subdiv_ccg_mask_init_from_paint(&mut evaluator, &faces, Some(masks)));
        // Quad ptex face 0, UV in corner-2 quadrant -> grid 2.
        assert_eq!(evaluator.eval_mask(0, 0.75, 0.75), 2.0);
        assert_eq!(evaluator.eval_mask(0, 0.25, 0.25), 0.0);
        // Triangle ptex faces map to corners 4,5,6.
        assert_eq!(evaluator.eval_mask(1, 0.0, 0.0), 4.0);
        assert_eq!(evaluator.eval_mask(3, 0.0, 0.0), 6.0);
        evaluator.free();
        assert_eq!(evaluator.eval_mask(0, 0.0, 0.0), 0.0);
        // No mask layer -> false.
        assert!(!subdiv_ccg_mask_init_from_paint(&mut evaluator, &faces, None));
    }
    #[test]
    fn empty_grid_reads_zero_and_nearest_sampling() {
        assert_eq!(read_mask_grid(&GridPaintMask::default(), 0.5, 0.5), 0.0);
        let grid = GridPaintMask { level: 2, data: (0..9).map(|i| i as f32).collect() };
        assert_eq!(read_mask_grid(&grid, 1.0, 1.0), 8.0);
        assert_eq!(read_mask_grid(&grid, 0.0, 0.0), 0.0);
    }
}
