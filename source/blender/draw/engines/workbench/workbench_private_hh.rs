//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_private.hh` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_private.hh";
pub const ORIGINAL_LINES: u32 = 639;
pub const STATUS: &str = "written-partial: pass/resource declarations as stand-in state; GPU objects named, not created";

//! Private declarations: shader cache, material, scene/object state,
//! resources, and every pass class. Logic that lives in the header
//! (packing, stencil bits, key hashing) is implemented; the rest is
//! typed stand-in state mirroring field names and defaults.

pub const DEBUG_SHADOW_VOLUME: bool = false;
pub const GEOMETRY_TYPE_LEN: usize = 4;
pub const PIPELINE_TYPE_LEN: usize = 2;
pub const LIGHTING_TYPE_LEN: usize = 3;
pub const SHADER_TYPE_LEN: usize = 2;
pub const CAVITY_MAX_SAMPLES: usize = 512;
pub const JITTER_TX_SIZE: usize = 64;
pub const DOF_KERNEL_RADIUS: i32 = 3;
pub const DOF_SAMPLES_LEN: usize = 49;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StencilBits { Background = 0, Object = 1 << 0, ObjectInFront = 1 << 1 }

pub fn unit_float_to_uchar_clamp(v: f32) -> u32 { (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material { pub base_color: [f32; 3], pub packed_data: u32 }
impl Default for Material {
    fn default() -> Self { Self { base_color: [0.0; 3], packed_data: 0 } }
}
impl Material {
    pub fn from_color(color: [f32; 3]) -> Self {
        Self { base_color: color, packed_data: Self::pack_data(0.0, 0.4, 1.0) }
    }
    pub fn pack_data(metallic: f32, roughness: f32, alpha: f32) -> u32 {
        (unit_float_to_uchar_clamp(alpha) << 16)
            | (unit_float_to_uchar_clamp(roughness.max(0.0).sqrt()) << 8)
            | unit_float_to_uchar_clamp(metallic)
    }
    pub fn is_transparent(&self) -> bool {
        const FULL: u32 = 0x00ff_0000;
        self.packed_data & FULL != FULL
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterialTexture {
    pub name: Option<String>,
    pub has_texture: bool,
    pub has_tile_mapping: bool,
    pub sampler_as_uint: u32,
    pub premultiplied: bool,
    pub alpha_cutoff: bool,
}

#[derive(Clone, Debug)]
pub struct SceneState {
    pub has_camera: bool,
    pub view_projection: [f32; 16],
    pub view_forward: [f32; 3],
    pub resolution: [i32; 2],
    pub object_mode: i32,
    pub lighting_type: i32, // 0 flat, 1 studio, 2 matcap
    pub xray_mode: bool,
    pub cull_backface: bool,
    pub clip_planes: Vec<[f32; 4]>,
    pub background_color: [f32; 4],
    pub draw_cavity: bool,
    pub draw_curvature: bool,
    pub draw_shadows: bool,
    pub draw_outline: bool,
    pub draw_dof: bool,
    pub draw_aa: bool,
    pub draw_object_id: bool,
    pub shadows_use_rt: bool,
    pub sample: i32,
    pub samples_len: i32,
    pub reset_taa_next_sample: bool,
    pub render_finished: bool,
    pub updated: bool,
    pub alpha_hash_scale: f32,
    pub material_override: Material,
    pub material_attribute_color: Material, // r == -1: use vertex color
    pub show_paint_bvh_debug: bool,
}
impl Default for SceneState {
    fn default() -> Self {
        let mut vp = [0.0f32; 16];
        vp[0] = 1.0; vp[5] = 1.0; vp[10] = 1.0; vp[15] = 1.0;
        Self { has_camera: false, view_projection: vp, view_forward: [0.0; 3],
            resolution: [0, 0], object_mode: 0, lighting_type: 1, xray_mode: false,
            cull_backface: false, clip_planes: Vec::new(), background_color: [0.0; 4],
            draw_cavity: false, draw_curvature: false, draw_shadows: false,
            draw_outline: false, draw_dof: false, draw_aa: false, draw_object_id: false,
            shadows_use_rt: false, sample: 0, samples_len: 0, reset_taa_next_sample: false,
            render_finished: false, updated: false, alpha_hash_scale: 1.0,
            material_override: Material::from_color([1.0; 3]),
            material_attribute_color: Material::from_color([-1.0; 3]),
            show_paint_bvh_debug: false }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ObjectState {
    pub color_type: i32,
    pub image_paint_override: MaterialTexture,
    pub show_missing_texture: bool,
    pub draw_shadow: bool,
    pub use_per_material_batches: bool,
    pub sculpt_pbvh: bool,
}

#[derive(Clone, Debug, Default)]
pub struct CavityEffectState {
    pub sample: i32,
    pub sample_count: i32,
    pub curvature_enabled: bool,
    pub cavity_enabled: bool,
}

#[derive(Clone, Debug)]
pub struct SceneResources {
    pub current_matcap: String,
    pub current_matcap_working_space: String,
    pub texture_names: Vec<&'static str>,
    pub framebuffer_names: Vec<&'static str>,
    pub material_buf_len: usize,
    pub clip_planes_buf: [[f32; 4]; 6],
    pub cavity: CavityEffectState,
    pub missing_texture: MaterialTexture,
    pub has_volume_cube_batch: bool,
}
impl Default for SceneResources {
    fn default() -> Self {
        Self { current_matcap: String::new(), current_matcap_working_space: String::new(),
            texture_names: vec!["matcap_tx", "wb_object_id_tx", "wb_jitter_tx",
                                "dummy_texture", "dummy_tile_data", "dummy_tile_array"],
            framebuffer_names: vec!["Clear Main", "Clear Depth", "Clear In Front"],
            material_buf_len: 0, clip_planes_buf: [[0.0; 4]; 6],
            cavity: CavityEffectState::default(),
            missing_texture: MaterialTexture::default(), has_volume_cube_batch: false }
    }
}

/// Texture sub-pass cache key with upstream hash inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureSubPassKey { pub texture_id: u64, pub sampler_as_uint: u32, pub geom_type: i32 }
impl TextureSubPassKey {
    pub fn hash(&self) -> u64 {
        let mut h = self.texture_id ^ 0x9e37_79b9_7f4a_7c15;
        h = (h ^ self.sampler_as_uint as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^ (self.geom_type as u64).wrapping_mul(0x94d0_49bb_1331_11eb)
    }
}

#[derive(Clone, Debug)]
pub struct MeshPassState {
    pub name: &'static str,
    pub subpass_present: [[bool; SHADER_TYPE_LEN]; GEOMETRY_TYPE_LEN],
    pub texture_subpass_count: usize,
    pub pipeline: i32,
    pub lighting: i32,
    pub clip: bool,
    pub is_empty: bool,
}
impl MeshPassState {
    pub fn new(name: &'static str) -> Self {
        Self { name, subpass_present: [[false; SHADER_TYPE_LEN]; GEOMETRY_TYPE_LEN],
               texture_subpass_count: 0, pipeline: 0, lighting: 0, clip: false, is_empty: true }
    }
    pub fn init_subpasses(&mut self, pipeline: i32, lighting: i32, clip: bool) {
        self.texture_subpass_count = 0;
        self.pipeline = pipeline; self.lighting = lighting; self.clip = clip;
        self.subpass_present = [[false; SHADER_TYPE_LEN]; GEOMETRY_TYPE_LEN];
    }
}

#[derive(Clone, Debug)]
pub struct OpaquePassState {
    pub gbuffer: MeshPassState,
    pub gbuffer_in_front: MeshPassState,
    pub textures: Vec<&'static str>,
    pub framebuffers: Vec<&'static str>,
}
impl Default for OpaquePassState {
    fn default() -> Self { Self {
        gbuffer: MeshPassState::new("Opaque.Gbuffer"),
        gbuffer_in_front: MeshPassState::new("Opaque.GbufferInFront"),
        textures: vec!["gbuffer_normal_tx", "gbuffer_material_tx", "shadow_depth_stencil_tx"],
        framebuffers: vec!["Opaque.Gbuffer", "Opaque.GbufferInFront",
                           "Opaque.Deferred", "Opaque.Clear"] } }
}
impl OpaquePassState {
    pub fn is_empty(&self) -> bool { self.gbuffer.is_empty && self.gbuffer_in_front.is_empty }
}

#[derive(Clone, Debug)]
pub struct TransparentPassState {
    pub accumulation: MeshPassState,
    pub accumulation_in_front: MeshPassState,
    pub textures: Vec<&'static str>,
}
impl Default for TransparentPassState {
    fn default() -> Self { Self {
        accumulation: MeshPassState::new("Transparent.Accumulation"),
        accumulation_in_front: MeshPassState::new("Transparent.AccumulationInFront"),
        textures: vec!["accumulation_accumulation_tx", "accumulation_reveal_tx"] } }
}
impl TransparentPassState {
    pub fn is_empty(&self) -> bool {
        self.accumulation.is_empty && self.accumulation_in_front.is_empty
    }
}

#[derive(Clone, Debug)]
pub struct TransparentDepthPassState {
    pub main: MeshPassState,
    pub in_front: MeshPassState,
}
impl Default for TransparentDepthPassState {
    fn default() -> Self { Self {
        main: MeshPassState::new("TransparentDepth.Main"),
        in_front: MeshPassState::new("TransparentDepth.InFront") } }
}
impl TransparentDepthPassState {
    pub fn is_empty(&self) -> bool { self.main.is_empty && self.in_front.is_empty }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShadowPassType { Pass = 0, Fail, ForcedFail, Max }

#[derive(Clone, Debug, Default)]
pub struct ShadowViewState {
    pub force_fail_method: bool,
    pub light_direction: [f32; 3],
    pub current_pass_type: i32,
    pub manager_fingerprint: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ShadowPassState {
    pub enabled: bool,
    pub use_raytracing: bool,
    pub needs_rt_update: bool,
    pub pass_names: Vec<&'static str>,
    /// [pass type][manifold][cap] sub-pass presence.
    pub subpasses: [[[bool; 2]; 2]; 3],
    pub view: ShadowViewState,
}
impl ShadowPassState {
    pub fn new() -> Self { Self { pass_names: vec!["Shadow.Pass", "Shadow.Fail",
        "Shadow.ForcedFail", "Shadow.RayQuery"], ..Default::default() } }
    pub fn is_debug(&self) -> bool { DEBUG_SHADOW_VOLUME }
}

#[derive(Clone, Debug)]
pub struct VolumePassState {
    pub active: bool,
    pub dummy_textures: Vec<&'static str>,
}
impl Default for VolumePassState {
    fn default() -> Self { Self { active: true, dummy_textures: vec![
        "Volume.Dummy Shadow Tx", "Volume.Dummy Volume Tx",
        "Volume.Dummy Flag Tx", "Volume.Dummy Coba Tx"] } }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OutlinePassState { pub enabled: bool }

#[derive(Clone, Debug, Default)]
pub struct DofPassState {
    pub enabled: bool,
    pub offset: f32,
    pub aperture_size: f32,
    pub distance: f32,
    pub invsensor_size: f32,
    pub near: f32,
    pub far: f32,
    pub blades: f32,
    pub rotation: f32,
    pub ratio: f32,
    pub pass_names: Vec<&'static str>,
}
impl DofPassState {
    pub fn new() -> Self { Self { pass_names: vec![
        "Workbench.DoF.DownSample", "Workbench.DoF.DownSample2", "Workbench.DoF.DownSample3",
        "Workbench.DoF.Blur", "Workbench.DoF.Blur2", "Workbench.DoF.Resolve"],
        ..Default::default() } }
}

#[derive(Clone, Debug)]
pub struct AntiAliasingPassState {
    pub enabled: bool,
    pub weight_accum: f32,
    pub weights: [f32; 9],
    pub weights_sum: f32,
    pub smaa_viewport_metrics: [f32; 4],
    pub smaa_mix_factor: f32,
    pub texture_names: Vec<&'static str>,
    pub pass_names: Vec<&'static str>,
}
impl Default for AntiAliasingPassState {
    fn default() -> Self { Self { enabled: false, weight_accum: 0.0, weights: [0.0; 9],
        weights_sum: 0.0, smaa_viewport_metrics: [0.0; 4], smaa_mix_factor: 0.0,
        texture_names: vec!["sample0_depth_tx", "sample0_depth_in_front_tx",
            "taa_accumulation_tx", "smaa_search_tx", "smaa_area_tx",
            "smaa_edge_tx", "smaa_weight_tx"],
        pass_names: vec!["TAA.Accumulation", "SMAA.EdgeDetect", "SMAA.BlendWeights",
                         "SMAA.Resolve", "Overlay Depth"] } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        assert_eq!(StencilBits::ObjectInFront as u8, 2);
        let s = SceneState::default();
        assert_eq!(s.material_attribute_color.base_color, [-1.0; 3]);
        assert_eq!(s.alpha_hash_scale, 1.0);
        assert!(OpaquePassState::default().is_empty());
        assert_eq!(DOF_SAMPLES_LEN, 49);
    }
    #[test] fn key_hash_stable() {
        let k = TextureSubPassKey { texture_id: 7, sampler_as_uint: 3, geom_type: 1 };
        assert_eq!(k.hash(), k.hash());
    }
}
