//! Rust mirror of upstream `intern/cycles/scene/scene.h`.
//!
//! Scene parameters (with defaults and modified comparison), scene
//! record (node lists, managers, default shaders, device state) and
//! the create/delete node specialisation tables.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/scene.h";
pub const ORIGINAL_LINES: u32 = 329;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShadingSystem { Osl = 0, Svm = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BvhLayout {
    None = 0, Bvh2 = 1 << 0, Embree = 1 << 1, Optix = 1 << 2,
    MultiOptix = 1 << 3, MultiOptixEmbree = 1 << 4, Metal = 1 << 5,
    MultiMetal = 1 << 6, MultiMetalEmbree = 1 << 7, Hiprt = 1 << 8,
    MultiHiprt = 1 << 9, MultiHiprtEmbree = 1 << 10,
    EmbreeGpu = 1 << 11, MultiEmbreeGpu = 1 << 12,
    MultiEmbreeGpuEmbree = 1 << 13,
    /// BVH_LAYOUT_AUTO aliases Embree upstream.
    Auto = 1 << 1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BvhType { Dynamic = 0, Static = 1, Num = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum CurveShapeType {
    Ribbon = 0, Thick = 1, ThickLinear = 2, Num = 3,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneParams {
    pub shadingsystem: ShadingSystem,
    pub bvh_layout: BvhLayout,
    pub bvh_type: BvhType,
    pub use_bvh_spatial_split: bool,
    pub use_bvh_compact_structure: bool,
    pub use_bvh_unaligned_nodes: bool,
    pub num_bvh_time_steps: i32,
    pub hair_subdivisions: i32,
    pub hair_shape: CurveShapeType,
    pub texture_resolution: f32,
    pub texture_limit: i32,
    pub use_texture_cache: bool,
    pub auto_texture_cache: bool,
    pub texture_cache_path: String,
    pub background: bool,
}
impl Default for SceneParams {
    fn default() -> Self {
        Self {
            shadingsystem: ShadingSystem::Svm,
            bvh_layout: BvhLayout::Auto,
            bvh_type: BvhType::Dynamic,
            use_bvh_spatial_split: false,
            use_bvh_compact_structure: true,
            use_bvh_unaligned_nodes: true,
            num_bvh_time_steps: 0,
            hair_subdivisions: 3,
            hair_shape: CurveShapeType::Ribbon,
            texture_resolution: 1.0,
            texture_limit: 0,
            use_texture_cache: true,
            auto_texture_cache: false,
            texture_cache_path: String::new(),
            background: true,
        }
    }
}
impl SceneParams {
    pub fn new() -> Self { Self::default() }
    /// Note: `background` is not part of the upstream comparison.
    pub fn modified(&self, other: &SceneParams) -> bool {
        !(self.shadingsystem == other.shadingsystem
            && self.bvh_layout == other.bvh_layout
            && self.bvh_type == other.bvh_type
            && self.use_bvh_spatial_split == other.use_bvh_spatial_split
            && self.use_bvh_compact_structure
                == other.use_bvh_compact_structure
            && self.use_bvh_unaligned_nodes == other.use_bvh_unaligned_nodes
            && self.num_bvh_time_steps == other.num_bvh_time_steps
            && self.hair_subdivisions == other.hair_subdivisions
            && self.hair_shape == other.hair_shape
            && self.texture_resolution == other.texture_resolution
            && self.texture_limit == other.texture_limit
            && self.use_texture_cache == other.use_texture_cache
            && self.auto_texture_cache == other.auto_texture_cache
            && self.texture_cache_path == other.texture_cache_path)
    }
    /// Clamped to the Embree tessellation rate limit [1, 16].
    pub fn curve_subdivisions(&self) -> i32 {
        (1i32 << self.hair_subdivisions.max(0)).clamp(1, 16)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MotionType {
    None = 0, Pass = 1, Blur = 2, PassInteractive = 3,
}

/// Manager presence/need-update state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ManagerState {
    pub present: bool,
    pub need_update: bool,
}
impl ManagerState {
    pub fn present() -> Self { Self { present: true, need_update: true } }
}

/// Node list names in scene declaration order.
pub const NODE_LISTS: &[&str] = &[
    "backgrounds", "films", "integrators", "scene_attributes", "cameras",
    "shaders", "passes", "particle_systems", "geometry", "objects",
    "procedurals",
];
pub const MANAGERS: &[&str] = &[
    "image_manager", "light_manager", "osl_manager", "shader_manager",
    "geometry_manager", "object_manager", "particle_system_manager",
    "bake_manager", "procedural_manager", "volume_manager",
];
pub const DEFAULT_SHADERS: &[&str] = &[
    "default_surface", "default_volume", "default_light",
    "default_background", "default_empty", "default_gsplat",
];

/// create_node specialisations: (node kind, target list, manager tag).
pub const CREATE_NODE_TABLE: &[(&str, &str, &str)] = &[
    ("point_light", "geometry", "light_manager:LIGHT_ADDED"),
    ("spot_light", "geometry", "light_manager:LIGHT_ADDED"),
    ("area_light", "geometry", "light_manager:LIGHT_ADDED"),
    ("sun_light", "geometry", "light_manager:LIGHT_ADDED"),
    ("background_light", "geometry", "light_manager:LIGHT_ADDED"),
    ("mesh", "geometry", "geometry_manager:MESH_ADDED"),
    ("hair", "geometry", "geometry_manager:HAIR_ADDED"),
    ("volume", "geometry", "geometry_manager:MESH_ADDED"),
    ("pointcloud", "geometry", "geometry_manager:POINT_ADDED"),
    ("object", "objects", "object_manager:OBJECT_ADDED"),
    ("particle_system", "particle_systems", "particle_system_manager"),
    ("shader", "shaders", "shader_manager:SHADER_ADDED"),
    ("pass", "passes", "film:tag_modified"),
    ("camera", "cameras", ""),
    ("integrator", "integrators", ""),
    ("scene_attributes", "scene_attributes", ""),
    ("background", "backgrounds", ""),
    ("film", "films", ""),
];
/// delete_node specialisations: (node kind, list, manager tag).
pub const DELETE_NODE_TABLE: &[(&str, &str, &str)] = &[
    ("light", "geometry", "light_manager:LIGHT_REMOVED"),
    ("mesh", "geometry", "geometry_manager:MESH_REMOVED"),
    ("hair", "geometry", "geometry_manager:HAIR_REMOVED"),
    ("volume", "geometry", "geometry_manager:MESH_REMOVED"),
    ("pointcloud", "geometry", "geometry_manager:POINT_REMOVED"),
    ("geometry", "geometry", "geometry_manager:MESH/HAIR_REMOVED"),
    ("object", "objects", "object_manager:OBJECT_REMOVED"),
    ("particle_system", "particle_systems", "particle_system_manager"),
    ("shader", "shaders", "clear_reference_count"),
    ("procedural", "procedurals", "procedural_manager"),
    ("pass", "passes", "film:tag_modified"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub name: String,
    pub lightgroups: Vec<(String, i32)>,
    pub has_bvh: bool,
    pub has_lookup_tables: bool,
    pub camera: Option<usize>,
    pub dicing_camera: Option<usize>,
    pub film: Option<usize>,
    pub background: Option<usize>,
    pub integrator: Option<usize>,
    pub scene_attribute: Option<usize>,
    pub backgrounds: usize,
    pub films: usize,
    pub integrators: usize,
    pub scene_attributes: usize,
    pub cameras: usize,
    pub shaders: usize,
    pub passes: usize,
    pub particle_systems: usize,
    pub geometry: usize,
    pub objects: usize,
    pub procedurals: usize,
    pub image_manager: ManagerState,
    pub light_manager: ManagerState,
    pub osl_manager: ManagerState,
    pub shader_manager: ManagerState,
    pub geometry_manager: ManagerState,
    pub object_manager: ManagerState,
    pub particle_system_manager: ManagerState,
    pub bake_manager: ManagerState,
    pub procedural_manager: ManagerState,
    pub volume_manager: ManagerState,
    pub default_surface: Option<usize>,
    pub default_volume: Option<usize>,
    pub default_light: Option<usize>,
    pub default_background: Option<usize>,
    pub default_empty: Option<usize>,
    pub default_gsplat: Option<usize>,
    pub has_device: bool,
    pub params: SceneParams,
    pub scene_updated_while_loading_kernels: bool,
    pub has_update_stats: bool,
    pub kernels_loaded: bool,
    pub loaded_kernel_features: u64,
    pub has_shadow_catcher: bool,
    pub shadow_catcher_modified: bool,
    pub has_volume_modified: bool,
    pub max_closure_global: i32,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            name: "Scene".to_string(), lightgroups: Vec::new(),
            has_bvh: false, has_lookup_tables: false, camera: None,
            dicing_camera: None, film: None, background: None,
            integrator: None, scene_attribute: None, backgrounds: 0,
            films: 0, integrators: 0, scene_attributes: 0, cameras: 0,
            shaders: 0, passes: 0, particle_systems: 0, geometry: 0,
            objects: 0, procedurals: 0,
            image_manager: ManagerState::default(),
            light_manager: ManagerState::default(),
            osl_manager: ManagerState::default(),
            shader_manager: ManagerState::default(),
            geometry_manager: ManagerState::default(),
            object_manager: ManagerState::default(),
            particle_system_manager: ManagerState::default(),
            bake_manager: ManagerState::default(),
            procedural_manager: ManagerState::default(),
            volume_manager: ManagerState::default(),
            default_surface: None, default_volume: None,
            default_light: None, default_background: None,
            default_empty: None, default_gsplat: None,
            has_device: false, params: SceneParams::default(),
            scene_updated_while_loading_kernels: false,
            has_update_stats: false, kernels_loaded: false,
            loaded_kernel_features: 0, has_shadow_catcher: false,
            shadow_catcher_modified: true, has_volume_modified: true,
            max_closure_global: 1,
        }
    }
}
impl Scene {
    pub fn new(params: SceneParams, has_device: bool) -> Self {
        Self { params, has_device, ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        let p = SceneParams::new();
        assert_eq!(p.shadingsystem, ShadingSystem::Svm);
        assert_eq!(p.bvh_type, BvhType::Dynamic);
        assert!(p.use_bvh_compact_structure && p.use_bvh_unaligned_nodes);
        assert!(!p.use_bvh_spatial_split);
        assert_eq!(p.hair_subdivisions, 3);
        assert_eq!(p.curve_subdivisions(), 8);
        assert!(p.background && p.use_texture_cache);
        assert!(!p.auto_texture_cache);
    }
    #[test]
    fn params_modified_ignores_background() {
        let a = SceneParams::new();
        let mut b = a.clone();
        b.background = false;
        assert!(!a.modified(&b));
        b.texture_limit = 1024;
        assert!(a.modified(&b));
    }
    #[test]
    fn curve_subdivisions_clamped() {
        let mut p = SceneParams::new();
        p.hair_subdivisions = 10;
        assert_eq!(p.curve_subdivisions(), 16);
        p.hair_subdivisions = 0;
        assert_eq!(p.curve_subdivisions(), 1);
    }
    #[test]
    fn tables_and_scene_defaults() {
        assert_eq!(CREATE_NODE_TABLE.len(), 18);
        assert_eq!(DELETE_NODE_TABLE.len(), 11);
        let scene = Scene::default();
        assert_eq!(scene.name, "Scene");
        assert_eq!(scene.max_closure_global, 1);
        assert!(scene.shadow_catcher_modified && scene.has_volume_modified);
        assert_eq!(MotionType::Blur as i32, 2);
    }
}
