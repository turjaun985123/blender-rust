//! Motion-blur uniform data and tile-indirection layout shared with shaders.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_motion_blur_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Velocity tile edge length in pixels.
pub const MOTION_BLUR_TILE_SIZE: u32 = 32;
/// Maximum tiles per axis (16384 / tile size).
pub const MOTION_BLUR_MAX_TILE: usize = 512;
/// Gather/dilate workgroup edge (from the defines header).
pub const MOTION_BLUR_GROUP_SIZE: u32 = 32;

/// Uniform block consumed by the tile-flatten and gather shaders.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct MotionBlurData {
    /// Inverse target size, avoids a division while sampling.
    pub target_size_inv: [f32; 2],
    /// Viewport motion scaling: blur relative to frame, not render, time.
    pub motion_scale: [f32; 2],
    /// Depth scaling: avoid blurring background behind moving objects.
    pub depth_scale: f32,
    /// Max sampling radius in pixels; clamped to the panoramic cubeface
    /// overscan margin, else to the render extent diagonal.
    pub motion_max_offset_px: f32,
    pub _pad: [f32; 2],
}
impl Default for MotionBlurData {
    fn default() -> Self {
        Self { target_size_inv: [0.0; 2], motion_scale: [1.0, -1.0],
               depth_scale: 0.0, motion_max_offset_px: 0.0, _pad: [0.0; 2] }
    }
}
impl MotionBlurData {
    /// Fill target-size derived fields for an extent; `panoramic_overscan`
    /// is `Some(overscan)` for panoramic cameras.
    pub fn for_extent(extent: [u32; 2], depth_scale: f32,
                      panoramic_overscan: Option<f32>) -> Self {
        let mut d = Self { depth_scale, ..Self::default() };
        d.target_size_inv = [1.0 / extent[0].max(1) as f32,
                             1.0 / extent[1].max(1) as f32];
        d.motion_max_offset_px = match panoramic_overscan {
            Some(overscan) => (1.0 - 1.0 / overscan) * 0.5 * extent[0] as f32 * 0.7,
            None => ((extent[0] as f32).powi(2) + (extent[1] as f32).powi(2)).sqrt(),
        };
        d
    }
}

/// Tiles needed to cover an extent.
pub fn tiles_extent(extent: [u32; 2]) -> [u32; 2] {
    [extent[0].div_ceil(MOTION_BLUR_TILE_SIZE),
     extent[1].div_ceil(MOTION_BLUR_TILE_SIZE)]
}
/// Dispatch size (workgroups) covering `size` at the group edge.
pub fn dispatch_size(size: [u32; 2]) -> [u32; 3] {
    [size[0].div_ceil(MOTION_BLUR_GROUP_SIZE),
     size[1].div_ceil(MOTION_BLUR_GROUP_SIZE), 1]
}

/// Indirection to the highest-velocity tile covering each tile, for the
/// previous and next directions. Velocity lives in the most significant
/// bits so atomic-max picks the dominant tile. Boxed: 512x512x2 u32.
#[derive(Clone, Debug)]
pub struct MotionBlurTileIndirection {
    pub prev: Box<[u32]>,
    pub next: Box<[u32]>,
}
impl MotionBlurTileIndirection {
    pub fn new() -> Self {
        let n = MOTION_BLUR_MAX_TILE * MOTION_BLUR_MAX_TILE;
        Self { prev: vec![0; n].into_boxed_slice(),
               next: vec![0; n].into_boxed_slice() }
    }
    pub fn clear(&mut self) { self.prev.fill(0); self.next.fill(0); }
    fn index(x: usize, y: usize) -> Option<usize> {
        if x >= MOTION_BLUR_MAX_TILE || y >= MOTION_BLUR_MAX_TILE { None }
        else { Some(y * MOTION_BLUR_MAX_TILE + x) }
    }
    /// Atomic-max equivalent on the CPU mirror.
    pub fn raise_prev(&mut self, x: usize, y: usize, packed: u32) {
        if let Some(i) = Self::index(x, y) { self.prev[i] = self.prev[i].max(packed); }
    }
    pub fn raise_next(&mut self, x: usize, y: usize, packed: u32) {
        if let Some(i) = Self::index(x, y) { self.next[i] = self.next[i].max(packed); }
    }
}
impl Default for MotionBlurTileIndirection { fn default() -> Self { Self::new() } }

/// Pack a velocity magnitude above a tile coordinate pair so ordering by
/// the packed word orders by velocity first (16-bit magnitude field).
pub fn pack_tile_entry(velocity_px: f32, tile_x: u32, tile_y: u32) -> u32 {
    let mag = (velocity_px.max(0.0) as u32).min(0xFFFF);
    (mag << 16) | ((tile_y & 0xFF) << 8) | (tile_x & 0xFF)
}
pub fn unpack_tile_entry(packed: u32) -> (u32, u32, u32) {
    (packed >> 16, packed & 0xFF, (packed >> 8) & 0xFF)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_math() {
        assert_eq!(tiles_extent([1920, 1080]), [60, 34]);
        assert_eq!(dispatch_size([60, 34]), [2, 2, 1]);
        let d = MotionBlurData::for_extent([100, 100], 1.0, None);
        assert!((d.motion_max_offset_px - 141.42136).abs() < 1e-3);
        let p = MotionBlurData::for_extent([1000, 500], 1.0, Some(2.0));
        assert!((p.motion_max_offset_px - 175.0).abs() < 1e-4);
        assert_eq!(unpack_tile_entry(pack_tile_entry(9.0, 3, 4)), (9, 3, 4));
        assert_eq!(std::mem::size_of::<MotionBlurData>(), 32);
    }
}
