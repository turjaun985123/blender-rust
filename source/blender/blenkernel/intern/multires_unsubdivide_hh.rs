//! Types for multires unsubdivide ("rebuild subdivisions"): recovering a
//! coarser base mesh plus displacement grids from a subdivided mesh.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_unsubdivide.hh";
pub const ORIGINAL_LINES: usize = 82;
pub const STATUS: &str = "written-partial: BMesh working copy and ranked-bit/vertex-map spans are owned vectors here; the unsubdivide algorithm itself is in multires_unsubdivide_cc";

pub type Vec3 = [f32; 3];

/// Minimal mesh view used by the context (positions + face corner ranges).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    /// (start corner, corner count) per face.
    pub faces: Vec<(usize, usize)>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub edges: Vec<[i32; 2]>,
}
impl Mesh {
    pub fn verts_num(&self) -> usize {
        self.positions.len()
    }
    pub fn corners_num(&self) -> usize {
        self.corner_verts.len()
    }
    pub fn is_all_quads(&self) -> bool {
        !self.faces.is_empty() && self.faces.iter().all(|&(_, n)| n == 4)
    }
}

/// Displacement grid of one base corner (see `MDisps` in DNA).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDisps {
    pub disps: Vec<Vec3>,
    pub hidden: Vec<bool>,
}

/// Multires modifier level fields the operation reads/writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MultiresModifierData {
    pub lvl: i8,
    pub sculptlvl: i8,
    pub renderlvl: i8,
    pub totlvl: i8,
}

/// Object-space coordinates of one recovered grid, indexed by base-mesh
/// loop. `grid_index`/`grid_size` are kept for sanity checks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiresUnsubdivideGrid {
    pub grid_index: i32,
    pub grid_size: i32,
    pub grid_co: Vec<Vec3>,
}
impl MultiresUnsubdivideGrid {
    pub fn new(grid_index: i32, grid_size: i32) -> Self {
        Self {
            grid_index,
            grid_size,
            grid_co: vec![[0.0; 3]; (grid_size.max(0) as usize).pow(2)],
        }
    }
    pub fn set(&mut self, x: i32, y: i32, co: Vec3) {
        if x >= 0 && y >= 0 && x < self.grid_size && y < self.grid_size {
            self.grid_co[(y * self.grid_size + x) as usize] = co;
        }
    }
    pub fn get(&self, x: i32, y: i32) -> Option<Vec3> {
        if x >= 0 && y >= 0 && x < self.grid_size && y < self.grid_size {
            Some(self.grid_co[(y * self.grid_size + x) as usize])
        } else {
            None
        }
    }
}

/// Report data filled in by a rebuild: how many levels were recovered and
/// whether the result had to be clamped by the requested maximum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MultiresUnsubdivideInfo {
    pub num_new_levels: i32,
    pub num_total_levels: i32,
    pub has_disconnected_poles: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MultiresUnsubdivideContext {
    /// Input mesh to un-subdivide.
    pub original_mesh: Option<Mesh>,
    pub original_mdisp: Vec<MDisps>,
    /// Subdivision levels already present in the input grids.
    pub num_original_levels: i32,
    /// Level-0 base mesh after maximal unsubdivision.
    pub base_mesh: Option<Mesh>,
    /// Cap on recovered levels (0 = as many as possible is *not* implied;
    /// callers set this from the modifier).
    pub max_new_levels: i32,
    pub num_new_levels: i32,
    /// `num_new_levels + num_original_levels`.
    pub num_total_levels: i32,
    /// Recovered grids indexed by base-mesh loop.
    pub base_mesh_grids: Vec<MultiresUnsubdivideGrid>,
    /// Corner -> face map of the working mesh.
    pub loop_to_face_map: Vec<i32>,
    /// Base vertex -> original vertex map.
    pub base_to_orig_vmap: Vec<i32>,
}

impl MultiresUnsubdivideContext {
    pub fn init(original_mesh: Mesh, mmd: &MultiresModifierData) -> Self {
        Self {
            num_original_levels: i32::from(mmd.totlvl),
            max_new_levels: i32::from(mmd.totlvl),
            original_mesh: Some(original_mesh),
            ..Default::default()
        }
    }

    pub fn num_grids(&self) -> usize {
        self.base_mesh_grids.len()
    }

    /// Grid side length at the total recovered level.
    pub fn total_grid_size(&self) -> i32 {
        if self.num_total_levels <= 0 {
            0
        } else {
            (1 << (self.num_total_levels - 1)) + 1
        }
    }

    pub fn free(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_access_and_context_levels() {
        let mut g = MultiresUnsubdivideGrid::new(3, 5);
        g.set(4, 4, [1.0, 2.0, 3.0]);
        assert_eq!(g.get(4, 4), Some([1.0, 2.0, 3.0]));
        assert_eq!(g.get(5, 0), None);
        let mmd = MultiresModifierData {
            totlvl: 2,
            ..Default::default()
        };
        let mut ctx = MultiresUnsubdivideContext::init(Mesh::default(), &mmd);
        ctx.num_total_levels = 4;
        assert_eq!(ctx.total_grid_size(), 9);
        ctx.free();
        assert_eq!(ctx.num_grids(), 0);
    }
}
