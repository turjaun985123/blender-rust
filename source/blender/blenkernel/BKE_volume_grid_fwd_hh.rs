//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_grid_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Forward declarations and free functions for volume grids.
//! Omissions: OpenVDB grid storage (see BKE_volume_grid.hh port);
//! type/name/transform accessors modelled on grid metadata.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_grid_fwd.hh";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] #[repr(i8)]
pub enum VolumeGridType { #[default] Unknown = 0, Boolean, Float, Double, Int, Int64,
    Mask, VectorFloat, VectorDouble, VectorInt, Points }
pub fn get_channels_num(grid_type: VolumeGridType) -> i32 {
    match grid_type {
        VolumeGridType::Unknown | VolumeGridType::Mask => 0,
        VolumeGridType::VectorFloat | VolumeGridType::VectorDouble
            | VolumeGridType::VectorInt | VolumeGridType::Points => 3,
        _ => 1,
    }
}
#[derive(Clone, Debug)]
pub struct VolumeGridData {
    pub name: String, pub grid_type: VolumeGridType,
    pub transform: [[f32; 4]; 4], pub loaded: bool, pub error_message: String,
    pub memory_bytes: usize,
}
impl Default for VolumeGridData {
    fn default() -> Self { Self { name: String::new(), grid_type: VolumeGridType::Unknown,
        transform: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],
        loaded: false, error_message: String::new(), memory_bytes: 0 } }
}
impl VolumeGridData {
    pub fn get_name(&self) -> &str { &self.name }
    pub fn get_type(&self) -> VolumeGridType { self.grid_type }
    pub fn get_transform_matrix(&self) -> [[f32; 4]; 4] { self.transform }
    pub fn set_transform_matrix(&mut self, matrix: [[f32; 4]; 4]) { self.transform = matrix; }
    pub fn clear_tree(&mut self) { self.loaded = false; self.memory_bytes = 0; }
    pub fn load(&mut self) { self.loaded = true; }
    pub fn error_message_from_load(&self) -> &str { &self.error_message }
    pub fn is_loaded(&self) -> bool { self.loaded }
    pub fn count_memory(&self) -> usize { self.memory_bytes }
}
#[derive(Clone, Debug, Default)]
pub struct GVolumeGrid { pub data: Option<VolumeGridData> }
impl GVolumeGrid {
    pub fn is_valid(&self) -> bool { self.data.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct VolumeGrid<T> { pub data: Option<VolumeGridData>, pub marker: std::marker::PhantomData<T> }
#[derive(Clone, Copy, Debug, Default)]
pub struct VolumeTreeAccessToken { pub valid: bool }
pub trait IsVolumeGrid { const IS_VOLUME_GRID: bool = false; }
impl<T> IsVolumeGrid for VolumeGrid<T> { const IS_VOLUME_GRID: bool = true; }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fwd_accessors() {
        let mut g = VolumeGridData { name: "density".into(),
            grid_type: VolumeGridType::Float, ..Default::default() };
        assert_eq!(g.get_name(), "density");
        assert_eq!(get_channels_num(g.get_type()), 1);
        g.load(); assert!(g.is_loaded());
        g.clear_tree(); assert!(!g.is_loaded());
    }
}
