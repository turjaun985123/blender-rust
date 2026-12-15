//! Assign final object-space coordinates into displacement grids from a
//! sculpt-mode CCG (the subdivided grid mesh), including paint masks.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_reshape_ccg.cc";
pub const ORIGINAL_LINES: usize = 89;
pub const STATUS: &str = "written-partial: SubdivCCG storage/parallel scheduling is represented by flat position/mask spans and sequential grid iteration; assignment, mask gating and grain sizing are implemented";

pub type Vec3 = [f32; 3];

/// CCG vertex index for grid element (x, y) of `grid_index` at a level
/// whose grid side is `grid_size` (grids are stored back to back).
pub fn grid_xy_to_vert(grid_size: usize, grid_index: usize, x: usize, y: usize) -> usize {
    grid_index * grid_size * grid_size + y * grid_size + x
}

/// Work grain for parallel grid iteration: balance by elements per grid.
pub fn grain_size(grid_size: usize) -> usize {
    (2048 / (grid_size * grid_size).max(1)).max(1)
}

/// Destination grids: one displacement grid (and optionally one mask grid)
/// per base corner, each `grid_size * grid_size` elements.
pub struct DestinationGrids<'a> {
    pub displacements: &'a mut [Vec<Vec3>],
    /// Empty when the mesh has no paint-mask layer; the CCG mask is then
    /// ignored even if present, since the object is the source of truth
    /// for which layers exist.
    pub masks: &'a mut [Vec<f32>],
}

/// Copy CCG positions (and masks, when both sides have them) into the
/// destination grids at the reshape level. Returns false when the CCG
/// spans are too small for the declared grid count/size.
pub fn assign_final_coords_from_ccg(
    dst: &mut DestinationGrids<'_>,
    grids_num: usize,
    grid_size: usize,
    positions: &[Vec3],
    masks: &[f32],
) -> bool {
    if grid_size == 0 || dst.displacements.len() < grids_num {
        return false;
    }
    let needed = grids_num * grid_size * grid_size;
    if positions.len() < needed {
        return false;
    }
    for grid_index in 0..grids_num {
        if dst.displacements[grid_index].len() < grid_size * grid_size {
            return false;
        }
        for y in 0..grid_size {
            for x in 0..grid_size {
                let vert = grid_xy_to_vert(grid_size, grid_index, x, y);
                dst.displacements[grid_index][y * grid_size + x] = positions[vert];
                if !masks.is_empty() {
                    if let Some(mask_grid) = dst.masks.get_mut(grid_index) {
                        if let Some(slot) = mask_grid.get_mut(y * grid_size + x) {
                            if let Some(&m) = masks.get(vert) {
                                *slot = m;
                            }
                        }
                    }
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copies_positions_and_masks() {
        let mut disps = vec![vec![[0.0; 3]; 4], vec![[0.0; 3]; 4]];
        let mut masks = vec![vec![0.0; 4]];
        let positions: Vec<Vec3> = (0..8).map(|i| [i as f32, 0.0, 0.0]).collect();
        let ccg_masks: Vec<f32> = (0..8).map(|i| i as f32 / 10.0).collect();
        let mut dst = DestinationGrids {
            displacements: &mut disps,
            masks: &mut masks,
        };
        assert!(assign_final_coords_from_ccg(&mut dst, 2, 2, &positions, &ccg_masks));
        assert_eq!(disps[1][3], [7.0, 0.0, 0.0]);
        assert_eq!(masks[0][2], 0.2);
        assert_eq!(grain_size(2), 512);
        assert_eq!(grain_size(64), 1);
    }
    #[test]
    fn rejects_short_spans() {
        let mut disps = vec![vec![[0.0; 3]; 4]];
        let mut masks: Vec<Vec<f32>> = Vec::new();
        let mut dst = DestinationGrids {
            displacements: &mut disps,
            masks: &mut masks,
        };
        assert!(!assign_final_coords_from_ccg(&mut dst, 1, 2, &[[0.0; 3]], &[]));
    }
}
