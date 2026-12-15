//! Shadow implementation: cascade/clipmap distribution, tilemap sync, update loop.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_shadow.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1436;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: distribution maths and update budgeting mirrored; caster visibility, page allocation on GPU and debug drawing are descriptors only";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

/// How a directional light's tilemaps are spread over distance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectionalDistribution { Clipmap, Cascade }

/// Camera facts the distribution maths needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraFacts {
    pub position: Vec3,
    pub bound_center: Vec3,
    pub bound_radius: f32,
    pub clip_near: f32,
    pub clip_far: f32,
    pub is_perspective: bool,
}
impl CameraFacts {
    pub fn distance_to_bound(&self) -> f32 {
        (self.bound_center - self.position).length() + self.bound_radius
    }
}

/// Clipmap levels needed to cover from near the camera out to the
/// farthest visible bound: level L covers twice the area of L-1, so
/// the range is a log2 span.
pub fn clipmap_level_range(cam: &CameraFacts, max_levels: i32) -> (i32, i32) {
    let min_level = cam.clip_near.abs().max(1e-4).log2().floor().max(0.0) as i32;
    let max_level = cam.distance_to_bound().max(1.0).log2().ceil() as i32;
    let max_level = max_level.min(min_level + max_levels.max(1));
    (min_level, max_level.max(min_level + 1))
}

/// Cascade levels for a perspective camera: driven by the depth
/// range the frustum spans in shadow space, capped by tilemap budget.
pub fn cascade_level_range(
    near_point: Vec3,
    far_point: Vec3,
    max_tilemaps: i32,
    base_coverage: f32,
) -> (i32, i32) {
    let depth_range = (far_point - near_point).length();
    if depth_range <= 0.0 || max_tilemaps <= 0 { return (0, 1); }
    let min_tilemap_size = 2.0 * depth_range / max_tilemaps as f32;
    let lod = (min_tilemap_size.max(base_coverage).log2() + 0.5).ceil() as i32;
    let first = lod.max(0);
    (first, first + max_tilemaps)
}

/// Number of cascade tilemaps actually needed along the depth range.
pub fn cascade_tilemap_count(depth_range: f32, level: i32, base_coverage: f32) -> i32 {
    let coverage = base_coverage * 2f32.powi(level.max(0));
    let per_tilemap = coverage * 0.5;
    if per_tilemap <= 0.0 { return 1; }
    (0.5 + depth_range / per_tilemap).ceil().max(1.0) as i32
}

/// Near/far anchor points of the frustum in shadow space, from the
/// camera position projected onto the light direction.
pub fn cascade_near_far_points(cam: &CameraFacts, light_dir: Vec3) -> (Vec3, Vec3) {
    let dir = light_dir.normalized();
    let center = cam.bound_center;
    let near = center - dir * cam.bound_radius;
    let far = center + dir * cam.bound_radius;
    (near, far)
}

/// Choose clipmap vs cascade: orthographic cameras and very large
/// scenes use the camera-following clipmap; perspective views that
/// need stable texel density use cascades.
pub fn directional_distribution_type_get(cam: &CameraFacts, prefer_cascade: bool) -> DirectionalDistribution {
    if prefer_cascade && cam.is_perspective { DirectionalDistribution::Cascade }
    else { DirectionalDistribution::Clipmap }
}

/// One placed directional tilemap: level, snapped origin, coverage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedTileMap {
    pub level: i32,
    pub origin: Vec3,
    pub coverage: f32,
    pub texel_size: f32,
}

/// Snap an origin to the texel grid of its level. Without snapping,
/// shadow edges crawl as the camera moves by sub-texel amounts.
pub fn snap_origin(origin: Vec3, texel_size: f32) -> Vec3 {
    if texel_size <= 0.0 { return origin; }
    origin.map(|v| (v / texel_size).floor() * texel_size)
}

/// Lay out clipmap levels around the camera.
pub fn clipmap_tilemaps_distribution(
    cam: &CameraFacts,
    base_coverage: f32,
    tilemap_resolution: u32,
    max_levels: i32,
) -> Vec<PlacedTileMap> {
    let (first, last) = clipmap_level_range(cam, max_levels);
    (first..last).map(|level| {
        let coverage = base_coverage * 2f32.powi(level.max(0));
        let texel = if tilemap_resolution == 0 { coverage }
                    else { coverage / tilemap_resolution as f32 };
        PlacedTileMap { level, origin: snap_origin(cam.position, texel),
                        coverage, texel_size: texel }
    }).collect()
}

/// Lay out cascade tilemaps stepping along the light direction.
pub fn cascade_tilemaps_distribution(
    cam: &CameraFacts,
    light_dir: Vec3,
    base_coverage: f32,
    tilemap_resolution: u32,
    max_tilemaps: i32,
) -> Vec<PlacedTileMap> {
    let (near, far) = cascade_near_far_points(cam, light_dir);
    let (first, _) = cascade_level_range(near, far, max_tilemaps, base_coverage);
    let depth_range = (far - near).length();
    let count = cascade_tilemap_count(depth_range, first, base_coverage)
        .min(max_tilemaps.max(1));
    let coverage = base_coverage * 2f32.powi(first.max(0));
    let texel = if tilemap_resolution == 0 { coverage }
                else { coverage / tilemap_resolution as f32 };
    let step = light_dir.normalized() * (coverage * 0.5);
    (0..count).map(|i| PlacedTileMap {
        level: first,
        origin: snap_origin(near + step * i as f32, texel),
        coverage, texel_size: texel,
    }).collect()
}

/// Progressive update budget: how many dirty tilemaps to refresh this
/// frame so shadow updates amortise instead of hitching.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpdateBudget { pub max_views: usize, pub loops_done: u32 }
impl UpdateBudget {
    pub fn views_this_loop(&self, dirty: usize, views_per_tilemap: usize) -> usize {
        dirty.saturating_mul(views_per_tilemap.max(1)).min(self.max_views)
    }
    pub fn finished(&self, dirty: usize, loop_budget: u32) -> bool {
        dirty == 0 || self.loops_done >= loop_budget
    }
}

/// Whether an object should be drawn into shadow maps at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CasterFacts {
    pub hidden_for_shadow: bool,
    pub has_geometry: bool,
    pub bounds_overlap_tilemap: bool,
}
pub fn is_shadow_caster(f: CasterFacts) -> bool {
    !f.hidden_for_shadow && f.has_geometry && f.bounds_overlap_tilemap
}

/// LOD level for a caster of a given world size at a given texel size:
/// small casters only need coarse tiles.
pub fn caster_lod_level(caster_diameter: f32, texel_size: f32, max_lod: i32) -> i32 {
    if caster_diameter <= 0.0 || texel_size <= 0.0 { return max_lod; }
    let ratio = caster_diameter / texel_size;
    (ratio.log2().floor() as i32).clamp(0, max_lod)
}

/// Debug-draw descriptor: one wire box per placed tilemap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebugBox { pub origin: Vec3, pub half_extent: f32, pub level: i32 }
pub fn debug_boxes(placed: &[PlacedTileMap]) -> Vec<DebugBox> {
    placed.iter().map(|p| DebugBox {
        origin: p.origin, half_extent: p.coverage * 0.5, level: p.level,
    }).collect()
}

/// End-of-sync summary the module reports upward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowSyncSummary {
    pub tilemaps_placed: usize,
    pub tilemaps_dirty: usize,
    pub casters_considered: usize,
    pub casters_drawn: usize,
}
impl ShadowSyncSummary {
    pub fn cull_fraction(&self) -> f32 {
        if self.casters_considered == 0 { 0.0 }
        else { 1.0 - self.casters_drawn as f32 / self.casters_considered as f32 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cam() -> CameraFacts {
        CameraFacts { position: Vec3::ZERO, bound_center: Vec3::new(0.0, 0.0, -20.0),
                      bound_radius: 10.0, clip_near: 0.1, clip_far: 100.0,
                      is_perspective: true }
    }
    #[test]
    fn clipmap_levels_span_distance() {
        let (first, last) = clipmap_level_range(&cam(), 8);
        assert!(last > first);
        let placed = clipmap_tilemaps_distribution(&cam(), 2.0, 1024, 8);
        assert_eq!(placed.len(), (last - first) as usize);
        assert!(placed[1].coverage > placed[0].coverage);
    }
    #[test]
    fn snapping_aligns_to_texels() {
        assert_eq!(snap_origin(Vec3::new(1.3, 2.7, 0.0), 0.5), Vec3::new(1.0, 2.5, 0.0));
    }
    #[test]
    fn cascade_count_grows_with_range() {
        assert!(cascade_tilemap_count(100.0, 0, 2.0) > cascade_tilemap_count(10.0, 0, 2.0));
        let placed = cascade_tilemaps_distribution(&cam(), Vec3::new(0.0, 0.0, 1.0), 2.0, 1024, 6);
        assert!(!placed.is_empty() && placed.len() <= 6);
    }
    #[test]
    fn caster_filter_and_lod() {
        assert!(is_shadow_caster(CasterFacts { hidden_for_shadow: false,
            has_geometry: true, bounds_overlap_tilemap: true }));
        assert!(!is_shadow_caster(CasterFacts { hidden_for_shadow: true,
            has_geometry: true, bounds_overlap_tilemap: true }));
        assert_eq!(caster_lod_level(0.0, 1.0, 4), 4);
    }
}
