//! Shadow data shared between CPU and GPU: tilemaps, pages, packed sampling tiles.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_shadow_shared.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 376;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: shared CPU/GPU layout mirrored as plain structs; exact std430 padding and GPU-side sampling are backend concerns";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

/// Which face of a cube a punctual-light tilemap renders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum CubeFace { PosX=0, NegX=1, PosY=2, NegY=3, PosZ=4, NegZ=5 }
impl CubeFace {
    pub const ALL: [Self; 6] = [Self::PosX, Self::NegX, Self::PosY, Self::NegY, Self::PosZ, Self::NegZ];
    /// Outward normal of the face, in light space.
    pub fn normal(self) -> Vec3 {
        match self {
            Self::PosX => Vec3::new(1.0,0.0,0.0), Self::NegX => Vec3::new(-1.0,0.0,0.0),
            Self::PosY => Vec3::new(0.0,1.0,0.0), Self::NegY => Vec3::new(0.0,-1.0,0.0),
            Self::PosZ => Vec3::new(0.0,0.0,1.0), Self::NegZ => Vec3::new(0.0,0.0,-1.0),
        }
    }
    /// Face whose normal best aligns with a direction.
    pub fn from_direction(d: Vec3) -> Self {
        let a = Vec3::new(d.x.abs(), d.y.abs(), d.z.abs());
        if a.x >= a.y && a.x >= a.z { if d.x >= 0.0 { Self::PosX } else { Self::NegX } }
        else if a.y >= a.z { if d.y >= 0.0 { Self::PosY } else { Self::NegY } }
        else if d.z >= 0.0 { Self::PosZ } else { Self::NegZ }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ShadowProjectionType { Orthographic=0, Perspective=1, Cubeface=2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum LightType { Sun=0, Point=1, Spot=2, Area=3 }
impl LightType {
    pub fn is_directional(self) -> bool { matches!(self, Self::Sun) }
    pub fn tilemaps_needed(self) -> u32 {
        match self { Self::Sun => 0, Self::Point => 6, Self::Spot | Self::Area => 1 }
    }
}

/// Per-tilemap record uploaded for shadow rendering and sampling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowTileMapData {
    pub projection_type: ShadowProjectionType,
    pub light_type: LightType,
    pub level: i32,
    pub face: CubeFace,
    /// World-space size covered by one tilemap texel row at this level.
    pub texel_size: f32,
    pub clip_near: f32,
    pub clip_far: f32,
    pub is_dirty: bool,
    pub is_updated: bool,
}
impl Default for ShadowTileMapData {
    fn default() -> Self {
        Self { projection_type: ShadowProjectionType::Orthographic, light_type: LightType::Sun,
               level: 0, face: CubeFace::PosX, texel_size: 1.0,
               clip_near: 0.1, clip_far: 100.0, is_dirty: true, is_updated: false }
    }
}

/// One shadow render view: which tilemap, which LOD slice of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowRenderView { pub tilemap_index: i32, pub lod: i32, pub view_index: i32 }

/// Clipping data keeping casters outside a tilemap from leaking in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowTileMapClip {
    pub origin: Vec3,
    pub half_extent: f32,
    pub depth_min: f32,
    pub depth_max: f32,
}
impl ShadowTileMapClip {
    pub fn contains(&self, p: Vec3) -> bool {
        (p - self.origin).map(|v| v.abs()).max_component() <= self.half_extent
    }
}

/// Page-pool bookkeeping shared with the sampling side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowPagesInfoData {
    pub page_count: u32,
    pub pages_used: u32,
    pub page_resolution: u32,
    pub tilemap_resolution: u32,
}
impl ShadowPagesInfoData {
    pub fn free_pages(&self) -> u32 { self.page_count.saturating_sub(self.pages_used) }
    pub fn occupancy(&self) -> f32 {
        if self.page_count == 0 { 0.0 } else { self.pages_used as f32 / self.page_count as f32 }
    }
    pub fn tiles_per_page(&self) -> u32 {
        if self.page_resolution == 0 { 0 }
        else { let n = self.tilemap_resolution / self.page_resolution; n * n }
    }
}

/// Counters used for debug overlays and for deciding update budgets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowStatistics {
    pub tilemaps_total: u32,
    pub tilemaps_updated: u32,
    pub pages_allocated: u32,
    pub casters_drawn: u32,
}
impl ShadowStatistics {
    pub fn merge(&mut self, o: Self) {
        self.tilemaps_total += o.tilemaps_total;
        self.tilemaps_updated += o.tilemaps_updated;
        self.pages_allocated += o.pages_allocated;
        self.casters_drawn += o.casters_drawn;
    }
    pub fn update_fraction(&self) -> f32 {
        if self.tilemaps_total == 0 { 1.0 }
        else { self.tilemaps_updated as f32 / self.tilemaps_total as f32 }
    }
}

/// One tile inside a tilemap: where its page lives, or that it is empty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowTileData { pub page_index: i32, pub lod: i32, pub is_allocated: bool }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowFlags(pub u32);
impl ShadowFlags {
    pub const NONE: Self = Self(0);
    pub const DIRTY: Self = Self(1 << 0);
    pub const UPDATED: Self = Self(1 << 1);
    pub const CLIPPED: Self = Self(1 << 2);
    pub const EMPTY: Self = Self(1 << 3);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn with(self, o: Self) -> Self { Self(self.0 | o.0) }
    pub fn without(self, o: Self) -> Self { Self(self.0 & !o.0) }
}

/// Packed sampling-side tile reference. Packing page coordinates and
/// LOD into one word keeps the sampling buffer small; the pack/unpack
/// pair below is the CPU mirror of that encoding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowSamplingTile { pub page_x: u32, pub page_y: u32, pub lod: u32, pub flags: ShadowFlags }

pub fn shadow_page_pack(x: u32, y: u32) -> u32 { (x & 0xffff) | ((y & 0xffff) << 16) }
pub fn shadow_page_unpack(packed: u32) -> (u32, u32) { (packed & 0xffff, packed >> 16) }
pub fn shadow_tile_pack(x: u32, y: u32, lod: u32) -> u32 {
    (x & 0x3ff) | ((y & 0x3ff) << 10) | ((lod & 0xf) << 20)
}
pub fn shadow_tile_unpack(packed: u32) -> (u32, u32, u32) {
    (packed & 0x3ff, (packed >> 10) & 0x3ff, (packed >> 20) & 0xf)
}
pub fn shadow_lod_offset_pack(offset_x: i32, offset_y: i32) -> u32 {
    ((offset_x as u32) & 0xffff) | (((offset_y as u32) & 0xffff) << 16)
}
pub fn shadow_lod_offset_unpack(packed: u32) -> (i32, i32) {
    ((packed & 0xffff) as u16 as i16 as i32, (packed >> 16) as u16 as i16 as i32)
}
pub fn shadow_sampling_tile_pack(t: ShadowSamplingTile) -> u64 {
    (t.page_x as u64) | ((t.page_y as u64) << 16) | ((t.lod as u64) << 32)
        | ((t.flags.0 as u64) << 40)
}
pub fn shadow_sampling_tile_unpack(packed: u64) -> ShadowSamplingTile {
    ShadowSamplingTile {
        page_x: (packed & 0xffff) as u32,
        page_y: ((packed >> 16) & 0xffff) as u32,
        lod: ((packed >> 32) & 0xff) as u32,
        flags: ShadowFlags((packed >> 40) as u32),
    }
}
pub fn shadow_sampling_tile_create(page_x: u32, page_y: u32, lod: u32) -> ShadowSamplingTile {
    ShadowSamplingTile { page_x, page_y, lod, flags: ShadowFlags::NONE }
}

/// Offset of a cascade level inside the shared cascade grid.
pub fn shadow_cascade_grid_offset(level: i32, grid_width: i32) -> (i32, i32) {
    if grid_width <= 0 { return (0, 0); }
    (level.rem_euclid(grid_width), level.div_euclid(grid_width))
}

/// World-space coverage of a directional tilemap at `level`: each
/// level doubles the covered area (and halves texel density).
pub fn shadow_directional_coverage_get(level: i32, base_coverage: f32) -> f32 {
    base_coverage * 2f32.powi(level.max(0))
}
pub fn shadow_tile_size_get(level: i32, base_coverage: f32, tilemap_resolution: u32) -> f32 {
    if tilemap_resolution == 0 { return 0.0; }
    shadow_directional_coverage_get(level, base_coverage) / tilemap_resolution as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cube_face_from_direction() {
        assert_eq!(CubeFace::from_direction(Vec3::new(0.1, -2.0, 0.3)), CubeFace::NegY);
        assert_eq!(CubeFace::PosZ.normal(), Vec3::new(0.0, 0.0, 1.0));
    }
    #[test]
    fn pack_unpack_round_trips() {
        assert_eq!(shadow_page_unpack(shadow_page_pack(7, 9)), (7, 9));
        assert_eq!(shadow_tile_unpack(shadow_tile_pack(3, 4, 5)), (3, 4, 5));
        assert_eq!(shadow_lod_offset_unpack(shadow_lod_offset_pack(-2, 6)), (-2, 6));
        let t = ShadowSamplingTile { page_x: 1, page_y: 2, lod: 3, flags: ShadowFlags::DIRTY };
        assert_eq!(shadow_sampling_tile_unpack(shadow_sampling_tile_pack(t)), t);
    }
    #[test]
    fn coverage_doubles_per_level() {
        assert_eq!(shadow_directional_coverage_get(3, 2.0), 16.0);
        assert_eq!(shadow_cascade_grid_offset(5, 4), (1, 1));
    }
}
