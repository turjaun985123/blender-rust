//! Rust mirror of upstream `intern/cycles/kernel/util/image_2d.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/image_2d.h";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written-partial: GPU cache-miss atomics and CPU tile-load callback as plan records only";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
impl Float2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s) }
    pub fn len_sq(self) -> f32 { self.x*self.x + self.y*self.y }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dual2 { pub val: Float2, pub dx: Float2, pub dy: Float2 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v, 1.0) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x,self.y+o.y,self.z+o.z,self.w+o.w) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s,self.y*s,self.z*s,self.w*s) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ExtensionType { #[default] Repeat = 0, Extend = 1, Clip = 2, Mirror = 3 }
pub const EXTENSION_NUM_TYPES: u8 = 4;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum InterpolationType { Linear = 0, Closest = 1, Cubic = 2, Smart = 3, #[default] None = 255 }
pub const KERNEL_IMAGE_NONE: i32 = i32::MAX;
pub const KERNEL_IMAGE_TEX_PADDING: i32 = 2;
pub const IMAGE_MISSING_RGBA: Float4 = Float4 { x: 1.0, y: 0.0, z: 1.0, w: 1.0 };

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelImageUdim { pub tile: i32, pub image_texture_id: i32 }
/// `udims[0].tile` holds the count, followed by that many entries (upstream layout).
pub fn kernel_image_udim_map(id: i32, uv: &mut Float2, udims: &[KernelImageUdim]) -> i32 {
    if id >= 0 { return id; }
    let (tx, ty) = (uv.x as i32, uv.y as i32);
    if tx < 0 || ty < 0 || tx >= 10 { return KERNEL_IMAGE_NONE; }
    let base = (-id - 1) as usize;
    let Some(head) = udims.get(base) else { return KERNEL_IMAGE_NONE };
    let tile = 1001 + 10 * ty + tx;
    for i in 0..head.tile.max(0) as usize {
        if let Some(u) = udims.get(base + 1 + i) {
            if u.tile == tile {
                uv.x -= tx as f32; uv.y -= ty as f32;
                return u.image_texture_id;
            }
        }
    }
    KERNEL_IMAGE_NONE
}
pub fn kernel_image_tile_wrap(extension: ExtensionType, uv: &mut Float2) -> bool {
    match extension {
        ExtensionType::Repeat => { *uv = uv.sub(Float2::new(uv.x.floor(), uv.y.floor())); true }
        ExtensionType::Clip => uv.x >= 0.0 && uv.x <= 1.0 && uv.y >= 0.0 && uv.y <= 1.0,
        ExtensionType::Extend => {
            *uv = Float2::new(uv.x.clamp(0.0, 1.0), uv.y.clamp(0.0, 1.0)); true
        }
        ExtensionType::Mirror => {
            let t = uv.scale(0.5);
            let mut u = t.sub(Float2::new(t.x.floor(), t.y.floor())).scale(2.0);
            if u.x >= 1.0 { u.x = 2.0 - u.x; }
            if u.y >= 1.0 { u.y = 2.0 - u.y; }
            *uv = u; true
        }
    }
}
pub const KERNEL_TILE_LOAD_NONE: u32 = 0xFFFF_FFFF;
pub const KERNEL_TILE_LOAD_FAILED: u32 = KERNEL_TILE_LOAD_NONE - 1;
pub const KERNEL_TILE_LOAD_IN_PROGRESS: u32 = KERNEL_TILE_LOAD_NONE - 2;
pub const KERNEL_TILE_ACCESS_NONE: u8 = 0;
pub const KERNEL_TILE_ACCESS_REQUESTED: u8 = 1 << 0;
pub const KERNEL_TILE_ACCESS_USED: u8 = 1 << 1;
pub type KernelTileDescriptor = u32;
pub fn kernel_tile_descriptor_encode(image_info_id: u32, offset: u32) -> u32 {
    image_info_id | (offset << 24)
}
pub fn kernel_tile_descriptor_image_info_id(tile: u32) -> u32 { tile & 0x00FF_FFFF }
pub fn kernel_tile_descriptor_offset(tile: u32) -> u32 { tile >> 24 }
pub fn kernel_tile_descriptor_loaded(tile: u32) -> bool { tile < KERNEL_TILE_LOAD_IN_PROGRESS }
pub fn image_dimension_at_mip_level(size: i32, level: i32) -> i32 { (size >> level.max(0)).max(1) }
fn divide_up_by_shift(x: i32, shift: i32) -> i32 { (x + (1 << shift) - 1) >> shift }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelImageTexture {
    pub image_info_id: u32, pub tile_descriptor_offset: u32, pub tile_size_shift: i32,
    pub tile_levels: i32, pub tile_num: i32, pub width: i32, pub height: i32,
    pub interpolation: InterpolationType, pub extension: ExtensionType,
    pub use_transform_3d: bool, pub channels: u8, pub average_color: Float4,
}
impl Default for KernelImageTexture {
    fn default() -> Self { Self { image_info_id: KERNEL_IMAGE_NONE as u32,
        tile_descriptor_offset: KERNEL_TILE_LOAD_NONE, tile_size_shift: 0, tile_levels: 0,
        tile_num: 0, width: 0, height: 0, interpolation: InterpolationType::None,
        extension: ExtensionType::Repeat, use_transform_3d: false, channels: 0,
        average_color: Float4::default() } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TileMapPlan {
    pub descriptor: KernelTileDescriptor, pub xy: Float2, pub level: i32,
    pub tile_x: i32, pub tile_y: i32, pub access_index: usize,
    pub cache_miss: bool, pub load_request: Option<(i32, i32, i32)>, // level, x, y
}
/// Mip/tile mapping; `lcg_rand` is the pre-stepped random in [0,1) when stochastic.
#[allow(clippy::too_many_arguments)]
pub fn kernel_image_tile_map(tex: &KernelImageTexture, uv: Dual2, mip_bias: f32,
                             lcg_rand: Option<f32>, descriptors: &[u32],
                             access_state: &mut [u8], gpu: bool) -> TileMapPlan {
    let dudxy = Float2::new(uv.dx.x, uv.dy.x).len_sq() * (tex.width as f32).powi(2);
    let dvdxy = Float2::new(uv.dx.y, uv.dy.y).len_sq() * (tex.height as f32).powi(2);
    let (maxd, mind) = (dudxy.max(dvdxy), dudxy.min(dvdxy));
    let mut flevel = 0.5 * mind.max(maxd / 256.0).max(1e-20).log2();
    if let Some(r) = lcg_rand { flevel += 0.5 + (r - 0.5) * 0.5; }
    flevel += mip_bias;
    let level = (flevel as i32).clamp(0, (tex.tile_levels - 1).max(0));
    let width = image_dimension_at_mip_level(tex.width, level);
    let height = image_dimension_at_mip_level(tex.height, level);
    let mut xy = Float2::new(uv.val.x * width as f32, (1.0 - uv.val.y) * height as f32);
    let ix = (xy.x as i32).clamp(0, width - 1);
    let iy = (xy.y as i32).clamp(0, height - 1);
    let shift = tex.tile_size_shift;
    let padded = (1 << shift) + KERNEL_IMAGE_TEX_PADDING * 2;
    let (tile_x, tile_y) = (ix >> shift, iy >> shift);
    let level_base = descriptors.get(tex.tile_descriptor_offset as usize + level as usize)
        .copied().unwrap_or(0);
    let tile_offset = level_base as i64 + tile_x as i64
        + tile_y as i64 * divide_up_by_shift(width, shift) as i64;
    let access_index = (tex.tile_descriptor_offset as i64 + tile_offset).max(0) as usize;
    let descriptor = descriptors.get(access_index).copied().unwrap_or(KERNEL_TILE_LOAD_NONE);
    let mut plan = TileMapPlan { descriptor, xy, level, tile_x, tile_y, access_index,
                                 cache_miss: false, load_request: None };
    if !kernel_tile_descriptor_loaded(descriptor) {
        if gpu {
            if descriptor == KERNEL_TILE_LOAD_NONE {
                if let Some(s) = access_state.get_mut(access_index) {
                    *s = KERNEL_TILE_ACCESS_REQUESTED;
                }
            }
            plan.cache_miss = descriptor != KERNEL_TILE_LOAD_FAILED;
        } else if descriptor != KERNEL_TILE_LOAD_FAILED {
            plan.load_request = Some((level, tile_x << shift, tile_y << shift));
            plan.cache_miss = true;
        }
        return plan;
    }
    if let Some(s) = access_state.get_mut(access_index) {
        if *s != KERNEL_TILE_ACCESS_USED { *s = KERNEL_TILE_ACCESS_USED; }
    }
    let offset = kernel_tile_descriptor_offset(descriptor) as i32;
    xy.x += (KERNEL_IMAGE_TEX_PADDING - (tile_x << shift) + offset * padded) as f32;
    xy.y += (KERNEL_IMAGE_TEX_PADDING - (tile_y << shift)) as f32;
    plan.xy = xy;
    plan
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn udim_and_wrap() {
        let udims = [KernelImageUdim { tile: 1, image_texture_id: 0 },
                     KernelImageUdim { tile: 1002, image_texture_id: 7 }];
        let mut uv = Float2::new(1.25, 0.5);
        assert_eq!(kernel_image_udim_map(-1, &mut uv, &udims), 7);
        assert_eq!(uv, Float2::new(0.25, 0.5));
        let mut uv = Float2::new(1.25, -0.25);
        assert!(kernel_image_tile_wrap(ExtensionType::Mirror, &mut uv));
        assert!((uv.x - 0.75).abs() < 1e-6 && (uv.y - 0.25).abs() < 1e-6);
        assert!(!kernel_image_tile_wrap(ExtensionType::Clip, &mut Float2::new(2.0, 0.0)));
    }
    #[test] fn descriptor_packing() {
        let d = kernel_tile_descriptor_encode(5, 3);
        assert_eq!(kernel_tile_descriptor_image_info_id(d), 5);
        assert_eq!(kernel_tile_descriptor_offset(d), 3);
        assert!(kernel_tile_descriptor_loaded(d));
        assert!(!kernel_tile_descriptor_loaded(KERNEL_TILE_LOAD_NONE));
    }
}
