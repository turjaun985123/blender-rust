//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bake_geometry_nodes_modifier.hh` (commit 7d892b4e).
//! Geometry-nodes modifier bake/simulation caches and bake paths.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bake_geometry_nodes_modifier.hh";
pub const ORIGINAL_LINES: u32 = 156;
pub const STATUS: &str = "written-partial: BakeValues/SubFrame/BakePath duplicated in minimal form; blob readers reduced to directory/buffer sources, mutex omitted (single-threaded reduction)";

use std::collections::{HashMap, HashSet};
/// Frame with sub-frame fraction (duplicated minimal form).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubFrame { pub frame: i32, pub subframe: f32 }
impl SubFrame {
    pub fn as_float(&self) -> f32 { self.frame as f32 + self.subframe }
}
/// Baked values of one frame (minimal form: named float values).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BakeValues { pub values: HashMap<i32, f32> }
impl BakeValues {
    pub fn is_empty(&self) -> bool { self.values.is_empty() }
}
/// Bake directory layout (duplicated minimal form).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BakePath { pub meta_dir: String, pub blobs_dir: String, pub bake_dir: Option<String> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheStatus {
    /// The cache is up-to-date with the inputs.
    Valid,
    /// Nodes or inputs changed since the cache was created.
    Invalid,
    /// Baked; will not be invalidated by changing inputs.
    Baked,
}
/// Where lazily-loaded meta data comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaDataSource { File(String), Memory(Vec<u8>) }
#[derive(Clone, Debug, Default)]
pub struct FrameCache {
    pub frame: SubFrame,
    pub values: BakeValues,
    /// Set when baked data is loaded lazily, from file or memory.
    pub meta_data_source: Option<MetaDataSource>,
}
#[derive(Clone, Debug, Default)]
pub struct PrevCache { pub values: BakeValues, pub frame: SubFrame }
#[derive(Clone, Debug, Default)]
pub struct NodeBakeCache {
    /// All cached frames sorted by frame.
    pub frames: Vec<FrameCache>,
    /// Blobs directory for lazy loading from disk.
    pub blobs_dir: Option<String>,
    /// Packed in-memory blobs by name.
    pub memory_blobs: HashMap<String, Vec<u8>>,
    /// Avoids checking if a bake exists many times.
    pub failed_finding_bake: bool,
}
impl NodeBakeCache {
    /// Range spanning first to last baked frame (inclusive).
    pub fn frame_range(&self) -> Option<(i32, i32)> {
        match (self.frames.first(), self.frames.last()) {
            (Some(first), Some(last)) => Some((first.frame.frame, last.frame.frame)),
            _ => None,
        }
    }
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn insert_frame(&mut self, frame: FrameCache) {
        let pos = self.frames.iter()
            .position(|f| f.frame.as_float() > frame.frame.as_float())
            .unwrap_or(self.frames.len());
        self.frames.insert(pos, frame);
    }
}
#[derive(Clone, Debug)]
pub struct SimulationNodeCache {
    pub bake: NodeBakeCache,
    pub cache_status: CacheStatus,
    /// Previous simulation state when only that is stored.
    pub prev_cache: Option<PrevCache>,
}
impl Default for SimulationNodeCache {
    fn default() -> Self {
        Self { bake: NodeBakeCache::default(), cache_status: CacheStatus::Valid, prev_cache: None }
    }
}
impl SimulationNodeCache {
    pub fn reset(&mut self) { *self = Self::default(); }
}
#[derive(Clone, Debug, Default)]
pub struct BakeNodeCache { pub bake: NodeBakeCache }
impl BakeNodeCache {
    pub fn reset(&mut self) { self.bake.reset(); }
}
/// All bake/simulation caches of one modifier evaluation.
#[derive(Clone, Debug, Default)]
pub struct ModifierCache {
    /// Nested node IDs expected to be baked in the next evaluation;
    /// filled and cleared by the bake operator.
    pub requested_bakes: HashSet<i32>,
    pub simulation_cache_by_id: HashMap<i32, SimulationNodeCache>,
    pub bake_cache_by_id: HashMap<i32, BakeNodeCache>,
}
impl ModifierCache {
    pub fn get_simulation_node_cache(&mut self, id: i32) -> &mut SimulationNodeCache {
        self.simulation_cache_by_id.entry(id).or_default()
    }
    pub fn get_bake_node_cache(&mut self, id: i32) -> &mut BakeNodeCache {
        self.bake_cache_by_id.entry(id).or_default()
    }
    pub fn get_node_bake_cache(&mut self, id: i32) -> Option<&mut NodeBakeCache> {
        if self.simulation_cache_by_id.contains_key(&id) {
            Some(&mut self.simulation_cache_by_id.get_mut(&id).unwrap().bake)
        } else if self.bake_cache_by_id.contains_key(&id) {
            Some(&mut self.bake_cache_by_id.get_mut(&id).unwrap().bake)
        } else { None }
    }
    pub fn reset_cache(&mut self, id: i32) {
        self.simulation_cache_by_id.remove(&id);
        self.bake_cache_by_id.remove(&id);
        self.requested_bakes.remove(&id);
    }
}
#[derive(Clone, Debug, Default)]
pub struct Scene { pub frame_current: i32, pub simulation_caches_reset: bool }
#[derive(Clone, Debug, Default)]
pub struct Main { pub filepath: String }
#[derive(Clone, Debug, Default)]
pub struct Object { pub name: String }
/// One bake target of a nodes modifier (DNA reduced).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesModifierBakeTarget {
    pub node_id: i32,
    pub bake_directory: String,
    pub frame_start: i32,
    pub frame_end: i32,
}
#[derive(Clone, Debug, Default)]
pub struct NodesModifierData {
    pub name: String,
    pub bake_directory: String,
    pub bake_targets: Vec<NodesModifierBakeTarget>,
}
pub fn scene_simulation_states_reset(scene: &mut Scene) {
    scene.simulation_caches_reset = true;
}
pub fn get_node_bake_target(
    _object: &Object, nmd: &NodesModifierData, node_id: i32,
) -> Option<NodesModifierBakeTarget> {
    nmd.bake_targets.iter().find(|t| t.node_id == node_id).cloned()
}
pub fn get_node_bake_path(
    bmain: &Main, object: &Object, nmd: &NodesModifierData, node_id: i32,
) -> Option<BakePath> {
    let target = get_node_bake_target(object, nmd, node_id)?;
    let root = if target.bake_directory.is_empty() {
        get_default_node_bake_directory(bmain, object, nmd, node_id)
    } else { target.bake_directory };
    Some(BakePath {
        meta_dir: format!("{root}/meta"), blobs_dir: format!("{root}/blobs"),
        bake_dir: Some(root),
    })
}
pub fn get_node_bake_frame_range(
    _scene: &Scene, object: &Object, nmd: &NodesModifierData, node_id: i32,
) -> Option<(i32, i32)> {
    get_node_bake_target(object, nmd, node_id).map(|t| (t.frame_start, t.frame_end))
}
pub fn get_modifier_bake_path(bmain: &Main, object: &Object, nmd: &NodesModifierData) -> Option<String> {
    if nmd.bake_directory.is_empty() {
        Some(get_default_modifier_bake_directory(bmain, object, nmd))
    } else {
        Some(nmd.bake_directory.clone())
    }
}
fn blend_dir(bmain: &Main) -> String {
    match bmain.filepath.rfind('/') {
        Some(i) => bmain.filepath[..i].to_owned(),
        None => ".".to_owned(),
    }
}
pub fn get_default_modifier_bake_directory(bmain: &Main, object: &Object, nmd: &NodesModifierData) -> String {
    format!("{}/bake_{}_{}", blend_dir(bmain), object.name, nmd.name)
}
pub fn get_default_node_bake_directory(
    bmain: &Main, object: &Object, nmd: &NodesModifierData, node_id: i32,
) -> String {
    format!("{}/node_{node_id}", get_default_modifier_bake_directory(bmain, object, nmd))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caches_and_paths() {
        let mut cache = ModifierCache::default();
        cache.get_simulation_node_cache(3).bake.insert_frame(FrameCache {
            frame: SubFrame { frame: 5, subframe: 0.0 }, ..Default::default()
        });
        assert_eq!(cache.get_node_bake_cache(3).unwrap().frame_range(), Some((5, 5)));
        cache.reset_cache(3);
        assert!(cache.get_node_bake_cache(3).is_none());
        let main = Main { filepath: "/proj/scene.blend".into() };
        let object = Object { name: "Cube".into() };
        let nmd = NodesModifierData { name: "Geo".into(), ..Default::default() };
        assert_eq!(get_default_node_bake_directory(&main, &object, &nmd, 7),
            "/proj/bake_Cube_Geo/node_7");
    }
}
