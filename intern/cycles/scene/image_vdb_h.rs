//! Rust mirror of upstream `intern/cycles/scene/image_vdb.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_vdb.h";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written-partial: OpenVDB/NanoVDB grids held as dense voxel stand-in";

//! VDB image loader declaration.
pub const VDB_DEFAULT_CLIPPING: f32 = 0.001;
pub const NANOVDB_DEFAULT_PRECISION: i32 = 16;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoordBBox { pub min: [i32; 3], pub max: [i32; 3] }
impl CoordBBox {
    pub fn dims(&self) -> [i32; 3] {
        [self.max[0]-self.min[0]+1, self.max[1]-self.min[1]+1, self.max[2]-self.min[2]+1]
    }
}
/// Dense voxel stand-in for an OpenVDB/NanoVDB grid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseGrid {
    pub width: usize, pub height: usize, pub depth: usize,
    pub channels: i32, pub voxels: Vec<f32>, pub transform: [f32; 16],
}
/// `VDBImageLoader` record.
#[derive(Clone, Debug, PartialEq)]
pub struct VdbImageLoader {
    pub grid_name: String,
    pub clipping: f32,
    pub grid: Option<DenseGrid>,
    pub bbox: CoordBBox,
    pub precision: i32,
}
impl Default for VdbImageLoader {
    fn default() -> Self {
        Self { grid_name: String::new(), clipping: VDB_DEFAULT_CLIPPING,
               grid: None, bbox: CoordBBox::default(),
               precision: NANOVDB_DEFAULT_PRECISION }
    }
}
impl VdbImageLoader {
    pub fn new(grid_name: impl Into<String>, clipping: f32) -> Self {
        Self { grid_name: grid_name.into(), clipping, ..Default::default() }
    }
    pub fn with_grid(grid: DenseGrid, grid_name: impl Into<String>, clipping: f32) -> Self {
        Self { grid: Some(grid), ..Self::new(grid_name, clipping) }
    }
    pub fn is_vdb_loader(&self) -> bool { true }
    pub fn loader_kind(&self) -> &'static str { "vdb" }
    pub fn cleanup(&mut self) { self.grid = None; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let l = VdbImageLoader::new("density", VDB_DEFAULT_CLIPPING);
        assert!(l.is_vdb_loader());
        assert_eq!(l.precision, 16);
        assert_eq!(CoordBBox { min: [0,0,0], max: [3,1,0] }.dims(), [4,2,1]);
    }
}
