//! Rust mirror of `source/blender/draw/engines/eevee/eevee_light.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_light.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 224;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU storage buffers and culling/update passes omitted; light record, buffer/pass descriptors and thresholds mirrored";

pub const MAX_MEMORY_THRESHOLD: u32 = 32 * 1024 * 1024; // 32 MiB
pub const MAX_WORD_COUNT_THRESHOLD: u32 = MAX_MEMORY_THRESHOLD / 4;
pub const MAX_TILE_COUNT_THRESHOLD: u32 = 8192;
pub const LIGHT_CHUNK: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferDesc { pub name: &'static str, pub chunked: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc { pub name: &'static str }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightKind { Sun, SunOrtho, OmniSphere, OmniDisk, SpotSphere, SpotDisk, Rect, Ellipse }

/// Host-side light record (the GPU LightData lives in the shared
/// header mirror; this adds sync/shadow bookkeeping).
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub kind: LightKind,
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub power: f32,
    pub radius: f32,
    pub shadow_tilemap_index: i32,
    pub resource_id: u32,
    pub synced: bool,
}
impl Default for Light {
    fn default() -> Self {
        Self { kind: LightKind::OmniSphere, position: [0.0; 3], color: [1.0; 3],
               power: 1.0, radius: 0.0, shadow_tilemap_index: -1,
               resource_id: 0, synced: false }
    }
}
impl Light {
    pub fn shadow_ensure(&mut self, next_tilemap: i32) -> i32 {
        if self.shadow_tilemap_index < 0 { self.shadow_tilemap_index = next_tilemap; }
        self.shadow_tilemap_index
    }
    pub fn shadow_discard_safe(&mut self) { self.shadow_tilemap_index = -1; }
    pub fn casts_shadow(&self) -> bool { self.shadow_tilemap_index >= 0 }
    /// Shadow LOD floor from light size: larger lights may use
    /// coarser tilemaps.
    pub fn shadow_lod_min_get(&self) -> f32 {
        if self.radius <= 0.0 { 0.0 } else { self.radius.log2().max(0.0) }
    }
    pub fn shadow_shape_size_get(&self) -> f32 { self.radius * 2.0 }
    /// Distance where irradiance falls below `threshold`.
    pub fn attenuation_radius_get(&self, threshold: f32) -> f32 {
        if threshold <= 0.0 || self.power <= 0.0 { return 0.0; }
        (self.power / threshold).sqrt()
    }
}

#[derive(Debug, Clone)]
pub struct LightModule {
    pub light_buf: BufferDesc,
    pub culling_light_buf: BufferDesc,
    pub culling_data_buf: BufferDesc,
    pub culling_zdist_buf: BufferDesc,
    pub culling_key_buf: BufferDesc,
    pub culling_zbin_buf: BufferDesc,
    pub culling_tile_buf: BufferDesc,
    pub culling_ps: PassDesc,
    pub update_ps: PassDesc,
    pub shape_display_ps: PassDesc,
    pub debug_draw_ps: PassDesc,
    pub lights: Vec<Light>,
    pub world_sun_count: u32,
    syncing: bool,
}
impl Default for LightModule {
    fn default() -> Self {
        let buf = |name| BufferDesc { name, chunked: true };
        Self {
            light_buf: buf("Lights_no_cull"),
            culling_light_buf: buf("Lights_culled"),
            culling_data_buf: BufferDesc { name: "LightCull_data", chunked: false },
            culling_zdist_buf: buf("LightCull_zdist"),
            culling_key_buf: buf("LightCull_key"),
            culling_zbin_buf: buf("LightCull_zbin"),
            culling_tile_buf: buf("LightCull_tile"),
            culling_ps: PassDesc { name: "LightCulling" },
            update_ps: PassDesc { name: "LightUpdate" },
            shape_display_ps: PassDesc { name: "Light.ShapeDisplay" },
            debug_draw_ps: PassDesc { name: "LightCulling.Debug" },
            lights: Vec::new(), world_sun_count: 0, syncing: false,
        }
    }
}
impl LightModule {
    pub fn begin_sync(&mut self) { self.syncing = true; self.lights.clear(); }
    pub fn sync_light(&mut self, light: Light) -> usize {
        let idx = self.lights.len();
        self.lights.push(light);
        idx
    }
    pub fn add_world_sun_light(&mut self, direction: [f32; 3], color: [f32; 3]) {
        let mut l = Light { kind: LightKind::Sun, color, ..Light::default() };
        l.position = direction;
        self.lights.push(l);
        self.world_sun_count += 1;
    }
    pub fn end_sync(&mut self) {
        self.syncing = false;
        for l in &mut self.lights { l.synced = true; }
    }
    pub fn is_syncing(&self) -> bool { self.syncing }
    pub fn local_light_count(&self) -> usize {
        self.lights.iter().filter(|l| !matches!(l.kind, LightKind::Sun | LightKind::SunOrtho)).count()
    }
    pub fn sun_light_count(&self) -> usize { self.lights.len() - self.local_light_count() }
    /// Chunked buffer capacity rounded up to LIGHT_CHUNK.
    pub fn buffer_capacity(&self) -> usize {
        self.lights.len().div_ceil(LIGHT_CHUNK) * LIGHT_CHUNK
    }
    /// Whether tile culling data fits the memory thresholds; above
    /// them the original falls back to fewer tiles / no culling.
    pub fn culling_fits(&self, tile_count: u32, words_per_tile: u32) -> bool {
        tile_count <= MAX_TILE_COUNT_THRESHOLD
            && tile_count.saturating_mul(words_per_tile) <= MAX_WORD_COUNT_THRESHOLD
    }
    pub fn bind_resources(&self) -> [&'static str; 3] {
        [self.light_buf.name, self.culling_data_buf.name, self.culling_tile_buf.name]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_and_counts() {
        let mut m = LightModule::default();
        m.begin_sync();
        m.sync_light(Light::default());
        m.add_world_sun_light([0.0, 0.0, 1.0], [1.0; 3]);
        m.end_sync();
        assert_eq!(m.local_light_count(), 1);
        assert_eq!(m.sun_light_count(), 1);
        assert_eq!(m.buffer_capacity(), LIGHT_CHUNK);
        assert!(m.culling_fits(8192, 16));
        assert!(!m.culling_fits(16384, 16));
    }
}
