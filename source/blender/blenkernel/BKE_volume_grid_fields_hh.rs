//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_grid_fields.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Field contexts/inputs over volume voxels and tiles. Omissions:
//! geometry-nodes field evaluation; context data and per-voxel input
//! values (coordinate/extent/is-tile) are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_grid_fields.hh";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Coord(pub [i32; 3]);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoordBBox { pub min: Coord, pub max: Coord }
impl CoordBBox {
    pub fn extent(&self, axis: usize) -> i32 { self.max.0[axis] - self.min.0[axis] + 1 }
    pub fn volume(&self) -> i64 {
        (0..3).map(|a| self.extent(a).max(0) as i64).product()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis { X, Y, Z }
impl Axis { pub fn index(self) -> usize { self as usize } }
/// Transform: voxel size + origin (subset of openvdb::math::Transform).
#[derive(Clone, Copy, Debug)]
pub struct GridTransform { pub voxel_size: [f64; 3], pub origin: [f64; 3] }
impl Default for GridTransform {
    fn default() -> Self { Self { voxel_size: [1.0; 3], origin: [0.0; 3] } }
}
impl GridTransform {
    pub fn index_to_world(&self, coord: Coord) -> [f64; 3] {
        [self.origin[0] + coord.0[0] as f64 * self.voxel_size[0],
         self.origin[1] + coord.0[1] as f64 * self.voxel_size[1],
         self.origin[2] + coord.0[2] as f64 * self.voxel_size[2]]
    }
}
pub struct VoxelFieldContext { pub transform: GridTransform, pub voxels: Vec<Coord> }
impl VoxelFieldContext {
    pub fn new(transform: GridTransform, voxels: Vec<Coord>) -> Self { Self { transform, voxels } }
}
pub struct TilesFieldContext { pub transform: GridTransform, pub tiles: Vec<CoordBBox> }
impl TilesFieldContext {
    pub fn new(transform: GridTransform, tiles: Vec<CoordBBox>) -> Self { Self { transform, tiles } }
}
pub struct VoxelCoordinateFieldInput { pub axis: Axis }
impl VoxelCoordinateFieldInput {
    pub fn values_for_voxels(&self, ctx: &VoxelFieldContext) -> Vec<f32> {
        ctx.voxels.iter().map(|c| ctx.transform.index_to_world(*c)[self.axis.index()] as f32).collect()
    }
    pub fn values_for_tiles(&self, ctx: &TilesFieldContext) -> Vec<f32> {
        ctx.tiles.iter().map(|t| ctx.transform.index_to_world(t.min)[self.axis.index()] as f32).collect()
    }
}
pub struct VoxelExtentFieldInput { pub axis: Axis }
impl VoxelExtentFieldInput {
    pub fn values_for_voxels(&self, ctx: &VoxelFieldContext) -> Vec<f32> {
        vec![ctx.transform.voxel_size[self.axis.index()] as f32; ctx.voxels.len()]
    }
    pub fn values_for_tiles(&self, ctx: &TilesFieldContext) -> Vec<f32> {
        ctx.tiles.iter().map(|t| t.extent(self.axis.index()) as f32
            * ctx.transform.voxel_size[self.axis.index()] as f32).collect()
    }
}
pub struct IsTileFieldInput;
impl IsTileFieldInput {
    pub fn values_for_voxels(&self, ctx: &VoxelFieldContext) -> Vec<bool> {
        vec![false; ctx.voxels.len()]
    }
    pub fn values_for_tiles(&self, ctx: &TilesFieldContext) -> Vec<bool> {
        vec![true; ctx.tiles.len()]
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn field_inputs() {
        let ctx = VoxelFieldContext::new(GridTransform::default(),
            vec![Coord([1, 2, 3]), Coord([4, 5, 6])]);
        assert_eq!(VoxelCoordinateFieldInput { axis: Axis::Y }.values_for_voxels(&ctx),
            vec![2.0, 5.0]);
        assert_eq!(IsTileFieldInput.values_for_voxels(&ctx), vec![false, false]);
        let tiles = TilesFieldContext::new(GridTransform::default(),
            vec![CoordBBox { min: Coord([0; 3]), max: Coord([7; 3]) }]);
        assert_eq!(VoxelExtentFieldInput { axis: Axis::X }.values_for_tiles(&tiles), vec![8.0]);
    }
}
