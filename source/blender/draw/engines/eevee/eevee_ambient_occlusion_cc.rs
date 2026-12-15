//! Rust mirror of `engines/eevee/eevee_ambient_occlusion.cc` (GTAO).
//! CPU-mirror: init/sync parameter derivation and the render-pass
//! descriptor (bindings, specialization constants, dispatch size).
//! Horizon scan itself is GPU work and is recorded, not run.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_ambient_occlusion.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 107;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Render-pass flag bit (`EEVEE_RENDER_PASS_AO` stand-in value).
pub const RENDER_PASS_AO: u32 = 1 << 8;
/// `AMBIENT_OCCLUSION_PASS_TILE_SIZE`.
pub const PASS_TILE_SIZE: i32 = 16;
/// Texture slot for utility texture (`RBUFS_UTILITY_TEX_SLOT`).
pub const UTILITY_TEX_SLOT: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AoData {
    pub lod_factor_ao: f32,
    pub lod_factor: f32,
    pub angle_bias: f32,
    pub thickness_near: f32,
    pub pixel_size: [f32; 2],
    pub distance: f32,
    pub gi_distance: f32,
}

impl Default for AoData {
    fn default() -> Self {
        Self { lod_factor_ao: 0.0, lod_factor: 0.0, angle_bias: 1.0,
            thickness_near: 0.0, pixel_size: [0.0, 0.0],
            distance: 0.0, gi_distance: 0.0 }
    }
}

/// Scene fast-GI settings read in init/sync (`SceneEEVEE` subset).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneFastGi {
    pub quality: f32,
    pub bias: f32,
    pub thickness_near: f32,
    pub ray_count: i32,
    pub step_count: i32,
    pub distance: f32,
}

/// View-layer AO settings (`ViewLayerEEVEE` subset).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewLayerAo { pub ambient_occlusion_distance: f32 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub kind: &'static str,
    pub name: &'static str,
    pub slot: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PassSyncDesc {
    pub shader: &'static str,
    pub specialize: Vec<(&'static str, i32)>,
    pub bindings: Vec<Binding>,
    pub push_constants: Vec<&'static str>,
    pub barriers: Vec<&'static str>,
    pub dispatch: [i32; 2],
}

fn divide_ceil(a: i32, b: i32) -> i32 { (a + b - 1) / b }

#[derive(Debug, Clone, Default)]
pub struct AmbientOcclusion {
    pub render_pass_enabled: bool,
    pub ray_count: i32,
    pub step_count: i32,
    pub data: AoData,
    pub dummy_texture_extent: [i32; 2],
    pub synced_pass: Option<PassSyncDesc>,
    pub submitted_passes: u32,
    pub hiz_updates: u32,
}

impl AmbientOcclusion {
    pub fn new() -> Self { Self::default() }

    /// `init()`: derive LOD/bias factors; AO node uses its own samples.
    pub fn init(&mut self, enabled_passes: u32, scene: &SceneFastGi,
        render_extent: [i32; 2]) {
        self.render_pass_enabled = enabled_passes & RENDER_PASS_AO != 0;
        self.data.lod_factor_ao = 1.0 / (1.0 + scene.quality * 4.0);
        // Scale up to LOD 5 at the end of the ray.
        self.data.lod_factor = (1.0 - scene.quality) * 0.2;
        self.data.angle_bias = 1.0 / (1.0f32 - scene.bias).max(1e-8);
        self.data.thickness_near = scene.thickness_near;
        // x2 because applied in NDC [-1..1].
        self.data.pixel_size = [
            2.0 / render_extent[0].max(1) as f32,
            2.0 / render_extent[1].max(1) as f32,
        ];
        self.ray_count = scene.ray_count;
        self.step_count = scene.step_count;
        self.dummy_texture_extent = [1, 1];
    }

    /// `sync()`: distances fall back to twice the camera bound radius;
    /// pass is only built when the AO render pass is enabled.
    /// Camera must be synced first (bound radius input).
    pub fn sync(&mut self, scene: &SceneFastGi, view_layer: &ViewLayerAo,
        camera_bound_radius: f32, render_extent: [i32; 2],
        normal_layer_index: i32, ao_layer_index: i32) {
        let max_distance = camera_bound_radius * 2.0;
        self.data.distance = if view_layer.ambient_occlusion_distance > 0.0 {
            view_layer.ambient_occlusion_distance
        } else { max_distance };
        self.data.gi_distance = if scene.distance > 0.0 {
            scene.distance
        } else { max_distance };
        if !self.render_pass_enabled {
            self.synced_pass = None;
            return;
        }
        let _ = (normal_layer_index, ao_layer_index);
        self.synced_pass = Some(PassSyncDesc {
            shader: "AMBIENT_OCCLUSION_PASS",
            specialize: vec![
                ("ao_slice_count", self.ray_count),
                ("ao_step_count", self.step_count),
            ],
            bindings: vec![
                Binding { kind: "texture", name: "utility_tx", slot: Some(UTILITY_TEX_SLOT) },
                Binding { kind: "resources", name: "uniform_data", slot: None },
                Binding { kind: "resources", name: "sampling", slot: None },
                Binding { kind: "resources", name: "hiz_buffer.front", slot: None },
                Binding { kind: "texture", name: "dummy_tx", slot: None },
                Binding { kind: "image", name: "in_normal_img", slot: None },
                Binding { kind: "image", name: "out_ao_img", slot: None },
            ],
            push_constants: vec!["in_normal_img_layer_index", "out_ao_img_layer_index"],
            barriers: vec!["GPU_BARRIER_SHADER_IMAGE_ACCESS", "GPU_BARRIER_TEXTURE_FETCH"],
            dispatch: [divide_ceil(render_extent[0], PASS_TILE_SIZE),
                divide_ceil(render_extent[1], PASS_TILE_SIZE)],
        });
    }

    /// `render_pass(view)`: update HiZ, submit pass if enabled.
    pub fn render_pass(&mut self) -> bool {
        if !self.render_pass_enabled { return false; }
        self.hiz_updates += 1;
        self.submitted_passes += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> SceneFastGi {
        SceneFastGi { quality: 0.5, bias: 0.0, thickness_near: 0.1,
            ray_count: 4, step_count: 8, distance: 0.0 }
    }
    #[test]
    fn init_and_sync() {
        let mut ao = AmbientOcclusion::new();
        ao.init(RENDER_PASS_AO, &scene(), [1920, 1080]);
        assert!(ao.render_pass_enabled);
        assert!((ao.data.lod_factor_ao - 1.0 / 3.0).abs() < 1e-6);
        assert!((ao.data.lod_factor - 0.1).abs() < 1e-6);
        ao.sync(&scene(), &ViewLayerAo { ambient_occlusion_distance: 0.0 },
            10.0, [1920, 1080], 0, 1);
        assert_eq!(ao.data.distance, 20.0);
        assert_eq!(ao.data.gi_distance, 20.0);
        let pass = ao.synced_pass.as_ref().unwrap();
        assert_eq!(pass.dispatch, [120, 68]);
        assert!(ao.render_pass());
    }
    #[test]
    fn disabled_pass_not_built() {
        let mut ao = AmbientOcclusion::new();
        ao.init(0, &scene(), [64, 64]);
        ao.sync(&scene(), &ViewLayerAo { ambient_occlusion_distance: 5.0 },
            10.0, [64, 64], 0, 1);
        assert_eq!(ao.data.distance, 5.0);
        assert!(ao.synced_pass.is_none());
        assert!(!ao.render_pass());
    }
}
