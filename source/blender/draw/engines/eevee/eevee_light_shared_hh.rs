//! Rust mirror of `source/blender/draw/engines/eevee/eevee_light_shared.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_light_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 309;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const LIGHT_NO_SHADOW: i32 = -1;
pub const CULLING_MAX_ITEM: usize = 65536;
pub const CULLING_ZBIN_COUNT: usize = 4096;
pub const CULLING_TILE_RES: usize = 16;
const EEVEE_PI: f32 = core::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum WorldSunIndex { Combined = 0, Glossy = 1 }
impl WorldSunIndex { pub const MAX: u32 = 2; pub const DIFFUSE: u32 = 0; }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LightType {
    Sun = 0, SunOrtho = 1,
    OmniSphere = 10, OmniDisk = 11, SpotSphere = 12, SpotDisk = 13,
    Rect = 20, Ellipse = 21,
}
impl LightType {
    pub fn is_area(self) -> bool { (self as u32) >= 20 }
    pub fn is_point(self) -> bool { (10..=13).contains(&(self as u32)) }
    pub fn is_spot(self) -> bool { matches!(self, Self::SpotSphere | Self::SpotDisk) }
    pub fn is_sphere(self) -> bool { matches!(self, Self::SpotSphere | Self::OmniSphere) }
    pub fn is_oriented_disk(self) -> bool { matches!(self, Self::SpotDisk | Self::OmniDisk) }
    pub fn is_sun(self) -> bool { (self as u32) < 10 }
    pub fn is_local(self) -> bool { (self as u32) >= 10 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LightFlag(pub u32);
impl LightFlag {
    pub const CAMERA_HIDDEN: Self = Self(1 << 0);
    pub const USE_SHADOW_JITTER: Self = Self(1 << 1);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}

/// Transposed object-to-world transform stand-in (3 rows of xyz + w).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform { pub rows: [[f32; 4]; 3] }
impl Default for Transform {
    fn default() -> Self {
        Self { rows: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]] }
    }
}
impl Transform {
    pub fn x_axis(&self) -> [f32; 3] { [self.rows[0][0], self.rows[1][0], self.rows[2][0]] }
    pub fn y_axis(&self) -> [f32; 3] { [self.rows[0][1], self.rows[1][1], self.rows[2][1]] }
    pub fn z_axis(&self) -> [f32; 3] { [self.rows[0][2], self.rows[1][2], self.rows[2][2]] }
    pub fn location(&self) -> [f32; 3] { [self.rows[0][3], self.rows[1][3], self.rows[2][3]] }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightLocalCommon {
    pub shadow_position: [f32; 3],
    pub shadow_radius: f32,
    pub shape_radius: f32,
    pub influence_radius_max: f32,
    pub influence_radius_invsqr_surface: f32,
    pub influence_radius_invsqr_volume: f32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightLocalData { pub local: LightLocalCommon, pub tilemaps_count: i32 }
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightSpotData {
    pub local: LightLocalCommon, pub tilemaps_count: i32,
    pub spot_mul: f32, pub spot_size_inv: [f32; 2],
    pub spot_tan: f32, pub spot_bias: f32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightAreaData {
    pub local: LightLocalCommon, pub tilemaps_count: i32,
    pub size: [f32; 2], pub shadow_scale: f32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightSunData {
    pub direction: [f32; 3], pub shape_radius: f32,
    pub clipmap_base_offset_neg: [i32; 2], pub clipmap_base_offset_pos: [i32; 2],
    pub shadow_angle: f32, pub shadow_angle_cos: f32,
    pub clipmap_origin: [f32; 2], pub clipmap_lod_min: i32, pub clipmap_lod_max: i32,
}

/// The original overlays local/spot/area/sun in a union; the mirror
/// keeps them as an enum so invalid reinterpretation is impossible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightKindData {
    Local(LightLocalData), Spot(LightSpotData),
    Area(LightAreaData), Sun(LightSunData),
}
impl Default for LightKindData {
    fn default() -> Self { Self::Local(LightLocalData::default()) }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightData {
    pub object_to_world: Transform,
    pub power_factor: [f32; 4],
    pub shape_power: f32,
    pub point_power: f32,
    pub resource_id: u32,
    pub flags: LightFlag,
    pub color: [f32; 3],
    pub light_type: LightType,
    /// Ordered-int-bits encoded near/far clip (atomic-friendly).
    pub clip_near: i32, pub clip_far: i32,
    pub tilemap_index: i32,
    pub filter_radius: f32,
    pub lod_bias: f32, pub lod_min: f32,
    pub light_set_membership: [u32; 2],
    pub kind: LightKindData,
}
impl Default for LightData {
    fn default() -> Self {
        Self {
            object_to_world: Transform::default(), power_factor: [0.0; 4],
            shape_power: 0.0, point_power: 0.0, resource_id: 0,
            flags: LightFlag::default(), color: [1.0; 3],
            light_type: LightType::OmniSphere, clip_near: 0, clip_far: 0,
            tilemap_index: LIGHT_NO_SHADOW, filter_radius: 0.0,
            lod_bias: 0.0, lod_min: 0.0, light_set_membership: [0; 2],
            kind: LightKindData::default(),
        }
    }
}
impl LightData {
    pub fn position(&self) -> [f32; 3] { self.object_to_world.location() }
    pub fn casts_shadow(&self) -> bool { self.tilemap_index != LIGHT_NO_SHADOW }
    pub fn tilemap_max_get(&self) -> i32 {
        match &self.kind {
            LightKindData::Sun(s) =>
                self.tilemap_index + (s.clipmap_lod_max - s.clipmap_lod_min),
            LightKindData::Local(l) => self.tilemap_index + l.tilemaps_count - 1,
            LightKindData::Spot(s) => self.tilemap_index + s.tilemaps_count - 1,
            LightKindData::Area(a) => self.tilemap_index + a.tilemaps_count - 1,
        }
    }
    pub fn local_tilemap_count(&self) -> i32 {
        if self.light_type.is_spot() {
            if let LightKindData::Spot(s) = &self.kind {
                return if s.spot_tan > (EEVEE_PI / 4.0).tan() { 5 } else { 1 };
            }
            return 1;
        }
        if self.light_type.is_area() { 5 } else { 6 }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightCullingData {
    pub tile_to_uv_fac: [f32; 2],
    pub zbin_scale: f32, pub zbin_bias: f32,
    pub items_count: u32, pub local_lights_len: u32, pub sun_lights_len: u32,
    pub visible_count: u32, pub tile_size: f32,
    pub tile_x_len: u32, pub tile_y_len: u32, pub tile_word_len: u32,
    pub view_is_flipped: bool,
}
impl LightCullingData {
    pub fn tile_count(&self) -> u64 { self.tile_x_len as u64 * self.tile_y_len as u64 }
    /// Words of light bitmask needed for all tiles.
    pub fn tile_buffer_words(&self) -> u64 { self.tile_count() * self.tile_word_len as u64 }
    pub fn zbin_of(&self, linear_z: f32) -> i32 {
        let b = (linear_z * self.zbin_scale + self.zbin_bias) as i32;
        b.clamp(0, CULLING_ZBIN_COUNT as i32 - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_classification() {
        assert!(LightType::Rect.is_area() && LightType::Rect.is_local());
        assert!(LightType::SpotDisk.is_spot() && LightType::SpotDisk.is_oriented_disk());
        assert!(LightType::SunOrtho.is_sun() && !LightType::SunOrtho.is_local());
    }
    #[test]
    fn tilemap_counts() {
        let mut l = LightData::default();
        assert_eq!(l.local_tilemap_count(), 6);
        l.light_type = LightType::Rect;
        assert_eq!(l.local_tilemap_count(), 5);
    }
}
