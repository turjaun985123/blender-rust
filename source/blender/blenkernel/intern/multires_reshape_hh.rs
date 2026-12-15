//! Shared types for multires reshape: the context that carries base-mesh
//! topology, displacement/mask grids at reshape and top levels, and the
//! grid <-> ptex coordinate mapping used by every reshape stage.
//!
//! Ownership replaces the upstream raw pointers: grids are owned vectors,
//! one entry per base-mesh corner.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_reshape.hh";
pub const ORIGINAL_LINES: usize = 439;
pub const STATUS: &str = "written-partial: subdiv/OpenSubdiv evaluator handle and depsgraph/object back-pointers are represented as plain data (levels, topology, grids); limit-surface evaluation lives in the reshape-util conversion";

pub type Vec3 = [f32; 3];

/// Displacement grid for one base corner (`MDisps`): `disps` holds
/// `grid_size * grid_size` tangent-space vectors at the stored level,
/// `hidden` is a bit per grid element.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDisps {
    pub disps: Vec<Vec3>,
    pub hidden: Vec<bool>,
}
impl MDisps {
    pub fn totdisp(&self) -> usize {
        self.disps.len()
    }
    pub fn new_zeroed(grid_area: usize) -> Self {
        Self {
            disps: vec![[0.0; 3]; grid_area],
            hidden: Vec::new(),
        }
    }
}

/// Paint-mask grid for one base corner (`GridPaintMask`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridPaintMask {
    pub data: Vec<f32>,
    pub level: u32,
}
impl GridPaintMask {
    pub fn grid_size(&self) -> usize {
        if self.level == 0 {
            0
        } else {
            (1usize << (self.level - 1)) + 1
        }
    }
}

/// Normalized coordinate inside one displacement grid.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridCoord {
    pub grid_index: i32,
    pub u: f32,
    pub v: f32,
}

/// Normalized coordinate inside one ptex face (OpenSubdiv's addressing).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PTexCoord {
    pub ptex_face_index: i32,
    pub u: f32,
    pub v: f32,
}

/// Borrowed write target inside the destination grids.
pub struct ReshapeGridElement<'a> {
    pub displacement: Option<&'a mut Vec3>,
    pub mask: Option<&'a mut f32>,
}

/// Copied read value from the original grids.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReshapeConstGridElement {
    pub displacement: Vec3,
    pub mask: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelInfo {
    pub level: i32,
    pub grid_size: i32,
}
impl LevelInfo {
    pub fn new(level: i32) -> Self {
        Self {
            level,
            grid_size: grid_size_from_level(level),
        }
    }
}

/// Grid side length at a multires level: level 0 has no grid, level 1 is
/// 2x2, and each further level doubles the intervals.
pub fn grid_size_from_level(level: i32) -> i32 {
    if level <= 0 {
        0
    } else {
        (1 << (level - 1)) + 1
    }
}

/// Inverse of [`grid_size_from_level`] for a stored element count, or
/// `None` when the count is not a perfect grid area.
pub fn level_from_grid_area(area: usize) -> Option<i32> {
    (0..=13).find(|&lvl| {
        let s = grid_size_from_level(lvl) as usize;
        s * s == area
    })
}

/// Everything a reshape operation needs. `faces` are corner ranges into
/// `corner_verts`; there is exactly one grid per corner, so a grid index is
/// a corner index and a face's first grid is its first corner.
#[derive(Clone, Debug, Default)]
pub struct MultiresReshapeContext {
    pub base_positions: Vec<Vec3>,
    pub base_edges: Vec<[i32; 2]>,
    /// (start corner, corner count) per base face.
    pub base_faces: Vec<(usize, usize)>,
    pub base_corner_verts: Vec<i32>,
    pub base_corner_edges: Vec<i32>,
    pub reshape: LevelInfo,
    pub top: LevelInfo,
    /// Snapshot of the original grids, present only when details must be
    /// propagated from reshape level up to top level.
    pub orig_mdisps: Option<Vec<MDisps>>,
    pub orig_grid_paint_masks: Option<Vec<GridPaintMask>>,
    pub orig_grid_size: i32,
    /// Destination grids on the base mesh.
    pub mdisps: Vec<MDisps>,
    pub grid_paint_masks: Vec<GridPaintMask>,
    /// First grid index per ptex face (only built when ptex mapping is
    /// needed, i.e. reshape level below top level).
    pub ptex_start_grid_index: Vec<i32>,
    /// First ptex face index per base face.
    pub face_ptex_offset: Vec<i32>,
    pub cd_vert_crease: Vec<f32>,
    pub cd_edge_crease: Vec<f32>,
    /// Basis shape-key coordinates, when the object has one.
    pub basis_shape_key: Option<Vec<Vec3>>,
}

impl MultiresReshapeContext {
    pub fn num_grids(&self) -> usize {
        self.base_corner_verts.len()
    }

    pub fn grid_to_face_index(&self, grid_index: i32) -> Option<usize> {
        let g = usize::try_from(grid_index).ok()?;
        self.base_faces
            .iter()
            .position(|&(start, count)| g >= start && g < start + count)
    }

    pub fn grid_to_corner(&self, grid_index: i32) -> Option<i32> {
        let face = self.grid_to_face_index(grid_index)?;
        Some(grid_index - self.base_faces[face].0 as i32)
    }

    pub fn is_quad_face(&self, face_index: usize) -> bool {
        self.base_faces.get(face_index).map(|&(_, n)| n) == Some(4)
    }

    /// Ptex faces: one per quad face, one per corner otherwise.
    pub fn build_ptex_lookup(&mut self) {
        self.face_ptex_offset.clear();
        self.ptex_start_grid_index.clear();
        let mut ptex = 0i32;
        for &(start, count) in &self.base_faces {
            self.face_ptex_offset.push(ptex);
            if count == 4 {
                self.ptex_start_grid_index.push(start as i32);
                ptex += 1;
            } else {
                for c in 0..count {
                    self.ptex_start_grid_index.push((start + c) as i32);
                }
                ptex += count as i32;
            }
        }
    }

    pub fn grid_to_ptex_index(&self, grid_index: i32) -> Option<i32> {
        let face = self.grid_to_face_index(grid_index)?;
        let corner = self.grid_to_corner(grid_index)?;
        let base = *self.face_ptex_offset.get(face)?;
        Some(if self.is_quad_face(face) {
            base
        } else {
            base + corner
        })
    }

    /// Grid coordinate to ptex coordinate. On a quad the four corner grids
    /// are the four quadrants of the single ptex face; the quadrant origin
    /// and axis directions follow the corner order.
    pub fn grid_coord_to_ptex(&self, coord: &GridCoord) -> Option<PTexCoord> {
        let face = self.grid_to_face_index(coord.grid_index)?;
        let ptex_face_index = self.grid_to_ptex_index(coord.grid_index)?;
        if !self.is_quad_face(face) {
            return Some(PTexCoord {
                ptex_face_index,
                u: coord.u,
                v: coord.v,
            });
        }
        let corner = self.grid_to_corner(coord.grid_index)?;
        // Grid (u,v) runs from the face interior toward the corner at (1,1).
        let (u, v) = match corner {
            0 => (0.5 - 0.5 * coord.v, 0.5 - 0.5 * coord.u),
            1 => (0.5 + 0.5 * coord.u, 0.5 - 0.5 * coord.v),
            2 => (0.5 + 0.5 * coord.v, 0.5 + 0.5 * coord.u),
            _ => (0.5 - 0.5 * coord.u, 0.5 + 0.5 * coord.v),
        };
        Some(PTexCoord {
            ptex_face_index,
            u,
            v,
        })
    }

    /// Inverse of [`Self::grid_coord_to_ptex`].
    pub fn ptex_coord_to_grid(&self, coord: &PTexCoord) -> Option<GridCoord> {
        let start_grid = *self.ptex_start_grid_index.get(coord.ptex_face_index as usize)?;
        let face = self.grid_to_face_index(start_grid)?;
        if !self.is_quad_face(face) {
            return Some(GridCoord {
                grid_index: start_grid,
                u: coord.u,
                v: coord.v,
            });
        }
        let (corner, u, v) = if coord.u < 0.5 && coord.v < 0.5 {
            (0, 1.0 - 2.0 * coord.v, 1.0 - 2.0 * coord.u)
        } else if coord.u >= 0.5 && coord.v < 0.5 {
            (1, 2.0 * coord.u - 1.0, 1.0 - 2.0 * coord.v)
        } else if coord.u >= 0.5 && coord.v >= 0.5 {
            (2, 2.0 * coord.v - 1.0, 2.0 * coord.u - 1.0)
        } else {
            (3, 1.0 - 2.0 * coord.u, 2.0 * coord.v - 1.0)
        };
        Some(GridCoord {
            grid_index: start_grid + corner,
            u,
            v,
        })
    }

    /// Flat element index of a grid coordinate at `grid_size`, rounding the
    /// normalized coordinate to the nearest element.
    pub fn grid_element_index(grid_size: i32, u: f32, v: f32) -> Option<usize> {
        if grid_size <= 1 {
            return None;
        }
        let max = (grid_size - 1) as f32;
        let x = (u * max).round().clamp(0.0, max) as usize;
        let y = (v * max).round().clamp(0.0, max) as usize;
        Some(y * grid_size as usize + x)
    }

    pub fn grid_element_for_grid_coord(&mut self, coord: &GridCoord) -> ReshapeGridElement<'_> {
        let gi = coord.grid_index as usize;
        let disp_idx = Self::grid_element_index(self.top.grid_size, coord.u, coord.v);
        let mask_grid_size = self
            .grid_paint_masks
            .get(gi)
            .map(|m| m.grid_size() as i32)
            .unwrap_or(0);
        let mask_idx = Self::grid_element_index(mask_grid_size, coord.u, coord.v);
        // Split borrows across the two destination layers.
        let displacement = disp_idx.and_then(|i| {
            self.mdisps
                .get_mut(gi)
                .and_then(|g| g.disps.get_mut(i))
        });
        let mask = mask_idx.and_then(|i| {
            self.grid_paint_masks
                .get_mut(gi)
                .and_then(|g| g.data.get_mut(i))
        });
        ReshapeGridElement { displacement, mask }
    }

    pub fn orig_grid_element_for_grid_coord(&self, coord: &GridCoord) -> ReshapeConstGridElement {
        let gi = coord.grid_index as usize;
        let mut out = ReshapeConstGridElement::default();
        if let (Some(grids), Some(i)) = (
            &self.orig_mdisps,
            Self::grid_element_index(self.orig_grid_size, coord.u, coord.v),
        ) {
            if let Some(d) = grids.get(gi).and_then(|g| g.disps.get(i)) {
                out.displacement = *d;
            }
        }
        if let Some(masks) = &self.orig_grid_paint_masks {
            if let Some(mask) = masks.get(gi) {
                if let Some(i) =
                    Self::grid_element_index(mask.grid_size() as i32, coord.u, coord.v)
                {
                    out.mask = mask.data.get(i).copied().unwrap_or(0.0);
                }
            }
        }
        out
    }

    pub fn free_original_grids(&mut self) {
        self.orig_mdisps = None;
        self.orig_grid_paint_masks = None;
        self.orig_grid_size = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_context() -> MultiresReshapeContext {
        let mut ctx = MultiresReshapeContext {
            base_faces: vec![(0, 4), (4, 3)],
            base_corner_verts: vec![0, 1, 2, 3, 0, 1, 4],
            top: LevelInfo::new(2),
            reshape: LevelInfo::new(1),
            ..Default::default()
        };
        ctx.build_ptex_lookup();
        ctx
    }

    #[test]
    fn grid_sizes() {
        assert_eq!(grid_size_from_level(0), 0);
        assert_eq!(grid_size_from_level(1), 2);
        assert_eq!(grid_size_from_level(4), 9);
        assert_eq!(level_from_grid_area(81), Some(4));
        assert_eq!(level_from_grid_area(80), None);
    }

    #[test]
    fn ptex_round_trip_on_quad_and_triangle() {
        let ctx = quad_context();
        for corner in 0..4 {
            let g = GridCoord {
                grid_index: corner,
                u: 0.25,
                v: 0.75,
            };
            let p = ctx.grid_coord_to_ptex(&g).unwrap();
            assert_eq!(p.ptex_face_index, 0);
            let back = ctx.ptex_coord_to_grid(&p).unwrap();
            assert_eq!(back.grid_index, corner);
            assert!((back.u - 0.25).abs() < 1e-6 && (back.v - 0.75).abs() < 1e-6);
        }
        // Triangle corners each own a ptex face.
        assert_eq!(ctx.grid_to_ptex_index(6), Some(3));
        assert_eq!(ctx.grid_to_face_index(5), Some(1));
        assert_eq!(ctx.grid_to_corner(5), Some(1));
    }
}
