//! Scene synchronisation orchestration: recalc-flag routing, integrator
//! and film settings from scene properties, render passes, image sync,
//! early host-data freeing, and scene/session/denoise parameter builders.
//! Own-word mirror over property-bag stand-ins; see STATUS.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/sync.cpp";
pub const ORIGINAL_LINES: u32 = 1283;
pub const STATUS: &str = "written-partial: RNA/depsgraph traversal, object/light/camera/geometry sync bodies, device selection, pass allocation in film";
use std::collections::{BTreeMap, BTreeSet};

/// Property bag stand-in for RNA reads.
#[derive(Clone, Debug, Default)]
pub struct Props {
    pub bools: BTreeMap<String, bool>,
    pub ints: BTreeMap<String, i64>,
    pub floats: BTreeMap<String, f32>,
    pub strings: BTreeMap<String, String>,
}
impl Props {
    pub fn get_boolean(&self, name: &str) -> bool { self.bools.get(name).copied().unwrap_or(false) }
    pub fn get_int(&self, name: &str) -> i64 { self.ints.get(name).copied().unwrap_or(0) }
    pub fn get_float(&self, name: &str) -> f32 { self.floats.get(name).copied().unwrap_or(0.0) }
    pub fn get_enum(&self, name: &str, num: i64, fallback: i64) -> i64 {
        let v = self.get_int(name);
        if v >= 0 && v < num { v } else { fallback }
    }
}
pub fn hash_uint2(a: i64, b: i64) -> i64 {
    // Deterministic mix for animated seeds (stand-in for the host hash).
    let mut x = (a as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ (b as u64).rotate_left(23);
    x ^= x >> 29; x = x.wrapping_mul(0xBF58476D1CE4E5B9); x ^= x >> 32;
    x as i64
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Integrator {
    pub min_bounce: i64, pub max_bounce: i64,
    pub max_diffuse_bounce: i64, pub max_glossy_bounce: i64,
    pub max_transmission_bounce: i64, pub max_volume_bounce: i64,
    pub transparent_min_bounce: i64, pub transparent_max_bounce: i64,
    pub volume_ray_marching: bool, pub volume_max_steps: i64, pub volume_step_rate: f32,
    pub caustics_reflective: bool, pub caustics_refractive: bool,
    pub filter_glossy: f32, pub use_pixel_jitter: bool,
    pub use_custom_pixel_jitter_sample: bool, pub custom_pixel_jitter_sample: [f32; 2],
    pub seed: i64, pub sample_clamp_direct: f32, pub sample_clamp_indirect: f32,
    pub motion_blur: bool, pub use_light_tree: bool, pub light_sampling_threshold: f32,
    pub sampling_pattern: i64, pub use_adaptive_sampling: bool,
    pub adaptive_threshold: f32, pub adaptive_min_samples: i64,
    pub ao_bounces: i64, pub direct_light_sampling_type: i64,
    pub use_guiding: bool, pub use_surface_guiding: bool, pub use_volume_guiding: bool,
    pub guiding_training_samples: i64, pub deterministic_guiding: bool,
    pub surface_guiding_probability: f32, pub volume_guiding_probability: f32,
    pub use_guiding_direct_light: bool, pub use_guiding_mis_weights: bool,
    pub guiding_distribution_type: i64, pub guiding_directional_sampling_type: i64,
    pub guiding_roughness_threshold: f32,
    pub use_denoise: bool, pub denoiser_type: i64, pub denoise_use_gpu: bool,
    pub denoise_start_sample: i64, pub denoiser_passes: i64,
    pub denoiser_prefilter: i64, pub denoiser_quality: i64,
    pub denoiser_upscale_factor: i64, pub scrambling_distance: f32,
    pub samples: i64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DenoiserType { #[default] None, OpenImageDenoise, Optix, Dlss }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DenoiserInput { #[default] Rgb, RgbAlbedo, RgbAlbedoNormal }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DenoiserUpscaleQuality { #[default] Fast, Balanced, High }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenoiseParams {
    pub use_: bool, pub type_: DenoiserType, pub use_gpu: bool,
    pub start_sample: i64, pub passes: DenoiserInput, pub prefilter: i64,
    pub quality: DenoiserUpscaleQuality, pub upscale_factor: i64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Film {
    pub exposure: f32, pub filter_type: i64, pub filter_width: f32,
    pub display_pass: String, pub show_active_pixels: bool,
    pub mist_start: f32, pub mist_depth: f32, pub mist_falloff: f32,
    pub use_approximate_shadow_catcher: bool,
    pub denoising_pass_follow_reflections: bool,
    pub denoising_pass_use_albedo_roughness_weighting: bool,
    pub passes: Vec<Pass>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pass { pub name: String, pub pass_type: String, pub mode: PassMode,
    pub include_albedo: bool, pub include_denoising: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PassMode { #[default] Noisy, Clean }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderLayerInfo {
    pub name: String, pub use_background_shader: bool, pub use_surfaces: bool,
    pub use_hair: bool, pub use_volumes: bool, pub use_motion_blur: bool,
    pub samples: i32, pub bound_samples: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub integrator: Integrator,
    pub film: Film,
    pub attributes: BTreeMap<String, String>,
    pub light_tree_tagged: bool,
    pub bake_use_seed: bool,
}

pub struct BlenderSync {
    pub scene: Scene,
    pub preview: bool,
    pub background: bool,
    pub use_developer_ui: bool,
    pub has_updates: bool,
    pub frame_last_synced: f32,
    pub view_layer: RenderLayerInfo,
    pub bake_target: Option<String>,
    pub shader_recalc: BTreeSet<String>,
    pub geometry_recalc: BTreeSet<String>,
    pub object_recalc: BTreeSet<String>,
    pub particle_system_recalc: BTreeSet<String>,
    pub world_recalc: bool,
    pub world_id: Option<String>,
    pub images_synced: Vec<String>,
    pub host_data_freed: bool,
    pub viewport_display_pass: String,
    pub viewport_show_active_pixels: bool,
}
impl Default for BlenderSync {
    fn default() -> Self { Self::new(false, false) }
}
impl BlenderSync {
    pub fn new(preview: bool, use_developer_ui: bool) -> Self {
        Self { scene: Scene::default(), preview, background: !preview,
            use_developer_ui, has_updates: true, frame_last_synced: 0.0,
            view_layer: RenderLayerInfo { use_background_shader: true, use_surfaces: true,
                use_hair: true, use_volumes: true, use_motion_blur: true,
                ..Default::default() },
            bake_target: None, shader_recalc: BTreeSet::new(),
            geometry_recalc: BTreeSet::new(), object_recalc: BTreeSet::new(),
            particle_system_recalc: BTreeSet::new(), world_recalc: false,
            world_id: None, images_synced: Vec::new(), host_data_freed: false,
            viewport_display_pass: "combined".into(), viewport_show_active_pixels: false }
    }
    pub fn reset(&mut self) {
        self.shader_recalc.clear(); self.geometry_recalc.clear();
        self.object_recalc.clear(); self.particle_system_recalc.clear();
        self.has_updates = true; self.frame_last_synced = 0.0;
    }
    pub fn tag_update(&mut self) { self.has_updates = true; }
    pub fn set_bake_target(&mut self, object_name: &str) {
        self.bake_target = Some(object_name.to_string());
    }

    /// Route depsgraph recalc flags into the identity maps. Actual sync
    /// happens later in sync_data; this only records what changed.
    pub fn sync_recalc(&mut self, updates: &[IdUpdate], dicing_camera: Option<&str>) -> bool {
        let mut dicing_camera_updated = false;
        for u in updates {
            self.has_updates = true;
            let shading = u.recalc_shading || u.recalc_all;
            match u.id_type.as_str() {
                "MA" | "LA" => {
                    self.shader_recalc.insert(u.name.clone());
                    if u.id_type == "LA" { self.geometry_recalc.insert(u.name.clone()); }
                }
                "OB" => {
                    if u.is_instancer && shading {
                        self.object_recalc.insert(u.name.clone());
                    }
                    if u.can_have_geometry || u.is_light {
                        if u.can_have_geometry {
                            if u.recalc_transform || shading {
                                self.object_recalc.insert(u.name.clone());
                            }
                            if u.recalc_geometry
                                || (u.recalc_transform && u.use_adaptive_subdivision) {
                                self.geometry_recalc.insert(
                                    u.geometry_key.clone().unwrap_or_else(|| u.name.clone()));
                                for g in &u.instance_geometries {
                                    self.geometry_recalc.insert(g.clone());
                                }
                            }
                            if u.recalc_geometry && u.has_particles {
                                self.particle_system_recalc.insert(u.name.clone());
                            }
                        } else {
                            if u.recalc_transform || shading {
                                self.object_recalc.insert(u.name.clone());
                                self.geometry_recalc.insert(u.name.clone());
                            }
                            if u.recalc_geometry {
                                self.geometry_recalc.insert(u.name.clone());
                            }
                        }
                    } else if u.is_camera {
                        self.shader_recalc.insert(u.name.clone());
                    }
                    if dicing_camera == Some(u.name.as_str()) {
                        dicing_camera_updated = true;
                    }
                }
                "ME" | "VO" | "CA" => { self.geometry_recalc.insert(u.name.clone()); }
                "WO" => {
                    if self.world_id.as_deref() == Some(u.name.as_str()) {
                        self.world_recalc = true;
                    }
                    self.shader_recalc.insert(u.name.clone());
                }
                "SCE" => { self.shader_recalc.insert(u.name.clone()); }
                _ => {}
            }
        }
        dicing_camera_updated
    }

    /// Full data sync in dependency order; skipped when nothing changed.
    pub fn sync_data(&mut self, cscene: &Props, view_layer: &RenderLayerInfo,
                     frame: f32, denoise: &DenoiseParams) -> bool {
        if !self.has_updates && (frame - self.frame_last_synced).abs() < f32::EPSILON {
            return false;
        }
        self.sync_view_layer(view_layer);
        self.sync_integrator(cscene, frame, 0.0, denoise, false);
        self.sync_film(cscene, view_layer);
        self.sync_scene_attributes(cscene);
        self.sync_images(cscene);
        self.frame_last_synced = frame;
        self.has_updates = false;
        self.shader_recalc.clear(); self.geometry_recalc.clear();
        self.object_recalc.clear(); self.particle_system_recalc.clear();
        self.world_recalc = false;
        true
    }
    pub fn sync_view_layer(&mut self, view_layer: &RenderLayerInfo) {
        self.view_layer = view_layer.clone();
    }
    pub fn sync_scene_attributes(&mut self, cscene: &Props) {
        self.scene.attributes.clear();
        for (k, v) in &cscene.strings {
            if let Some(name) = k.strip_prefix("scene_attr:") {
                self.scene.attributes.insert(name.to_string(), v.clone());
            }
        }
    }
    pub fn sync_images(&mut self, cscene: &Props) {
        self.images_synced = cscene.strings.iter()
            .filter(|(k, _)| k.starts_with("image:"))
            .map(|(_, v)| v.clone()).collect();
    }
    pub fn free_data_after_sync(&mut self, interface_locked: bool, headless: bool,
                                builtin_images: &[String]) {
        // Host image data can only be freed when the UI is locked or in
        // headless runs, and never for builtin images.
        if interface_locked || headless {
            self.images_synced.retain(|i| builtin_images.contains(i));
            self.host_data_freed = true;
        }
    }

    pub fn sync_integrator(&mut self, cscene: &Props, frame: f32, subframe: f32,
                           denoise: &DenoiseParams, is_vertex_baking: bool) {
        let preview = self.preview;
        let use_motion_blur = self.view_layer.use_motion_blur;
        let it = &mut self.scene.integrator;
        it.min_bounce = cscene.get_int("min_light_bounces");
        it.max_bounce = cscene.get_int("max_bounces");
        it.max_diffuse_bounce = cscene.get_int("diffuse_bounces");
        it.max_glossy_bounce = cscene.get_int("glossy_bounces");
        it.max_transmission_bounce = cscene.get_int("transmission_bounces");
        it.max_volume_bounce = cscene.get_int("volume_bounces");
        it.transparent_min_bounce = cscene.get_int("min_transparent_bounces");
        it.transparent_max_bounce = cscene.get_int("transparent_max_bounces");
        it.volume_ray_marching = cscene.get_boolean("volume_biased");
        it.volume_max_steps = cscene.get_int("volume_max_steps");
        it.volume_step_rate = if preview { cscene.get_float("volume_preview_step_rate") }
                              else { cscene.get_float("volume_step_rate") };
        it.caustics_reflective = cscene.get_boolean("caustics_reflective");
        it.caustics_refractive = cscene.get_boolean("caustics_refractive");
        it.filter_glossy = cscene.get_float("blur_glossy");
        it.use_pixel_jitter = cscene.get_boolean("use_pixel_jitter");
        it.use_custom_pixel_jitter_sample =
            cscene.get_boolean("use_custom_pixel_jitter_sample");
        if it.use_custom_pixel_jitter_sample {
            it.custom_pixel_jitter_sample = [
                cscene.get_float("pixel_jitter_sample_x"),
                cscene.get_float("pixel_jitter_sample_y")];
        }
        let mut seed = cscene.get_int("seed");
        if cscene.get_boolean("use_animated_seed") {
            seed = hash_uint2(frame as i64, seed);
            if subframe != 0.0 {
                seed = seed.wrapping_add(hash_uint2(
                    (subframe * i32::MAX as f32) as i64, cscene.get_int("seed")));
            }
        }
        it.seed = seed;
        it.sample_clamp_direct = cscene.get_float("sample_clamp_direct");
        it.sample_clamp_indirect = cscene.get_float("sample_clamp_indirect");
        it.motion_blur = use_motion_blur;
        let light_tree_was = it.use_light_tree;
        it.use_light_tree = cscene.get_boolean("use_light_tree");
        it.light_sampling_threshold = cscene.get_float("light_sampling_threshold");
        if it.use_light_tree != light_tree_was { self.scene.light_tree_tagged = true; }
        it.sampling_pattern = cscene.get_enum("sampling_pattern", 4, 0);
        self.scene.bake_use_seed = is_vertex_baking;
        let use_adaptive = cscene.get_boolean("use_adaptive_sampling");
        let mut samples;
        if preview {
            samples = cscene.get_int("preview_samples");
            it.use_adaptive_sampling = use_adaptive;
            it.adaptive_threshold = cscene.get_float("preview_adaptive_threshold");
            it.adaptive_min_samples = cscene.get_int("preview_adaptive_min_samples");
        } else {
            samples = cscene.get_int("samples");
            it.use_adaptive_sampling = use_adaptive;
            it.adaptive_threshold = cscene.get_float("adaptive_threshold");
            it.adaptive_min_samples = cscene.get_int("adaptive_min_samples");
        }
        it.ao_bounces = if cscene.get_boolean("use_fast_gi") {
            if preview { cscene.get_int("ao_bounces") }
            else { cscene.get_int("ao_bounces_render") }
        } else { 0 };
        it.direct_light_sampling_type =
            cscene.get_enum("direct_light_sampling_type", 3, 0);
        it.use_guiding = cscene.get_boolean("use_guiding");
        if it.use_guiding {
            it.use_surface_guiding = cscene.get_boolean("use_surface_guiding");
            it.use_volume_guiding = cscene.get_boolean("use_volume_guiding");
            it.guiding_training_samples = cscene.get_int("guiding_training_samples");
            it.deterministic_guiding = cscene.get_boolean("use_deterministic_guiding");
            it.surface_guiding_probability = cscene.get_float("surface_guiding_probability");
            it.volume_guiding_probability = cscene.get_float("volume_guiding_probability");
            it.use_guiding_direct_light = cscene.get_boolean("use_guiding_direct_light");
            it.use_guiding_mis_weights = cscene.get_boolean("use_guiding_mis_weights");
            it.guiding_distribution_type = cscene.get_enum("guiding_distribution_type", 3, 0);
            it.guiding_directional_sampling_type =
                cscene.get_enum("guiding_directional_sampling_type", 3, 0);
            it.guiding_roughness_threshold = cscene.get_float("guiding_roughness_threshold");
        }
        // Denoiser parameters only update while denoising is on, so
        // tweaking them beforehand does not reset the render.
        it.use_denoise = denoise.use_;
        if denoise.use_ {
            it.denoiser_type = denoise.type_ as i64;
            it.denoise_use_gpu = denoise.use_gpu;
            it.denoise_start_sample = denoise.start_sample;
            it.denoiser_passes = denoise.passes as i64;
            it.denoiser_prefilter = denoise.prefilter;
            it.denoiser_quality = denoise.quality as i64;
            it.denoiser_upscale_factor = denoise.upscale_factor;
        }
        it.scrambling_distance = cscene.get_float("scrambling_distance");
        if cscene.get_boolean("auto_scrambling_distance") {
            if samples == 0 { samples = 4096; } // infinite viewport render
            if it.use_adaptive_sampling && it.adaptive_min_samples > 0 {
                samples = samples.min(it.adaptive_min_samples);
            }
            it.scrambling_distance = auto_scrambling_distance(samples);
        }
        it.samples = samples;
    }

    pub fn sync_film(&mut self, cscene: &Props, _view_layer: &RenderLayerInfo) {
        let film = &mut self.scene.film;
        if self.preview {
            film.display_pass = self.viewport_display_pass.clone();
            film.show_active_pixels = self.viewport_show_active_pixels;
        }
        film.exposure = cscene.get_float("film_exposure");
        film.filter_type = cscene.get_enum("pixel_filter_type", 3, 2);
        film.filter_width = if film.filter_type == 0 { 1.0 }
                            else { cscene.get_float("filter_width") };
        film.mist_start = cscene.get_float("mist_start");
        film.mist_depth = cscene.get_float("mist_depth");
        film.mist_falloff = match cscene.get_int("mist_falloff_type") {
            0 => 2.0, 1 => 1.0, _ => 0.5 };
        film.use_approximate_shadow_catcher = if self.preview { true }
            else { !cscene.get_boolean("use_pass_shadow_catcher") };
        film.denoising_pass_follow_reflections =
            cscene.get_boolean("denoising_pass_follow_reflections");
        film.denoising_pass_use_albedo_roughness_weighting =
            cscene.get_boolean("denoising_pass_use_albedo_roughness_weighting");
    }
    /// Build the film pass list from requested host passes plus AOVs.
    pub fn sync_render_passes(&mut self, requested: &[String], aovs: &[String],
                              use_denoising_passes: bool) {
        let mut passes = Vec::new();
        for name in requested {
            if let Some((pass_type, mode)) = get_known_pass_type(name) {
                passes.push(pass_add(name, &pass_type, mode, use_denoising_passes));
            }
        }
        for aov in aovs {
            passes.push(Pass { name: aov.clone(), pass_type: "aov".into(),
                               ..Default::default() });
        }
        if passes.iter().all(|p| p.pass_type != "combined") {
            passes.insert(0, pass_add("Combined", "combined", PassMode::Noisy,
                                      use_denoising_passes));
        }
        self.scene.film.passes = passes;
    }
}
fn auto_scrambling_distance(samples: i64) -> f32 {
    if samples <= 1 { 1.0 } else { (1.0 / (samples as f32).sqrt()).clamp(0.0, 1.0) }
}
#[derive(Clone, Debug, Default)]
pub struct IdUpdate {
    pub name: String, pub id_type: String,
    pub recalc_shading: bool, pub recalc_geometry: bool,
    pub recalc_transform: bool, pub recalc_all: bool,
    pub can_have_geometry: bool, pub is_light: bool, pub is_camera: bool,
    pub is_instancer: bool, pub use_adaptive_subdivision: bool,
    pub has_particles: bool, pub geometry_key: Option<String>,
    pub instance_geometries: Vec<String>,
}
/// Known host pass name to (type, noisy?) mapping.
pub fn get_known_pass_type(name: &str) -> Option<(String, PassMode)> {
    let (ty, noisy) = match name {
        "Combined" => ("combined", true), "Depth" => ("depth", false),
        "Normal" => ("normal", false), "Vector" => ("motion", false),
        "UV" => ("uv", false), "Object Index" => ("object_index", false),
        "Material Index" => ("material_index", false),
        "Diffuse Color" => ("diffuse_color", false),
        "Diffuse Direct" => ("diffuse_direct", true),
        "Diffuse Indirect" => ("diffuse_indirect", true),
        "Glossy Color" => ("glossy_color", false),
        "Glossy Direct" => ("glossy_direct", true),
        "Glossy Indirect" => ("glossy_indirect", true),
        "Transmission Color" => ("transmission_color", false),
        "Transmission Direct" => ("transmission_direct", true),
        "Transmission Indirect" => ("transmission_indirect", true),
        "Emission" => ("emission", false), "Environment" => ("environment", false),
        "Shadow" => ("shadow", true), "AO" => ("ao", true),
        "Shadow Catcher" => ("shadow_catcher", true),
        "Denoising Normal" => ("denoising_normal", false),
        "Denoising Albedo" => ("denoising_albedo", false),
        "Denoising Depth" => ("denoising_depth", false),
        "Sample Count" => ("sample_count", false),
        "Cryptomatte Object" => ("cryptomatte_object", false),
        "Cryptomatte Material" => ("cryptomatte_material", false),
        "Cryptomatte Asset" => ("cryptomatte_asset", false),
        _ => return None,
    };
    Some((ty.to_string(), if noisy { PassMode::Noisy } else { PassMode::Clean }))
}
pub fn pass_add(name: &str, pass_type: &str, mode: PassMode,
                use_denoising_passes: bool) -> Pass {
    Pass { name: name.into(), pass_type: pass_type.into(), mode,
           include_albedo: mode == PassMode::Noisy,
           include_denoising: use_denoising_passes && mode == PassMode::Noisy }
}
pub fn engine_render_get(engine_has_render: bool) -> bool { engine_has_render }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneParams {
    pub shading_system: String, pub bvh_type: String,
    pub use_bvh_spatial_split: bool, pub use_bvh_compact_structure: bool,
    pub use_bvh_unaligned_nodes: bool, pub num_bvh_time_steps: i64,
    pub hair_subdivisions: i64, pub hair_shape: i64,
    pub texture_resolution: f32, pub texture_limit: i64,
    pub background: bool, pub use_texture_cache: bool,
    pub auto_texture_cache: bool, pub texture_cache_path: String,
}
pub fn get_scene_params(cscene: &Props, background: bool, use_developer_ui: bool,
                        use_osl: bool, texture_cache_path: &str) -> SceneParams {
    let mut p = SceneParams {
        shading_system: if use_osl { "OSL".into() } else { "SVM".into() },
        bvh_type: if background
            || (use_developer_ui && cscene.get_int("debug_bvh_type") != 0) {
            "STATIC".into() } else { "DYNAMIC".into() },
        use_bvh_spatial_split: cscene.get_boolean("debug_use_spatial_splits"),
        use_bvh_compact_structure: cscene.get_boolean("debug_use_compact_bvh"),
        use_bvh_unaligned_nodes: cscene.get_boolean("debug_use_hair_bvh"),
        num_bvh_time_steps: cscene.get_int("debug_bvh_time_steps"),
        hair_subdivisions: cscene.get_int("subdivisions"),
        hair_shape: cscene.get_enum("hair_shape", 2, 0),
        background,
        use_texture_cache: cscene.get_boolean("use_texture_cache"),
        auto_texture_cache: cscene.get_boolean("texture_cache_auto_generate"),
        texture_cache_path: texture_cache_path.to_string(),
        ..Default::default()
    };
    if cscene.get_boolean("use_simplify") {
        let (res, limit) = if background {
            (cscene.get_float("texture_resolution_render"),
             cscene.get_int("texture_limit_render"))
        } else {
            (cscene.get_float("texture_resolution"), cscene.get_int("texture_limit"))
        };
        p.texture_resolution = if res < 1.0 { res } else { 1.0 };
        p.texture_limit = if limit > 0 { 1i64 << (limit + 6) } else { 0 };
    } else {
        p.texture_resolution = 1.0;
        p.texture_limit = 0;
    }
    p
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionParams {
    pub temp_dir: String, pub headless: bool, pub background: bool,
    pub threads: i64, pub device: String, pub denoise_device: String,
    pub samples: i64, pub use_sample_subset: bool,
    pub sample_subset_offset: i64, pub sample_subset_length: i64,
    pub pixel_size: i64, pub shading_system: String, pub time_limit: f64,
    pub use_profiling: bool, pub use_auto_tile: bool, pub tile_size: i64,
}
pub fn get_session_params(cscene: &Props, background: bool, pixelsize: f32,
                          headless: bool, device: &str, denoise_device: &str,
                          threads: i64, temp_dir: &str) -> SessionParams {
    let mut p = SessionParams { temp_dir: temp_dir.into(), headless, background,
        threads, device: device.into(), denoise_device: denoise_device.into(),
        shading_system: if cscene.get_boolean("shading_system_osl") { "OSL".into() }
                        else { "SVM".into() },
        ..Default::default() };
    if background {
        p.samples = cscene.get_int("samples");
        p.use_sample_subset = cscene.get_boolean("use_sample_subset");
        p.sample_subset_offset = cscene.get_int("sample_subset_offset");
        p.sample_subset_length = cscene.get_int("sample_subset_length");
        p.pixel_size = 1;
        p.time_limit = cscene.get_float("time_limit") as f64;
        p.use_auto_tile = true;
        p.tile_size = cscene.get_int("tile_size").max(8);
    } else {
        p.samples = cscene.get_int("preview_samples");
        if p.samples == 0 { p.samples = i32::MAX as i64; } // render infinitely
        p.pixel_size = if pixelsize > 1.5 { 2 }
                       else { cscene.get_int("preview_pixel_size").max(1) };
        p.time_limit = 0.0;
        p.use_auto_tile = false;
    }
    p.use_profiling = cscene.get_boolean("use_profiling")
        && cscene.get_boolean("device_has_profiling");
    p
}
#[derive(Clone, Copy, Debug, Default)]
pub struct DenoiseDeviceInfo { pub has_oidn: bool, pub has_optix: bool,
    pub has_dlss: bool, pub is_gpu: bool }
pub fn get_denoise_params(cscene: &Props, background: bool,
                          device: DenoiseDeviceInfo) -> DenoiseParams {
    let mut d = DenoiseParams::default();
    if background {
        d.use_ = cscene.get_boolean("use_denoising");
        d.type_ = match cscene.get_enum("denoiser", 4, 0) {
            1 => DenoiserType::OpenImageDenoise, 2 => DenoiserType::Optix,
            3 => DenoiserType::Dlss, _ => DenoiserType::None };
        d.start_sample = cscene.get_int("denoising_start_sample");
        d.passes = match cscene.get_enum("denoising_input_passes", 3, 2) {
            0 => DenoiserInput::Rgb, 1 => DenoiserInput::RgbAlbedo,
            _ => DenoiserInput::RgbAlbedoNormal };
        d.prefilter = cscene.get_enum("denoising_prefilter", 3, 0);
    } else {
        d.use_ = cscene.get_boolean("use_preview_denoising");
        d.type_ = match cscene.get_enum("preview_denoiser", 4, 0) {
            1 => DenoiserType::OpenImageDenoise, 2 => DenoiserType::Optix,
            3 => DenoiserType::Dlss, _ => DenoiserType::None };
        d.start_sample = cscene.get_int("preview_denoising_start_sample");
        d.passes = DenoiserInput::RgbAlbedoNormal;
    }
    if d.type_ == DenoiserType::None && d.use_ {
        // Automatic: fastest denoiser the device supports.
        d.type_ = if device.has_optix { DenoiserType::Optix }
                  else if device.has_oidn { DenoiserType::OpenImageDenoise }
                  else if device.has_dlss { DenoiserType::Dlss }
                  else { DenoiserType::None };
    }
    let supported = match d.type_ {
        DenoiserType::OpenImageDenoise => device.has_oidn,
        DenoiserType::Optix => device.has_optix,
        DenoiserType::Dlss => device.has_dlss,
        DenoiserType::None => false,
    };
    if !supported { d.use_ = false; }
    d.use_gpu = device.is_gpu && d.type_ != DenoiserType::OpenImageDenoise;
    d.quality = match cscene.get_enum("denoising_quality", 3, 1) {
        0 => DenoiserUpscaleQuality::Fast, 2 => DenoiserUpscaleQuality::High,
        _ => DenoiserUpscaleQuality::Balanced };
    d.upscale_factor = cscene.get_int("denoising_upscale_factor").max(1);
    d
}
#[cfg(test)]
mod tests {
    use super::*;
    fn props() -> Props {
        let mut p = Props::default();
        p.ints.insert("samples".into(), 128);
        p.ints.insert("preview_samples".into(), 0);
        p.ints.insert("max_bounces".into(), 12);
        p.ints.insert("seed".into(), 42);
        p.bools.insert("use_light_tree".into(), true);
        p.bools.insert("use_denoising".into(), true);
        p
    }
    #[test] fn recalc_routing() {
        let mut s = BlenderSync::new(false, false);
        s.world_id = Some("World".into());
        let updates = vec![
            IdUpdate { name: "Mat".into(), id_type: "MA".into(), ..Default::default() },
            IdUpdate { name: "Cube".into(), id_type: "OB".into(), can_have_geometry: true,
                       recalc_geometry: true, has_particles: true,
                       instance_geometries: vec!["CubeInst".into()], ..Default::default() },
            IdUpdate { name: "World".into(), id_type: "WO".into(), ..Default::default() },
        ];
        s.sync_recalc(&updates, Some("Cube"));
        assert!(s.shader_recalc.contains("Mat") && s.world_recalc);
        assert!(s.geometry_recalc.contains("Cube")
            && s.geometry_recalc.contains("CubeInst"));
        assert!(s.particle_system_recalc.contains("Cube"));
    }
    #[test] fn integrator_and_session_params() {
        let p = props();
        let mut s = BlenderSync::new(false, false);
        let denoise = get_denoise_params(&p, true,
            DenoiseDeviceInfo { has_oidn: true, ..Default::default() });
        assert!(denoise.use_ && denoise.type_ == DenoiserType::OpenImageDenoise);
        assert!(s.sync_data(&p, &RenderLayerInfo::default(), 1.0, &denoise));
        assert_eq!(s.scene.integrator.max_bounce, 12);
        assert!(s.scene.integrator.use_denoise && s.scene.light_tree_tagged);
        assert!(!s.sync_data(&p, &RenderLayerInfo::default(), 1.0, &denoise));
        let session = get_session_params(&p, false, 1.0, false, "CPU", "CPU", 4, "/tmp");
        assert_eq!(session.samples, i32::MAX as i64);
        let scene = get_scene_params(&p, true, false, false, "/cache");
        assert_eq!(scene.bvh_type, "STATIC");
    }
    #[test] fn passes_include_combined() {
        let mut s = BlenderSync::new(false, false);
        s.sync_render_passes(&["Depth".into(), "Diffuse Direct".into(), "Bogus".into()],
                             &["MyAOV".into()], true);
        let types: Vec<&str> = s.scene.film.passes.iter()
            .map(|p| p.pass_type.as_str()).collect();
        assert_eq!(types, vec!["combined", "depth", "diffuse_direct", "aov"]);
        assert!(s.scene.film.passes[2].include_denoising);
    }
}
