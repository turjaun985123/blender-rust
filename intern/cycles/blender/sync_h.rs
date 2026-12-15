//! BlenderSync declaration: identity maps and per-view-layer state used to
//! synchronise host data into a Cycles scene. Own-word mirror over
//! stand-ins; method bodies live in the sync/shader/volume mirrors.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/sync.h";
pub const ORIGINAL_LINES: u32 = 306;
pub const STATUS: &str = "written";
use std::collections::{BTreeMap, BTreeSet};

/// Host-side stand-ins.
#[derive(Clone, Debug, Default)] pub struct DegObjectIterData { pub object_name: String, pub is_instance: bool }
#[derive(Clone, Debug, Default)] pub struct MeshSequenceCacheModifier { pub filepath: String, pub object_path: String }
/// Cycles-side stand-ins, identified by name/id in the maps below.
#[derive(Clone, Debug, Default)] pub struct Background { pub shader_id: u64 }
#[derive(Clone, Debug, Default)] pub struct BlenderObjectCulling { pub enabled: bool }
#[derive(Clone, Debug, Default)] pub struct BlenderViewportParameters { pub use_scene_world: bool, pub use_scene_lights: bool }
#[derive(Clone, Debug, Default)] pub struct Camera { pub fov: f32 }
#[derive(Clone, Debug, Default)] pub struct Film { pub exposure: f32 }
#[derive(Clone, Debug, Default)] pub struct Hair { pub num_curves: usize }
#[derive(Clone, Debug, Default)] pub struct Light { pub strength: f32 }
#[derive(Clone, Debug, Default)] pub struct Mesh { pub num_triangles: usize }
#[derive(Clone, Debug, Default)] pub struct CObject { pub geometry_id: u64 }
#[derive(Clone, Debug, Default)] pub struct ParticleSystem { pub num_particles: usize }
#[derive(Clone, Debug, Default)] pub struct Scene { pub name: String }
#[derive(Clone, Debug, Default)] pub struct Shader { pub name: String, pub has_layer_attrs: bool }
#[derive(Clone, Debug, Default)] pub struct ShaderGraph { pub num_nodes: usize }
#[derive(Clone, Debug, Default)] pub struct TaskPool { pub num_threads: usize }
#[derive(Clone, Debug, Default)] pub struct Progress { pub fraction: f64 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderFlags { WithLayerAttrs }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveShapeType { #[default] Ribbon, Thick }

/// Identity-keyed map with per-entry flags, mirroring the sync id maps:
/// lookup-or-create, removal of entries whose host id vanished.
#[derive(Clone, Debug, Default)]
pub struct IdMap<V> { entries: BTreeMap<u64, (V, u32)> }
impl<V: Default> IdMap<V> {
    pub fn new() -> Self { Self { entries: BTreeMap::new() } }
    pub fn get_or_insert(&mut self, key: u64) -> &mut V {
        &mut self.entries.entry(key).or_insert_with(|| (V::default(), 0)).0
    }
    pub fn get(&self, key: u64) -> Option<&V> { self.entries.get(&key).map(|e| &e.0) }
    pub fn set_flag(&mut self, key: u64, flag: u32) {
        if let Some(e) = self.entries.get_mut(&key) { e.1 |= flag; }
    }
    pub fn has_flag(&self, key: u64, flag: u32) -> bool {
        self.entries.get(&key).map_or(false, |e| e.1 & flag != 0)
    }
    /// Drop entries not in `live`; returns how many were removed.
    pub fn retain_keys(&mut self, live: &BTreeSet<u64>) -> usize {
        let before = self.entries.len();
        self.entries.retain(|k, _| live.contains(k));
        before - self.entries.len()
    }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}

/// Per-view-layer render settings captured during sync.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLayerInfo {
    pub name: String,
    pub material_override: Option<String>,
    pub world_override: Option<String>,
    pub use_background_shader: bool,
    pub use_surfaces: bool,
    pub use_hair: bool,
    pub use_volumes: bool,
    pub use_motion_blur: bool,
    pub samples: i32,
    pub bound_samples: bool,
}
impl Default for RenderLayerInfo {
    fn default() -> Self { Self { name: String::new(), material_override: None,
        world_override: None, use_background_shader: true, use_surfaces: true,
        use_hair: true, use_volumes: true, use_motion_blur: true,
        samples: 0, bound_samples: false } }
}

/// Synchronisation state. Host pointers become optional name/id stand-ins.
#[derive(Clone, Debug, Default)]
pub struct BlenderSync {
    pub b_engine_name: String,
    pub b_data_filepath: String,
    pub b_scene_name: String,
    pub b_bake_target: Option<String>,
    pub shader_map: IdMap<Shader>,
    /// AOVs of the previous view layer, for cross-layer comparison.
    pub shader_view_layer_aovs: Vec<(String, i32)>,
    pub object_map: IdMap<CObject>,
    pub procedural_map: IdMap<String>,
    pub geometry_map: IdMap<Mesh>,
    pub particle_system_map: IdMap<ParticleSystem>,
    pub geometry_synced: BTreeSet<u64>,
    pub geometry_motion_synced: BTreeSet<u64>,
    pub geometry_motion_attribute_synced: BTreeSet<u64>,
    pub instance_geometries_by_object: BTreeMap<u64, BTreeSet<u64>>,
    pub motion_times: BTreeSet<i32>, // thousandths of a frame, ordered
    pub world_shader_id: Option<u64>,
    pub world_recalc: bool,
    pub viewport_parameters: BlenderViewportParameters,
    pub scene: Scene,
    pub preview: bool,
    pub use_adaptive_subdivision: bool,
    pub use_developer_ui: bool,
    pub curve_shape: CurveShapeType,
    pub dicing_rate: f32,
    pub max_subdivisions: i32,
    pub view_layer: RenderLayerInfo,
    pub progress: Progress,
    /// False means sync_recalc found nothing changed; skip sync entirely.
    pub has_updates: bool,
    pub frame_last_synced: f32,
}
impl BlenderSync {
    pub fn new(scene: Scene, preview: bool, use_developer_ui: bool) -> Self {
        Self { scene, preview, use_developer_ui, has_updates: true,
               curve_shape: CurveShapeType::Ribbon, ..Default::default() }
    }
    pub fn get_layer_samples(&self) -> i32 { self.view_layer.samples }
    pub fn get_layer_bound_samples(&self) -> bool { self.view_layer.bound_samples }
    pub fn tag_update(&mut self) { self.has_updates = true; }
    pub fn set_bake_target(&mut self, object_name: &str) {
        self.b_bake_target = Some(object_name.to_string());
    }
    pub fn reset(&mut self, b_data_filepath: &str, b_scene_name: &str) {
        self.b_data_filepath = b_data_filepath.to_string();
        self.b_scene_name = b_scene_name.to_string();
        self.shader_map = IdMap::new(); self.object_map = IdMap::new();
        self.geometry_map = IdMap::new(); self.geometry_synced.clear();
        self.has_updates = true; self.frame_last_synced = 0.0;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn id_map_flags_and_retain() {
        let mut m: IdMap<Shader> = IdMap::new();
        m.get_or_insert(1).name = "a".into(); m.get_or_insert(2);
        m.set_flag(1, 1);
        assert!(m.has_flag(1, 1) && !m.has_flag(2, 1));
        assert_eq!(m.retain_keys(&BTreeSet::from([1])), 1);
        assert_eq!(m.len(), 1);
    }
    #[test] fn sync_defaults_need_update() {
        let s = BlenderSync::new(Scene::default(), false, false);
        assert!(s.has_updates && s.view_layer.use_surfaces && s.get_layer_samples() == 0);
    }
}
