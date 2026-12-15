//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_pointcache.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Point cache: baked simulation data (particles/cloth/softbody/
//! smoke/dynamic-paint/rigid-body) in memory or on disk, bake state,
//! edit points and undo.
//! Omissions: on-disk cache file format and solver bake loops;
//! in-memory frames, id lookup and path logic are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_pointcache.h";
pub const ORIGINAL_LINES: u32 = 440;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PtCacheType { Particles, SoftBody, Cloth, Smoke, DynamicPaint, RigidBody }
#[derive(Clone, Debug, Default)]
pub struct PtCacheData {
    pub positions: Vec<[f32; 3]>,
    pub velocities: Vec<[f32; 3]>,
    pub rotations: Vec<[f32; 4]>,
}
impl PtCacheData {
    pub fn point_count(&self) -> usize { self.positions.len() }
    pub fn data_size(&self) -> usize {
        self.positions.len() * 12 + self.velocities.len() * 12 + self.rotations.len() * 16
    }
}
#[derive(Clone, Debug, Default)]
pub struct PointCache {
    pub name: String,
    pub cache_type: Option<PtCacheType>,
    pub start_frame: i32,
    pub end_frame: i32,
    pub frames: std::collections::BTreeMap<i32, PtCacheData>,
    pub disk_cache: bool,
    pub external: bool,
    pub filepath: String,
    pub baked: bool,
    pub outdated: bool,
    pub step: i32,
}
impl PointCache {
    pub fn add(name: &str, cache_type: PtCacheType) -> Self {
        Self { name: name.into(), cache_type: Some(cache_type),
               start_frame: 1, end_frame: 250, step: 1, ..Default::default() }
    }
    pub fn copy_list(caches: &[PointCache]) -> Vec<PointCache> { caches.to_vec() }
    pub fn frame_range_valid(&self) -> bool { self.end_frame >= self.start_frame }
    pub fn write_frame(&mut self, frame: i32, data: PtCacheData) {
        self.frames.insert(frame, data);
    }
    pub fn read_frame(&self, frame: i32) -> Option<&PtCacheData> {
        // Nearest cached frame at or before the requested one.
        self.frames.range(..=frame).next_back().map(|(_, d)| d)
    }
    pub fn exist(&self, frame: i32) -> bool { self.frames.contains_key(&frame) }
    pub fn time(&self, frame: i32) -> Option<i32> {
        self.frames.range(..=frame).next_back().map(|(f, _)| *f)
    }
    pub fn clear(&mut self) { self.frames.clear(); self.baked = false; }
    pub fn reset(&mut self) { self.clear(); self.outdated = true; }
    pub fn invalidate(&mut self) { self.outdated = true; }
    pub fn validate(&mut self) { self.outdated = false; }
    pub fn toggle_disk_cache(&mut self) { self.disk_cache = !self.disk_cache; }
    pub fn data_size(&self) -> usize { self.frames.values().map(|d| d.data_size()).sum() }
    /// Bake path for a frame (upstream `BKE_ptcache_path` pattern).
    pub fn path(&self, base_dir: &str, frame: i32) -> String {
        format!("{base_dir}/{}_cache_{frame:06}.bphys", self.name)
    }
    pub fn bake(&mut self, frames: Vec<(i32, PtCacheData)>) {
        for (frame, data) in frames { self.write_frame(frame, data); }
        self.baked = true; self.outdated = false;
    }
    pub fn quick_cache_all(&mut self) { self.baked = !self.frames.is_empty(); }
}
#[derive(Clone, Debug)]
pub struct PtCacheId {
    pub owner_name: String,
    pub cache_type: PtCacheType,
    pub cache_index: usize,
    pub scene_name: String,
}
impl PtCacheId {
    pub fn from_type(owner_name: &str, cache_type: PtCacheType, cache_index: usize) -> Self {
        Self { owner_name: owner_name.into(), cache_type, cache_index, scene_name: String::new() }
    }
}
pub fn ptcache_id_find<'a>(ids: &'a [PtCacheId], owner_name: &str,
                           cache_type: PtCacheType) -> Option<&'a PtCacheId> {
    ids.iter().find(|id| id.owner_name == owner_name && id.cache_type == cache_type)
}
pub fn ptcache_object_has(ids: &[PtCacheId], owner_name: &str) -> bool {
    ids.iter().any(|id| id.owner_name == owner_name)
}
#[derive(Clone, Debug, Default)]
pub struct PtCacheBaker {
    pub baking: bool,
    pub progress: f32,
    pub cancel: bool,
    pub current_frame: i32,
}
impl PtCacheBaker {
    pub fn update_progress(&mut self, frame: i32, start: i32, end: i32) {
        self.current_frame = frame;
        self.progress = if end > start {
            (frame - start) as f32 / (end - start) as f32
        } else { 1.0 };
        self.baking = frame < end && !self.cancel;
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PtCacheEditKey { pub co: [f32; 3], pub time: f32 }
#[derive(Clone, Debug, Default)]
pub struct PtCacheEditPoint {
    pub keys: Vec<PtCacheEditKey>,
    pub flag: i32,
}
impl PtCacheEditPoint {
    pub fn key_at(&self, time: f32) -> Option<[f32; 3]> {
        self.keys.iter().min_by(|a, b|
            (a.time - time).abs().partial_cmp(&(b.time - time).abs()).unwrap())
            .map(|k| k.co)
    }
}
#[derive(Clone, Debug, Default)]
pub struct PtCacheUndo { pub points: Vec<PtCacheEditPoint> }
#[derive(Clone, Debug, Default)]
pub struct PtCacheEdit {
    pub points: Vec<PtCacheEditPoint>,
    pub undo_stack: Vec<PtCacheUndo>,
    pub totpoint: i32,
}
impl PtCacheEdit {
    pub fn push_undo(&mut self) {
        self.undo_stack.push(PtCacheUndo { points: self.points.clone() });
    }
    pub fn undo(&mut self) -> bool {
        match self.undo_stack.pop() {
            Some(u) => { self.points = u.points; true }
            None => false,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PtCacheMem {
    pub frame: i32,
    pub data_types: u32,
    pub totpoint: i32,
}
pub fn ptcache_mem_index_find(frames: &[PtCacheMem], frame: i32) -> Option<usize> {
    frames.iter().position(|f| f.frame == frame)
}
/// Make a particle key from cache data at an index.
pub fn ptcache_make_particle_key(data: &PtCacheData, index: usize)
    -> Option<([f32; 3], [f32; 3])> {
    Some((*data.positions.get(index)?,
          data.velocities.get(index).copied().unwrap_or([0.0; 3])))
}
#[cfg(test)]
mod tests { use super::*; #[test] fn cache_frames() {
    let mut cache = PointCache::add("Cloth", PtCacheType::Cloth);
    cache.write_frame(1, PtCacheData { positions: vec![[0.0; 3]], ..Default::default() });
    cache.write_frame(10, PtCacheData { positions: vec![[1.0; 3]], ..Default::default() });
    assert_eq!(cache.read_frame(5).unwrap().positions[0], [0.0; 3]);
    assert_eq!(cache.time(5), Some(1));
    assert!(cache.path("/tmp", 3).ends_with("Cloth_cache_000003.bphys"));
    let mut baker = PtCacheBaker::default();
    baker.update_progress(50, 1, 101);
    assert!((baker.progress - 49.0 / 100.0).abs() < 1e-6);
} }
