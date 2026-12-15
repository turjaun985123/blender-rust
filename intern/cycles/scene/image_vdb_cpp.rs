//! Rust mirror of upstream `intern/cycles/scene/image_vdb.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_vdb.cpp";
pub const ORIGINAL_LINES: u32 = 265;
pub const STATUS: &str = "written-partial: OpenVDB/NanoVDB conversion replaced by dense voxel grid; clipping applied on ingest";

//! VDB loader implementation over a dense voxel stand-in grid.
pub const IMAGE_DATA_TYPE_NANOVDB_FLOAT: i32 = 8;
pub const IMAGE_DATA_TYPE_NANOVDB_FLOAT3: i32 = 9;
pub const IMAGE_DATA_TYPE_NANOVDB_FLOAT4: i32 = 10;
pub const IMAGE_DATA_TYPE_NANOVDB_FPN: i32 = 11;
pub const IMAGE_DATA_TYPE_NANOVDB_FP16: i32 = 12;
pub const IMAGE_DATA_TYPE_NANOVDB_EMPTY: i32 = 13;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageMetaData {
    pub channels: i32, pub data_type: i32, pub nanovdb_byte_size: usize,
    pub transform_3d: [f32; 16], pub use_transform_3d: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseGrid {
    pub width: usize, pub height: usize, pub depth: usize,
    pub channels: i32, pub voxels: Vec<f32>, pub transform: [f32; 16] }
impl DenseGrid {
    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0 || self.depth == 0
            || self.voxels.iter().all(|v| *v == 0.0) }
    pub fn byte_size(&self) -> usize { self.voxels.len() * 4 }
}
#[derive(Clone, Debug, PartialEq)]
pub struct VdbImageLoader {
    pub grid_name: String, pub clipping: f32,
    pub grid: Option<DenseGrid>, pub precision: i32,
    pub nanogrid_bytes: Option<Vec<u8>>,
}
impl Default for VdbImageLoader {
    fn default() -> Self {
        Self { grid_name: String::new(), clipping: 0.001, grid: None,
               precision: 16, nanogrid_bytes: None } } }
impl VdbImageLoader {
    pub fn new(grid_name: impl Into<String>, clipping: f32) -> Self {
        Self { grid_name: grid_name.into(), clipping, ..Default::default() } }
    pub fn with_grid(grid: DenseGrid, grid_name: impl Into<String>,
                     clipping: f32) -> Self {
        Self { grid: Some(grid), ..Self::new(grid_name, clipping) } }
    pub fn load_metadata(&mut self, metadata: &mut ImageMetaData) -> bool {
        let Some(grid) = &self.grid else { return false };
        metadata.channels = grid.channels;
        if grid.is_empty() {
            metadata.data_type = IMAGE_DATA_TYPE_NANOVDB_EMPTY;
            metadata.nanovdb_byte_size = 1;
            self.grid = None;
            self.nanogrid_bytes = Some(vec![0]);
            return true;
        }
        metadata.data_type = match grid.channels {
            1 => if self.precision == 0 { IMAGE_DATA_TYPE_NANOVDB_FPN }
                 else if self.precision == 16 { IMAGE_DATA_TYPE_NANOVDB_FP16 }
                 else { IMAGE_DATA_TYPE_NANOVDB_FLOAT },
            3 => IMAGE_DATA_TYPE_NANOVDB_FLOAT3,
            4 => IMAGE_DATA_TYPE_NANOVDB_FLOAT4,
            _ => { self.grid = None; return false; }
        };
        metadata.nanovdb_byte_size = grid.byte_size();
        metadata.transform_3d = grid.transform;
        metadata.use_transform_3d = true;
        let bytes: Vec<u8> = grid.voxels.iter()
            .flat_map(|v| v.to_ne_bytes()).collect();
        self.nanogrid_bytes = Some(bytes);
        self.grid = None;
        true
    }
    pub fn load_pixels(&self, metadata: &ImageMetaData,
                       pixels: &mut [u8]) -> bool {
        if metadata.data_type == IMAGE_DATA_TYPE_NANOVDB_EMPTY {
            let n = metadata.nanovdb_byte_size.min(pixels.len());
            pixels[..n].fill(0);
            return true;
        }
        match &self.nanogrid_bytes {
            Some(bytes) => {
                let n = bytes.len().min(pixels.len());
                pixels[..n].copy_from_slice(&bytes[..n]);
                true
            }
            None => false,
        }
    }
    pub fn name(&self) -> &str { &self.grid_name }
    /// Upstream compares grid identity; here grid presence + name.
    pub fn equals(&self, other: &VdbImageLoader) -> bool {
        self.grid.is_some() && self.grid_name == other.grid_name
            && self.grid == other.grid }
    pub fn cleanup(&mut self) {
        self.grid = None; self.nanogrid_bytes = None; }
    pub fn is_vdb_loader(&self) -> bool { true }
    pub fn get_grid(&self) -> Option<&DenseGrid> { self.grid.as_ref() }
    /// Dense ingest with clipping: values at/below clipping become 0
    /// (sparse background), mirroring copyFromDense tolerance.
    pub fn grid_from_dense_voxels(&mut self, width: usize, height: usize,
        depth: usize, channels: i32, voxels: &[f32], transform: [f32; 16]) {
        if !matches!(channels, 1 | 3 | 4) { return; }
        let clipped: Vec<f32> = voxels.iter()
            .map(|v| if v.abs() <= self.clipping { 0.0 } else { *v })
            .collect();
        self.grid = Some(DenseGrid { width, height, depth, channels,
            voxels: clipped, transform });
        // Clipping already applied, no need to do it again.
        self.clipping = 0.0;
    }
}
/// Voxel size for the index-to-world matrix of a dense grid.
pub fn voxel_size(width: usize, height: usize, depth: usize)
    -> (f32, f32, f32) {
    (1.0 / width as f32, 1.0 / height as f32, 1.0 / depth as f32) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn metadata_types() {
        let grid = DenseGrid { width: 2, height: 1, depth: 1, channels: 1,
            voxels: vec![0.5, 0.0], transform: [0.0; 16] };
        let mut l = VdbImageLoader::with_grid(grid, "density", 0.001);
        let mut md = ImageMetaData::default();
        assert!(l.load_metadata(&mut md));
        assert_eq!(md.data_type, IMAGE_DATA_TYPE_NANOVDB_FP16);
        let mut px = vec![0u8; md.nanovdb_byte_size];
        assert!(l.load_pixels(&md, &mut px));
        let empty = DenseGrid { width: 0, height: 0, depth: 0, channels: 1,
            voxels: vec![], transform: [0.0; 16] };
        let mut l2 = VdbImageLoader::with_grid(empty, "density", 0.001);
        assert!(l2.load_metadata(&mut md));
        assert_eq!(md.data_type, IMAGE_DATA_TYPE_NANOVDB_EMPTY);
        assert_eq!(md.nanovdb_byte_size, 1);
    }
    #[test] fn dense_clipping() {
        let mut l = VdbImageLoader::new("density", 0.1);
        l.grid_from_dense_voxels(2, 1, 1, 1, &[0.05, 0.5], [0.0; 16]);
        assert_eq!(l.grid.as_ref().unwrap().voxels, vec![0.0, 0.5]);
        assert_eq!(l.clipping, 0.0);
    }
}
