//! Shadow module interface: tilemap pool, punctual/directional owners, views.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_shadow.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 500;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pass/view GPU objects are descriptors; visibility culling and page rendering are not executed";

/// A light as the shadow system sees it (stand-in for the light data).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLight {
    pub is_directional: bool,
    pub cast_shadow: bool,
    pub clip_near: f32,
    pub clip_far: f32,
    /// Directional: how far the clipmap reaches. Punctual: radius.
    pub coverage: f32,
}
impl ShadowLight {
    pub fn local_tilemap_count(&self) -> usize {
        if !self.cast_shadow { 0 } else if self.is_directional { 0 } else { 6 }
    }
}

/// One tilemap slot in the pool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowTileMap {
    pub index: i32,
    pub level: i32,
    pub face: i32,
    pub is_dirty: bool,
    pub is_updated: bool,
    pub owner_light: i32,
}
impl ShadowTileMap {
    pub fn new(index: i32) -> Self {
        Self { index, level: 0, face: 0, is_dirty: true, is_updated: false, owner_light: -1 }
    }
    pub fn set_dirty(&mut self) { self.is_dirty = true; self.is_updated = false; }
    pub fn set_updated(&mut self) { self.is_dirty = false; self.is_updated = true; }
    /// Orthographic sync for directional/spot tilemaps.
    pub fn sync_orthographic(&mut self, level: i32) {
        if self.level != level { self.level = level; self.set_dirty(); }
    }
    /// Cubeface sync for point lights: one tilemap per face.
    pub fn sync_cubeface(&mut self, face: i32) {
        if self.face != face { self.face = face; self.set_dirty(); }
    }
}

/// Fixed-capacity pool of tilemaps shared by all lights. Acquiring
/// reuses freed slots before growing; releasing excess keeps a small
/// cache so a light flickering on/off does not thrash allocations.
#[derive(Debug, Default)]
pub struct ShadowTileMapPool {
    pub tilemaps: Vec<ShadowTileMap>,
    free_indices: Vec<i32>,
    pub max_tilemaps: usize,
}
impl ShadowTileMapPool {
    pub fn new(max_tilemaps: usize) -> Self {
        Self { tilemaps: Vec::new(), free_indices: Vec::new(), max_tilemaps }
    }
    pub fn acquire(&mut self, owner_light: i32) -> Option<i32> {
        if let Some(index) = self.free_indices.pop() {
            let tm = &mut self.tilemaps[index as usize];
            tm.owner_light = owner_light;
            tm.set_dirty();
            return Some(index);
        }
        if self.tilemaps.len() >= self.max_tilemaps { return None; }
        let index = self.tilemaps.len() as i32;
        let mut tm = ShadowTileMap::new(index);
        tm.owner_light = owner_light;
        self.tilemaps.push(tm);
        Some(index)
    }
    pub fn release(&mut self, indices: &[i32]) {
        for &i in indices {
            if i >= 0 && (i as usize) < self.tilemaps.len()
                && !self.free_indices.contains(&i) {
                self.tilemaps[i as usize].owner_light = -1;
                self.free_indices.push(i);
            }
        }
    }
    pub fn used_count(&self) -> usize { self.tilemaps.len() - self.free_indices.len() }
    pub fn free_count(&self) -> usize { self.free_indices.len() }
    /// End-of-sync housekeeping: shrink the free cache to `keep`.
    pub fn end_sync(&mut self, keep_free: usize) {
        while self.free_indices.len() > keep_free {
            let Some(i) = self.free_indices.pop() else { break };
            if i as usize == self.tilemaps.len() - 1 { self.tilemaps.pop(); }
            else { self.free_indices.push(i); break; }
        }
    }
    pub fn dirty_count(&self) -> usize {
        self.tilemaps.iter().filter(|t| t.owner_light >= 0 && t.is_dirty).count()
    }
}

/// A shadow-casting object as tracked between syncs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadowObject {
    pub object_id: i32,
    pub cast_shadow: bool,
    pub bounds_changed: bool,
}
impl ShadowObject {
    pub fn needs_update(&self) -> bool { self.cast_shadow && self.bounds_changed }
}

/// Owner of the tilemaps of one punctual (point/spot/area) light.
#[derive(Debug, Default)]
pub struct ShadowPunctual {
    pub tilemap_indices: Vec<i32>,
}
impl ShadowPunctual {
    /// Grow/shrink to the count the light currently needs.
    pub fn sync_count(&mut self, pool: &mut ShadowTileMapPool, light: &ShadowLight, owner: i32) {
        let needed = light.local_tilemap_count();
        while self.tilemap_indices.len() < needed {
            match pool.acquire(owner) {
                Some(i) => self.tilemap_indices.push(i),
                None => break,
            }
        }
        self.release_excess_tilemaps(pool, needed);
    }
    pub fn release_excess_tilemaps(&mut self, pool: &mut ShadowTileMapPool, keep: usize) {
        if self.tilemap_indices.len() > keep {
            let excess: Vec<i32> = self.tilemap_indices.drain(keep..).collect();
            pool.release(&excess);
        }
    }
    pub fn end_sync(&self, pool: &ShadowTileMapPool) -> bool {
        self.tilemap_indices.iter()
            .all(|&i| pool.tilemaps.get(i as usize).map(|t| !t.is_dirty).unwrap_or(true))
    }
}

/// Owner of the levelled tilemaps of one directional light. Levels
/// form either a camera-following clipmap or a cascade chain.
#[derive(Debug, Default)]
pub struct ShadowDirectional {
    pub tilemap_indices: Vec<i32>,
    pub first_level: i32,
}
impl ShadowDirectional {
    pub fn coverage_get(level: i32, base: f32) -> f32 { base * 2f32.powi(level.max(0)) }
    pub fn tile_size_get(level: i32, base: f32, resolution: u32) -> f32 {
        if resolution == 0 { 0.0 } else { Self::coverage_get(level, base) / resolution as f32 }
    }
    pub fn level_range(&self) -> (i32, i32) {
        (self.first_level, self.first_level + self.tilemap_indices.len() as i32)
    }
    pub fn release_excess_tilemaps(&mut self, pool: &mut ShadowTileMapPool, keep: usize) {
        if self.tilemap_indices.len() > keep {
            let excess: Vec<i32> = self.tilemap_indices.drain(keep..).collect();
            pool.release(&excess);
        }
    }
}

/// One shadow render view descriptor (tilemap + LOD + extent).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowView {
    pub tilemap_index: i32,
    pub lod: i32,
    pub extent: (u32, u32),
    pub caster_count: u32,
}

/// Pipeline descriptors the shadow module submits, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadowPipeline {
    PageTileStore, TilemapRender, PageClear, DebugDraw,
}
pub const SHADOW_PIPELINE_ORDER: &[ShadowPipeline] = &[
    ShadowPipeline::PageClear,
    ShadowPipeline::TilemapRender,
    ShadowPipeline::PageTileStore,
];

/// Top-level shadow state: pool, per-light owners, update budgeting.
#[derive(Debug)]
pub struct ShadowModule {
    pub pool: ShadowTileMapPool,
    pub enabled: bool,
    pub global_lod_bias: f32,
    pub views: Vec<ShadowView>,
    pub loop_count: u32,
}
impl Default for ShadowModule {
    fn default() -> Self {
        Self { pool: ShadowTileMapPool::new(256), enabled: true,
               global_lod_bias: 0.0, views: Vec::new(), loop_count: 0 }
    }
}
impl ShadowModule {
    pub fn init(&mut self) { self.views.clear(); self.loop_count = 0; }
    pub fn begin_sync(&mut self) { self.views.clear(); }
    pub fn reset(&mut self) { *self = Self::default(); }
    /// Views budgeted per tilemap so one huge tilemap cannot starve
    /// the fixed-size view buffer.
    pub fn max_view_per_tilemap(&self, view_max: usize) -> usize {
        let potential = self.pool.used_count().max(1);
        (view_max / potential).max(1)
    }
    /// True when every dirty tilemap has been rendered, or when the
    /// progressive-update loop budget for this frame is spent.
    pub fn shadow_update_finished(&self, loop_budget: u32) -> bool {
        self.pool.dirty_count() == 0 || self.loop_count >= loop_budget
    }
    pub fn tilemap_pixel_radius(&self, base_coverage: f32, resolution: u32) -> f32 {
        ShadowDirectional::tile_size_get(0, base_coverage, resolution) * 0.5
    }
    pub fn set_view(&mut self, view: ShadowView) { self.views.push(view); }
    /// Descriptors for one render submission, in pipeline order.
    pub fn render_plan(&self) -> Vec<ShadowPipeline> {
        if !self.enabled || self.views.is_empty() { Vec::new() }
        else { SHADOW_PIPELINE_ORDER.to_vec() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pool_reuses_freed_slots() {
        let mut pool = ShadowTileMapPool::new(4);
        let a = pool.acquire(1).unwrap();
        let _b = pool.acquire(1).unwrap();
        pool.release(&[a]);
        assert_eq!(pool.acquire(2), Some(a));
        assert_eq!(pool.used_count(), 2);
    }
    #[test]
    fn punctual_sync_matches_light() {
        let mut pool = ShadowTileMapPool::new(16);
        let mut p = ShadowPunctual::default();
        let light = ShadowLight { is_directional: false, cast_shadow: true,
                                  clip_near: 0.1, clip_far: 10.0, coverage: 5.0 };
        p.sync_count(&mut pool, &light, 7);
        assert_eq!(p.tilemap_indices.len(), 6);
        let off = ShadowLight { cast_shadow: false, ..light };
        p.sync_count(&mut pool, &off, 7);
        assert!(p.tilemap_indices.is_empty());
        assert_eq!(pool.used_count(), 0);
    }
    #[test]
    fn module_budget_and_finish() {
        let mut m = ShadowModule::default();
        assert!(m.shadow_update_finished(4));
        assert!(m.render_plan().is_empty());
        m.set_view(ShadowView::default());
        assert_eq!(m.render_plan().len(), 3);
    }
}
