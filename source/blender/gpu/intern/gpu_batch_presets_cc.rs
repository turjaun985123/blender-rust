//! Rust port of upstream Blender file `source/blender/gpu/intern/gpu_batch_presets.cc`.
//! Upstream commit: 7d892b4e. Preset sphere/quad geometry, registry and init/exit.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_batch_presets.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 289;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend batch/buffer creation omitted; preset geometry is CPU-generated";

use std::f32::consts::PI;

#[derive(Clone, Debug, PartialEq)]
pub struct PresetBatch {
    pub prim: &'static str,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
}
impl PresetBatch {
    pub fn vertex_len(&self) -> usize { self.positions.len() }
}

/// 3D preset format: pos (vec3) + nor (vec3), stride 24.
pub const PRESET_3D_ATTRS: [(&str, u32); 2] = [("pos", 0), ("nor", 12)];
pub const PRESET_3D_STRIDE: u32 = 24;
/// 2D preset format: pos (vec2) + color (vec4), stride 24.
pub const PRESET_2D_ATTRS: [(&str, u32); 2] = [("pos", 0), ("color", 8)];
pub const PRESET_2D_STRIDE: u32 = 24;

fn sphere_vert(lat: f32, lon: f32) -> [f32; 3] {
    [lat.sin() * lon.cos(), lat.cos(), lat.sin() * lon.sin()]
}

/// Lat/long sphere triangles; vertex count `(lat_res - 1) * lon_res * 6`
/// with pole rows emitting one triangle instead of two.
pub fn sphere(lat_res: i32, lon_res: i32) -> PresetBatch {
    let lon_inc = 2.0 * PI / lon_res as f32;
    let lat_inc = PI / lat_res as f32;
    let mut batch = PresetBatch {
        prim: "tris", positions: Vec::new(), normals: Vec::new(),
        colors: Vec::new(),
    };
    let mut push = |batch: &mut PresetBatch, lat: f32, lon: f32| {
        let p = sphere_vert(lat, lon);
        batch.positions.push(p);
        batch.normals.push(p);
    };
    let mut lon = 0.0f32;
    for _ in 0..lon_res {
        let mut lat = 0.0f32;
        for j in 0..lat_res {
            if j != lat_res - 1 {
                push(&mut batch, lat + lat_inc, lon + lon_inc);
                push(&mut batch, lat + lat_inc, lon);
                push(&mut batch, lat, lon);
            }
            if j != 0 {
                push(&mut batch, lat, lon + lon_inc);
                push(&mut batch, lat + lat_inc, lon + lon_inc);
                push(&mut batch, lat, lon);
            }
            lat += lat_inc;
        }
        lon += lon_inc;
    }
    batch
}

/// Lat/long sphere wireframe lines.
pub fn sphere_wire(lat_res: i32, lon_res: i32) -> PresetBatch {
    let lon_inc = 2.0 * PI / lon_res as f32;
    let lat_inc = PI / lat_res as f32;
    let mut batch = PresetBatch {
        prim: "lines", positions: Vec::new(), normals: Vec::new(),
        colors: Vec::new(),
    };
    let mut push = |batch: &mut PresetBatch, lat: f32, lon: f32| {
        let p = sphere_vert(lat, lon);
        batch.positions.push(p);
        batch.normals.push(p);
    };
    let mut lon = 0.0f32;
    for _ in 0..lon_res {
        let mut lat = 0.0f32;
        for j in 0..lat_res {
            push(&mut batch, lat + lat_inc, lon);
            push(&mut batch, lat, lon);
            if j != lat_res - 1 {
                push(&mut batch, lat + lat_inc, lon + lon_inc);
                push(&mut batch, lat + lat_inc, lon);
            }
            lat += lat_inc;
        }
        lon += lon_inc;
    }
    batch
}

/// Unit quad as a triangle strip, positions (0,0) (0,1) (1,0) (1,1).
pub fn quad() -> PresetBatch {
    PresetBatch {
        prim: "tri_strip",
        positions: vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0],
                        [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
        normals: Vec::new(),
        colors: vec![[0.0; 4]; 4],
    }
}

#[derive(Clone, Debug, Default)]
pub struct Presets {
    pub sphere_high: Option<PresetBatch>,
    pub sphere_med: Option<PresetBatch>,
    pub sphere_low: Option<PresetBatch>,
    pub sphere_wire_low: Option<PresetBatch>,
    pub sphere_wire_med: Option<PresetBatch>,
    pub quad: Option<PresetBatch>,
    /// Registered preset batches / storage buffers awaiting exit cleanup.
    pub registered_batches: Vec<String>,
    pub registered_buffers: Vec<String>,
    pub initialized: bool,
}
impl Presets {
    pub fn init(&mut self) {
        self.sphere_low = Some(sphere(8, 16));
        self.register("sphere_low");
        self.sphere_med = Some(sphere(16, 10));
        self.register("sphere_med");
        self.sphere_high = Some(sphere(32, 24));
        self.register("sphere_high");
        self.sphere_wire_low = Some(sphere_wire(6, 8));
        self.register("sphere_wire_low");
        self.sphere_wire_med = Some(sphere_wire(8, 16));
        self.register("sphere_wire_med");
        self.initialized = true;
    }
    fn register(&mut self, name: &str) {
        self.registered_batches.push(name.to_string());
    }
    pub fn register_batch(&mut self, name: &str) { self.register(name); }
    pub fn register_storage_buffer(&mut self, name: &str) {
        self.registered_buffers.push(name.to_string());
    }
    /// LOD 0 low, 1 medium, 2 high.
    pub fn sphere_preset(&self, lod: i32) -> Option<&PresetBatch> {
        debug_assert!((0..=2).contains(&lod));
        match lod {
            0 => self.sphere_low.as_ref(),
            1 => self.sphere_med.as_ref(),
            _ => self.sphere_high.as_ref(),
        }
    }
    pub fn sphere_wire_preset(&self, lod: i32) -> Option<&PresetBatch> {
        debug_assert!((0..=1).contains(&lod));
        if lod == 0 { self.sphere_wire_low.as_ref() }
        else { self.sphere_wire_med.as_ref() }
    }
    pub fn quad_preset(&mut self) -> &PresetBatch {
        if self.quad.is_none() {
            self.quad = Some(quad());
            self.register("quad");
        }
        self.quad.as_ref().unwrap()
    }
    /// Free every registered preset and reset the registry.
    pub fn exit(&mut self) -> (usize, usize) {
        let batches = self.registered_batches.len();
        let buffers = self.registered_buffers.len();
        *self = Self::default();
        (batches, buffers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preset_geometry() {
        assert_eq!(sphere(8, 16).vertex_len(), 7 * 16 * 6);
        assert_eq!(sphere_wire(6, 8).vertex_len(),
                   (6 * 8 * 2) + (5 * 8 * 2));
        assert_eq!(quad().vertex_len(), 4);
        let mut presets = Presets::default();
        presets.init();
        assert!(presets.sphere_preset(2).is_some());
        assert!(presets.sphere_wire_preset(1).is_some());
        assert_eq!(presets.quad_preset().vertex_len(), 4);
        let (batches, _) = presets.exit();
        assert_eq!(batches, 6);
        assert!(!presets.initialized);
    }
}
