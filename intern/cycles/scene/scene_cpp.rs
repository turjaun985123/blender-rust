//! Rust mirror of upstream `intern/cycles/scene/scene.cpp`.
//!
//! Scene construction/teardown order, device-update stage ordering,
//! motion/global-attribute/need-update queries, kernel-feature
//! gathering, closure/volume-stack sizing, shadow-catcher/volume/MIS
//! queries and create/delete node routing over stand-in records.
//! Manager/device work is returned as ordered stage plans.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/scene.cpp";
pub const ORIGINAL_LINES: u32 = 1195;
pub const STATUS: &str = "written-partial";
// Omissions: real manager/device/kernel loading (stage plans and
// feature computation only), BVH limit negotiation side effects
// (reported as a flag), guarded-allocator statistics, mutex handling
// around kernel loading (state flag modelled).

use std::collections::BTreeSet;

pub const MAX_CLOSURE: i32 = 64;
pub const MAX_VOLUME_STACK_SIZE: i32 = 32;

pub mod feature {
    pub const NODE_BSDF: u64 = 1 << 0;
    pub const NODE_EMISSION: u64 = 1 << 1;
    pub const NODE_VOLUME: u64 = 1 << 2;
    pub const NODE_BUMP: u64 = 1 << 3;
    pub const NODE_VORONOI_EXTRA: u64 = 1 << 5;
    pub const NODE_RAYTRACE: u64 = 1 << 6;
    pub const NODE_PORTAL: u64 = 1 << 10;
    pub const PATH_TRACING: u64 = 1 << 11;
    pub const POINTCLOUD: u64 = 1 << 12;
    pub const HAIR_RIBBON: u64 = 1 << 13;
    pub const HAIR_THICK: u64 = 1 << 14;
    pub const HAIR: u64 = HAIR_RIBBON | HAIR_THICK;
    pub const OBJECT_MOTION: u64 = 1 << 15;
    pub const BAKING: u64 = 1 << 16;
    pub const SUBSURFACE: u64 = 1 << 17;
    pub const VOLUME: u64 = 1 << 18;
    pub const TRANSPARENT: u64 = 1 << 19;
    pub const SHADOW_CATCHER: u64 = 1 << 20;
    pub const MNEE: u64 = 1 << 24;
    pub const PATH_GUIDING: u64 = 1 << 25;
    pub const LIGHT_LINKING: u64 = 1 << 28;
    pub const SHADOW_LINKING: u64 = 1 << 29;
    pub const DENOISING: u64 = 1 << 30;
    pub const GSPLATS: u64 = 1 << 32;
}

/// Feature log lines in upstream order: (label, bit).
pub const FEATURE_LOG: &[(&str, u64)] = &[
    ("Use BSDF", feature::NODE_BSDF),
    ("Use Emission", feature::NODE_EMISSION),
    ("Use Volume", feature::NODE_VOLUME),
    ("Use Bump", feature::NODE_BUMP),
    ("Use Voronoi", feature::NODE_VORONOI_EXTRA),
    ("Use Shader Raytrace", feature::NODE_RAYTRACE),
    ("Use MNEE", feature::MNEE),
    ("Use Transparent", feature::TRANSPARENT),
    ("Use Denoising", feature::DENOISING),
    ("Use Path Tracing", feature::PATH_TRACING),
    ("Use Hair", feature::HAIR),
    ("Use Pointclouds", feature::POINTCLOUD),
    ("Use Object Motion", feature::OBJECT_MOTION),
    ("Use Baking", feature::BAKING),
    ("Use Subsurface", feature::SUBSURFACE),
    ("Use Volume", feature::VOLUME),
    ("Use Shadow Catcher", feature::SHADOW_CATCHER),
    ("Use Portal Node", feature::NODE_PORTAL),
    ("Use Light Linking", feature::LIGHT_LINKING),
    ("Use Shadow Linking", feature::SHADOW_LINKING),
    ("Use Gaussian Splats", feature::GSPLATS),
];
pub fn log_kernel_features(features: u64) -> Vec<String> {
    let mut lines = vec!["Requested features:".to_string()];
    for (label, bit) in FEATURE_LOG {
        lines.push(format!("{} {}", label, features & bit != 0));
    }
    lines
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MotionType { None = 0, Pass = 1, Blur = 2, PassInteractive = 3 }
impl Default for MotionType { fn default() -> Self { Self::None } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShadingSystem { Osl = 0, Svm = 1 }

#[derive(Clone, Debug, PartialEq)]
pub struct SceneParams {
    pub shadingsystem: ShadingSystem,
    pub background: bool,
    pub hair_subdivisions: i32,
}
impl Default for SceneParams {
    fn default() -> Self {
        Self { shadingsystem: ShadingSystem::Svm, background: true,
               hair_subdivisions: 3 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectFacts {
    pub is_caustics_caster: bool,
    pub is_caustics_receiver: bool,
    pub use_motion: bool,
    pub geom_use_motion_blur: bool,
    pub is_shadow_catcher: bool,
    pub geom_is_light: bool,
    pub geom_is_hair: bool,
    pub hair_is_ribbon: bool,
    pub hair_num_segments: usize,
    pub geom_is_pointcloud: bool,
    pub pointcloud_is_gsplat: bool,
    pub pointcloud_num_points: usize,
    pub geom_is_mesh: bool,
    pub mesh_num_triangles: usize,
    pub light_use_caustics: bool,
    pub has_light_linking: bool,
    pub has_shadow_linking: bool,
    pub geom_has_volume: bool,
    pub intersects_volume: bool,
    pub light_is_enabled: bool,
    pub light_use_mis: bool,
    pub light_is_traceable: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderFacts {
    pub reference_count: usize,
    pub num_closures: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub cancelled: bool,
    pub status: Vec<String>,
    pub error: String,
}
impl Progress {
    pub fn set_status(&mut self, s: &str) { self.status.push(s.to_string()); }
    pub fn set_error(&mut self, s: &str) { self.error = s.to_string(); }
}

/// Device-update stage order (status strings where upstream sets them).
pub const DEVICE_UPDATE_STAGES: &[&str] = &[
    "film:update_lightgroups", "osl:device_update_pre",
    "shader:device_update_pre", "film:update_passes",
    "scene:update_kernel_features", "scene:load_kernels",
    "shader:device_update_post", "osl:device_update_post",
    "procedural:update", "Updating Background",
    "Updating Scene Attribute", "Updating Camera",
    "geometry:device_update_preprocess", "Updating Objects",
    "Updating Particle Systems", "Updating Meshes",
    "Updating Objects Flags", "Updating Primitive Offsets",
    "Updating Images", "Updating Volume", "Updating Camera Volume",
    "Updating Lookup Tables", "Updating Lights", "Updating Integrator",
    "Updating Film", "Updating Lookup Tables", "Updating Baking",
    "Updating Device", "device:optimize_for_scene",
    "interactive_motion_swap",
];
/// Free-memory order (dependency-driven upstream).
pub const FREE_MEMORY_ORDER: &[&str] = &[
    "bvh", "procedurals", "objects", "geometry", "particle_systems",
    "passes", "camera:device_free", "film:device_free",
    "background:device_free", "integrator:device_free",
    "scene_attribute:device_free", "shaders",
    "object_manager:device_free", "geometry_manager:device_free",
    "shader_manager:device_free", "osl_manager:device_free",
    "light_manager:device_free", "particle_system_manager:device_free",
    "bake_manager:device_free", "volume_manager:device_free",
    "image_manager:device_free", "lookup_tables:device_free",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub name: String,
    pub params: SceneParams,
    pub has_device: bool,
    pub device_has_osl: bool,
    pub device_has_mnee: bool,
    pub shader_manager_use_osl: bool,
    // Node counts / presence.
    pub cameras: usize,
    pub films: usize,
    pub backgrounds: usize,
    pub integrators: usize,
    pub scene_attributes: usize,
    pub shaders: Vec<ShaderFacts>,
    pub passes: Vec<i32>,
    pub objects: Vec<ObjectFacts>,
    pub geometry_count: usize,
    pub particle_systems: usize,
    pub procedurals: usize,
    pub default_shaders: Vec<&'static str>,
    pub film_default_passes_added: bool,
    // Modified / need-update inputs.
    pub background_modified: bool,
    pub image_need_update: bool,
    pub object_need_update: bool,
    pub geometry_need_update: bool,
    pub light_need_update: bool,
    pub lookup_tables_need_update: bool,
    pub integrator_modified: bool,
    pub shader_need_update: bool,
    pub particle_need_update: bool,
    pub bake_need_update: bool,
    pub film_modified: bool,
    pub procedural_need_update: bool,
    pub scene_attribute_modified: bool,
    pub camera_modified: bool,
    // Integrator/camera facts.
    pub motion_blur: bool,
    pub use_denoise: bool,
    pub denoiser_passes: u32,
    pub camera_shuttertime: f32,
    pub use_pixel_jitter: bool,
    pub pixel_jitter_modified: bool,
    pub guiding_use: bool,
    pub baking: bool,
    pub film_kernel_features: u64,
    pub integrator_kernel_features: u64,
    pub camera_kernel_features: u64,
    pub shader_kernel_features: u64,
    // State.
    pub kernels_loaded: bool,
    pub loaded_kernel_features: u64,
    pub kernel_features: u64,
    pub max_closures: u32,
    pub max_shaders: usize,
    pub use_caustics: bool,
    pub volume_stack_size: i32,
    pub scene_updated_while_loading_kernels: bool,
    pub has_update_stats: bool,
    pub has_shadow_catcher: bool,
    pub shadow_catcher_modified: bool,
    pub use_volumes: bool,
    pub has_volume_modified: bool,
    pub max_closure_global: i32,
    pub global_attributes: Vec<i32>,
    pub shader_global_attributes: Vec<i32>,
    pub warnings: Vec<String>,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            name: "Scene".to_string(), params: SceneParams::default(),
            has_device: false, device_has_osl: false, device_has_mnee: false,
            shader_manager_use_osl: false, cameras: 0, films: 0,
            backgrounds: 0, integrators: 0, scene_attributes: 0,
            shaders: Vec::new(), passes: Vec::new(), objects: Vec::new(),
            geometry_count: 0, particle_systems: 0, procedurals: 0,
            default_shaders: Vec::new(), film_default_passes_added: false,
            background_modified: false, image_need_update: false,
            object_need_update: false, geometry_need_update: false,
            light_need_update: false, lookup_tables_need_update: false,
            integrator_modified: false, shader_need_update: false,
            particle_need_update: false, bake_need_update: false,
            film_modified: false, procedural_need_update: false,
            scene_attribute_modified: false, camera_modified: false,
            motion_blur: false, use_denoise: false, denoiser_passes: 0,
            camera_shuttertime: 0.5, use_pixel_jitter: false,
            pixel_jitter_modified: false, guiding_use: false, baking: false,
            film_kernel_features: 0, integrator_kernel_features: 0,
            camera_kernel_features: 0, shader_kernel_features: 0,
            kernels_loaded: false, loaded_kernel_features: 0,
            kernel_features: 0, max_closures: 0, max_shaders: 0,
            use_caustics: false, volume_stack_size: 0,
            scene_updated_while_loading_kernels: false,
            has_update_stats: false, has_shadow_catcher: false,
            shadow_catcher_modified: true, use_volumes: false,
            has_volume_modified: true, max_closure_global: 1,
            global_attributes: Vec::new(), shader_global_attributes: Vec::new(),
            warnings: Vec::new(),
        }
    }
}

// Pass type ids used here (kernel/types.h).
pub const PASS_MOTION: i32 = 39;
pub const PASS_UV: i32 = 36;
pub const PASS_DENOISING_BACKWARD_MOTION: i32 = 69;
pub const PASS_DENOISING_SPECULAR_MOTION: i32 = 70;
// Attribute standard ids used here.
pub const ATTR_STD_NONE: i32 = 0;
pub const ATTR_STD_UV: i32 = 5;
pub const ATTR_STD_VOLUME_VELOCITY: i32 = 28;
pub const ATTR_STD_VOLUME_VELOCITY_X: i32 = 29;
pub const ATTR_STD_VOLUME_VELOCITY_Y: i32 = 30;
pub const ATTR_STD_VOLUME_VELOCITY_Z: i32 = 31;
pub const ATTR_STD_NUM: i32 = 40;
// Denoiser pass mask bits are integrator-defined; names kept symbolic.
pub const DENOISER_PASS_BACKWARD_MOTION: u32 = 1 << 0;
pub const DENOISER_PASS_SPECULAR_MOTION: u32 = 1 << 1;

impl Scene {
    /// Construction: managers first, then camera/dicing camera, lookup
    /// tables, film, background, integrator, scene attributes, defaults.
    pub fn new(params: SceneParams, has_device: bool,
               device_has_osl: bool) -> Self {
        let mut scene = Self {
            params, has_device, device_has_osl, ..Default::default()
        };
        scene.shader_manager_use_osl = device_has_osl
            && scene.params.shadingsystem == ShadingSystem::Osl;
        scene.cameras = 2;
        scene.films = 1;
        scene.backgrounds = 1;
        scene.integrators = 1;
        scene.scene_attributes = 1;
        scene.film_default_passes_added = true;
        scene.default_shaders = vec![
            "default_surface", "default_volume", "default_light",
            "default_background", "default_empty", "default_gsplat",
        ];
        scene.shaders = vec![ShaderFacts::default(); 6];
        scene
    }

    pub fn free_memory(&mut self, final_: bool) -> Vec<&'static str> {
        self.procedurals = 0;
        self.objects.clear();
        self.geometry_count = 0;
        self.particle_systems = 0;
        self.passes.clear();
        if final_ {
            self.cameras = 0;
            self.integrators = 0;
            self.scene_attributes = 0;
            self.films = 0;
            self.backgrounds = 0;
        }
        self.shaders.clear();
        FREE_MEMORY_ORDER.to_vec()
    }
    pub fn device_free(&mut self) -> Vec<&'static str> {
        self.free_memory(false)
    }

    pub fn need_motion(&self) -> MotionType {
        if self.motion_blur { return MotionType::Blur; }
        let denoiser_motion = self.use_denoise
            && self.denoiser_passes
                & (DENOISER_PASS_BACKWARD_MOTION
                    | DENOISER_PASS_SPECULAR_MOTION) != 0;
        if denoiser_motion
            || self.passes.contains(&PASS_MOTION)
            || self.passes.contains(&PASS_DENOISING_BACKWARD_MOTION)
            || self.passes.contains(&PASS_DENOISING_SPECULAR_MOTION) {
            if self.params.background {
                MotionType::Pass
            } else {
                MotionType::PassInteractive
            }
        } else {
            MotionType::None
        }
    }
    pub fn motion_shutter_time(&self) -> f32 {
        match self.need_motion() {
            MotionType::Pass | MotionType::PassInteractive => 2.0,
            _ => self.camera_shuttertime,
        }
    }
    pub fn need_global_attribute(&self, std: i32) -> bool {
        if std == ATTR_STD_UV {
            return self.passes.contains(&PASS_UV);
        }
        if matches!(std, ATTR_STD_VOLUME_VELOCITY | ATTR_STD_VOLUME_VELOCITY_X
            | ATTR_STD_VOLUME_VELOCITY_Y | ATTR_STD_VOLUME_VELOCITY_Z) {
            return self.need_motion() != MotionType::None;
        }
        false
    }
    pub fn need_global_attributes(&mut self) -> Vec<i32> {
        let mut out = Vec::new();
        for std in ATTR_STD_NONE..ATTR_STD_NUM {
            if self.need_global_attribute(std) && !out.contains(&std) {
                out.push(std);
            }
        }
        for std in &self.shader_global_attributes {
            if !out.contains(std) { out.push(*std); }
        }
        self.global_attributes = out.clone();
        out
    }
    pub fn need_data_update(&self) -> bool {
        self.background_modified || self.image_need_update
            || self.object_need_update || self.geometry_need_update
            || self.light_need_update || self.lookup_tables_need_update
            || self.integrator_modified || self.shader_need_update
            || self.particle_need_update || self.bake_need_update
            || self.film_modified || self.procedural_need_update
            || self.scene_attribute_modified
    }
    pub fn need_reset(&self, check_camera: bool) -> bool {
        self.need_data_update() || (check_camera && self.camera_modified)
    }
    pub fn need_update(&self) -> bool {
        self.need_reset(true) || self.film_modified
    }

    /// Reset tags everything; returns the tag list in upstream order.
    pub fn reset(&mut self) -> Vec<&'static str> {
        self.default_shaders = vec![
            "default_surface", "default_volume", "default_light",
            "default_background", "default_empty", "default_gsplat",
        ];
        self.camera_modified = true;
        self.film_modified = true;
        self.background_modified = true;
        vec![
            "osl:reset", "shader:add_default", "camera:tag_modified",
            "dicing_camera:tag_modified", "film:tag_modified",
            "background:tag_modified", "background:tag_update",
            "integrator:UPDATE_ALL", "scene_attribute:UPDATE_ALL",
            "object_manager:UPDATE_ALL", "geometry_manager:UPDATE_ALL",
            "light_manager:UPDATE_ALL", "particle_system_manager:tag_update",
            "procedural_manager:tag_update",
        ]
    }

    pub fn collect_statistics(&self) -> Vec<&'static str> {
        vec!["geometry_manager:collect_statistics",
             "image_manager:collect_statistics"]
    }
    pub fn enable_update_stats(&mut self) { self.has_update_stats = true; }

    /// Kernel-feature gathering; returns (features, bvh_limits_changed
    /// is reported by caller-supplied predicate result passed in).
    pub fn update_kernel_features(&mut self, bvh_limits_changed: bool) {
        if !self.need_update() { return; }
        let mut features = self.shader_kernel_features;
        let use_motion = self.need_motion() == MotionType::Blur;
        features |= feature::PATH_TRACING;
        let mut kernel_max_prim_count = 0usize;
        let mut has_caustics_receiver = false;
        let mut has_caustics_caster = false;
        let mut has_caustics_light = false;
        for object in &self.objects {
            if object.is_caustics_caster {
                has_caustics_caster = true;
            } else if object.is_caustics_receiver {
                has_caustics_receiver = true;
            }
            if use_motion
                && (object.use_motion || object.geom_use_motion_blur) {
                features |= feature::OBJECT_MOTION;
            }
            if object.is_shadow_catcher && !object.geom_is_light {
                features |= feature::SHADOW_CATCHER;
            }
            if object.geom_is_hair {
                features |= if object.hair_is_ribbon {
                    feature::HAIR_RIBBON
                } else {
                    feature::HAIR_THICK
                };
                kernel_max_prim_count =
                    kernel_max_prim_count.max(object.hair_num_segments);
            } else if object.geom_is_pointcloud {
                features |= feature::POINTCLOUD;
                if object.pointcloud_is_gsplat {
                    features |= feature::GSPLATS;
                }
                kernel_max_prim_count =
                    kernel_max_prim_count.max(object.pointcloud_num_points);
            } else if object.geom_is_mesh {
                kernel_max_prim_count =
                    kernel_max_prim_count.max(object.mesh_num_triangles);
            } else if object.geom_is_light && object.light_use_caustics {
                has_caustics_light = true;
            }
            if object.has_light_linking {
                features |= feature::LIGHT_LINKING;
            }
            if object.has_shadow_linking {
                features |= feature::SHADOW_LINKING;
            }
        }
        self.use_caustics = false;
        if self.device_has_mnee && has_caustics_caster
            && has_caustics_receiver && has_caustics_light {
            self.use_caustics = true;
            features |= feature::MNEE;
        }
        if self.guiding_use { features |= feature::PATH_GUIDING; }
        if self.baking { features |= feature::BAKING; }
        features |= self.film_kernel_features;
        features |= self.integrator_kernel_features;
        features |= self.camera_kernel_features;
        self.kernel_features = features;
        self.max_closures = if self.params.background {
            self.get_max_closure_count() as u32
        } else {
            MAX_CLOSURE as u32
        };
        self.max_shaders = self.shaders.len();
        if bvh_limits_changed {
            self.kernels_loaded = false;
        }
        let _ = kernel_max_prim_count;
    }

    pub fn load_kernels(&mut self, progress: &mut Progress,
                        device_ok: bool, device_error: &str) -> bool {
        progress.set_status(
            "Loading render kernels (may take a few minutes the first time)");
        if !device_ok {
            let message = if device_error.is_empty() {
                "Failed loading render kernel, see console for errors"
            } else {
                device_error
            };
            progress.set_error(message);
            progress.set_status(message);
            return false;
        }
        self.kernels_loaded = true;
        self.loaded_kernel_features = self.kernel_features;
        true
    }

    /// Device update as an ordered stage plan; stops early on cancel
    /// or device error at the same checkpoints as upstream.
    pub fn device_update(&mut self, progress: &mut Progress,
                         device_error: bool) -> Vec<&'static str> {
        let mut stages = Vec::new();
        // First loop: shaders, passes, features, kernel load; repeats
        // while the scene changed during kernel loading.
        loop {
            stages.push("film:update_lightgroups");
            progress.set_status("Updating Shaders");
            stages.push("osl:device_update_pre");
            stages.push("shader:device_update_pre");
            if progress.cancelled || device_error { return stages; }
            stages.push("film:update_passes");
            stages.push("scene:update_kernel_features");
            self.scene_updated_while_loading_kernels = false;
            if !self.kernels_loaded
                || self.loaded_kernel_features != self.kernel_features {
                stages.push("scene:load_kernels");
                self.kernels_loaded = true;
                self.loaded_kernel_features = self.kernel_features;
            }
            if progress.cancelled || device_error { return stages; }
            if !self.scene_updated_while_loading_kernels { break; }
        }
        for stage in DEVICE_UPDATE_STAGES.iter().skip(6) {
            if progress.cancelled || device_error { return stages; }
            if stage.starts_with("Updating") {
                progress.set_status(stage);
            }
            stages.push(stage);
        }
        self.volume_stack_size = self.get_volume_stack_size();
        stages
    }

    pub fn update(&mut self, progress: &mut Progress) -> bool {
        if !self.need_update() { return false; }
        progress.set_status("Updating Scene");
        self.device_update(progress, false);
        true
    }
    /// Returns true when device data was rewritten.
    pub fn update_camera_resolution(&mut self, screen_size_changed: bool)
        -> bool {
        let mut update_data = false;
        if screen_size_changed {
            update_data = true;
        }
        if self.use_pixel_jitter {
            self.pixel_jitter_modified = true;
            update_data = true;
        }
        update_data
    }

    pub fn get_max_closure_count(&mut self) -> i32 {
        if self.shader_manager_use_osl {
            return MAX_CLOSURE;
        }
        let mut max_closures = 0;
        for shader in &self.shaders {
            if shader.reference_count > 0 {
                max_closures = max_closures.max(shader.num_closures);
            }
        }
        self.max_closure_global = self.max_closure_global.max(max_closures);
        if self.max_closure_global > MAX_CLOSURE {
            self.warnings.push(format!(
                "Maximum number of closures exceeded: {} > {}",
                self.max_closure_global, MAX_CLOSURE));
            self.max_closure_global = MAX_CLOSURE;
        }
        self.max_closure_global
    }

    pub fn get_volume_stack_size(&self) -> i32 {
        // Background volume + terminator.
        let mut size = 2;
        let mut has_volume_object = false;
        for object in &self.objects {
            if !object.geom_has_volume { continue; }
            if object.intersects_volume {
                size += 1;
            } else if !has_volume_object {
                size += 1;
            }
            has_volume_object = true;
            if size == MAX_VOLUME_STACK_SIZE { break; }
        }
        size.min(MAX_VOLUME_STACK_SIZE)
    }

    pub fn has_shadow_catcher(&mut self) -> bool {
        if self.shadow_catcher_modified {
            self.has_shadow_catcher = self.objects.iter().any(|o| {
                o.is_shadow_catcher && !o.geom_is_light
            });
            self.shadow_catcher_modified = false;
        }
        self.has_shadow_catcher
    }
    pub fn tag_shadow_catcher_modified(&mut self) {
        self.shadow_catcher_modified = true;
    }
    pub fn has_volume(&mut self) -> bool {
        self.has_volume_modified = false;
        self.use_volumes
    }
    pub fn has_volume_modified(&self) -> bool { self.has_volume_modified }
    pub fn tag_has_volume_modified(&mut self) {
        self.has_volume_modified = true;
    }
    pub fn use_light_mis(&self) -> bool {
        self.objects.iter().any(|o| {
            o.geom_is_light && o.light_is_enabled && o.light_use_mis
                && o.light_is_traceable
        })
    }
}

/// Create-node routing: (target list, manager tag).
pub fn create_node_route(kind: &str) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        "point_light" | "spot_light" | "area_light" | "sun_light"
        | "background_light" => ("geometry", "light_manager:LIGHT_ADDED"),
        "mesh" | "volume" => ("geometry", "geometry_manager:MESH_ADDED"),
        "hair" => ("geometry", "geometry_manager:HAIR_ADDED"),
        "pointcloud" => ("geometry", "geometry_manager:POINT_ADDED"),
        "object" => ("objects", "object_manager:OBJECT_ADDED"),
        "particle_system" => ("particle_systems", "particle_system_manager"),
        "shader" => ("shaders", "shader_manager:SHADER_ADDED"),
        "pass" => ("passes", "film:tag_modified"),
        "camera" => ("cameras", ""),
        "integrator" => ("integrators", ""),
        "scene_attributes" => ("scene_attributes", ""),
        "background" => ("backgrounds", ""),
        "film" => ("films", ""),
        _ => return None,
    })
}
/// Delete-node routing; geometry kind decides hair vs mesh flag, and
/// volume geometry also tags the volume manager.
pub fn delete_node_route(kind: &str, geom_is_hair: bool,
                         geom_has_volume: bool)
    -> Option<(&'static str, Vec<&'static str>)> {
    let (list, tag): (&'static str, &'static str) = match kind {
        "light" => ("geometry", "light_manager:LIGHT_REMOVED"),
        "mesh" | "volume" => ("geometry", "geometry_manager:MESH_REMOVED"),
        "hair" => ("geometry", "geometry_manager:HAIR_REMOVED"),
        "pointcloud" => ("geometry", "geometry_manager:POINT_REMOVED"),
        "geometry" => ("geometry", if geom_is_hair {
            "geometry_manager:HAIR_REMOVED"
        } else {
            "geometry_manager:MESH_REMOVED"
        }),
        "object" => ("objects", "object_manager:OBJECT_REMOVED"),
        "particle_system" => ("particle_systems", "particle_system_manager"),
        "shader" => ("shaders", "clear_reference_count"),
        "procedural" => ("procedurals", "procedural_manager"),
        "pass" => ("passes", "film:tag_modified"),
        _ => return None,
    };
    let mut tags = vec![tag];
    if geom_has_volume && matches!(kind, "geometry" | "object") {
        tags.push("volume_manager:tag_update");
    }
    Some((list, tags))
}
/// Bulk delete routing (delete_nodes specialisations).
pub fn delete_nodes_route(kind: &str) -> Option<Vec<&'static str>> {
    Some(match kind {
        "geometry" => vec!["volume_manager:tag_update",
                           "geometry_manager:GEOMETRY_REMOVED",
                           "light_manager:LIGHT_REMOVED"],
        "object" => vec!["volume_manager:tag_update",
                         "object_manager:OBJECT_REMOVED"],
        "particle_system" => vec!["particle_system_manager:tag_update"],
        "shader" => vec!["clear_reference_count"],
        "procedural" => vec!["procedural_manager:tag_update"],
        "pass" => vec!["film:tag_modified"],
        _ => return None,
    })
}
pub fn assert_same_owner(owners: &[u64], owner: u64) {
    for node_owner in owners {
        debug_assert_eq!(*node_owner, owner);
    }
}
/// Erase-by-swap removal from an id list.
pub fn erase_by_swap(list: &mut Vec<u64>, id: u64) -> bool {
    if let Some(pos) = list.iter().position(|x| *x == id) {
        list.swap_remove(pos);
        true
    } else {
        false
    }
}
pub fn erase_in_set(list: &mut Vec<u64>, ids: &BTreeSet<u64>) {
    list.retain(|id| !ids.contains(id));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn construction_defaults() {
        let scene = Scene::new(SceneParams::default(), true, false);
        assert_eq!(scene.cameras, 2);
        assert_eq!(scene.default_shaders.len(), 6);
        assert!(!scene.shader_manager_use_osl);
        let osl_params = SceneParams {
            shadingsystem: ShadingSystem::Osl, ..Default::default() };
        let scene2 = Scene::new(osl_params, true, true);
        assert!(scene2.shader_manager_use_osl);
        // No OSL on device forces SVM.
        let osl_params = SceneParams {
            shadingsystem: ShadingSystem::Osl, ..Default::default() };
        assert!(!Scene::new(osl_params, true, false).shader_manager_use_osl);
    }
    #[test]
    fn need_motion_rules() {
        let mut scene = Scene::default();
        assert_eq!(scene.need_motion(), MotionType::None);
        scene.passes = vec![PASS_MOTION];
        assert_eq!(scene.need_motion(), MotionType::Pass);
        assert_eq!(scene.motion_shutter_time(), 2.0);
        scene.params.background = false;
        assert_eq!(scene.need_motion(), MotionType::PassInteractive);
        scene.motion_blur = true;
        assert_eq!(scene.need_motion(), MotionType::Blur);
        assert_eq!(scene.motion_shutter_time(), scene.camera_shuttertime);
    }
    #[test]
    fn global_attributes() {
        let mut scene = Scene::default();
        scene.passes = vec![PASS_UV, PASS_MOTION];
        let attrs = scene.need_global_attributes();
        assert!(attrs.contains(&ATTR_STD_UV));
        assert!(attrs.contains(&ATTR_STD_VOLUME_VELOCITY));
    }
    #[test]
    fn kernel_features_and_closures() {
        let mut scene = Scene::default();
        scene.film_modified = true;
        scene.device_has_mnee = true;
        scene.objects = vec![
            ObjectFacts { is_caustics_caster: true, geom_is_mesh: true,
                          mesh_num_triangles: 100, ..Default::default() },
            ObjectFacts { is_caustics_receiver: true, geom_is_mesh: true,
                          ..Default::default() },
            ObjectFacts { geom_is_light: true, light_use_caustics: true,
                          ..Default::default() },
        ];
        scene.shaders = vec![ShaderFacts { reference_count: 1,
                                           num_closures: 5 }];
        scene.update_kernel_features(false);
        assert!(scene.kernel_features & feature::PATH_TRACING != 0);
        assert!(scene.kernel_features & feature::MNEE != 0);
        assert!(scene.use_caustics);
        assert_eq!(scene.max_closures, 5);
        // Closure cap.
        scene.shaders[0].num_closures = 100;
        assert_eq!(scene.get_max_closure_count(), MAX_CLOSURE);
    }
    #[test]
    fn volume_stack_size() {
        let mut scene = Scene::default();
        assert_eq!(scene.get_volume_stack_size(), 2);
        scene.objects = vec![
            ObjectFacts { geom_has_volume: true, ..Default::default() },
            ObjectFacts { geom_has_volume: true, intersects_volume: true,
                          ..Default::default() },
            ObjectFacts { geom_has_volume: true, intersects_volume: true,
                          ..Default::default() },
        ];
        assert_eq!(scene.get_volume_stack_size(), 5);
    }
    #[test]
    fn shadow_catcher_and_light_mis() {
        let mut scene = Scene::default();
        scene.objects = vec![
            ObjectFacts { is_shadow_catcher: true, geom_is_light: true,
                          ..Default::default() },
        ];
        assert!(!scene.has_shadow_catcher());
        scene.objects.push(ObjectFacts {
            is_shadow_catcher: true, ..Default::default() });
        scene.tag_shadow_catcher_modified();
        assert!(scene.has_shadow_catcher());
        assert!(!scene.use_light_mis());
        scene.objects.push(ObjectFacts {
            geom_is_light: true, light_is_enabled: true,
            light_use_mis: true, light_is_traceable: true,
            ..Default::default() });
        assert!(scene.use_light_mis());
    }
    #[test]
    fn device_update_stage_order_and_routes() {
        let mut scene = Scene::default();
        let mut progress = Progress::default();
        let stages = scene.device_update(&mut progress, false);
        assert_eq!(stages.first(), Some(&"film:update_lightgroups"));
        assert!(stages.contains(&"Updating Objects"));
        assert!(scene.kernels_loaded);
        assert_eq!(create_node_route("mesh"),
                   Some(("geometry", "geometry_manager:MESH_ADDED")));
        assert_eq!(create_node_route("nope"), None);
        let (_, tags) = delete_node_route("object", false, true).unwrap();
        assert!(tags.contains(&"volume_manager:tag_update"));
        let mut list = vec![1, 2, 3];
        assert!(erase_by_swap(&mut list, 1));
        assert_eq!(list, vec![3, 2]);
    }
    #[test]
    fn feature_log() {
        let lines = log_kernel_features(feature::NODE_BSDF);
        assert_eq!(lines[0], "Requested features:");
        assert_eq!(lines[1], "Use BSDF true");
        assert_eq!(lines[2], "Use Emission false");
    }
}
