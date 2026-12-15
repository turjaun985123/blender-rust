//! World implementation: default/scene world choice, sun disc extraction.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_world.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 175;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: world selection and sun extraction planning mirrored; background capture rendering is a descriptor";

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

/// Which world source a frame uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldSource { Scene, Default, StudioLight }

/// Decide the world source: lookdev uses studio lights, a scene
/// without a world falls back to the default grey world so materials
/// still get image-based lighting.
pub fn world_source_get(has_scene_world: bool, use_studio_light: bool) -> WorldSource {
    if use_studio_light { WorldSource::StudioLight }
    else if has_scene_world { WorldSource::Scene }
    else { WorldSource::Default }
}

/// Default world: neutral grey, moderate strength.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefaultWorld { pub color: Vec3, pub strength: f32 }
pub fn default_world_get() -> DefaultWorld {
    DefaultWorld { color: Vec3::splat(0.05), strength: 1.0 }
}

/// A bright spot in the captured background that qualifies as a sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunCandidate {
    pub direction: Vec3,
    pub radiance: Vec3,
    pub angular_radius: f32,
}
impl SunCandidate {
    pub fn luminance(&self) -> f32 {
        self.radiance.x * 0.2126 + self.radiance.y * 0.7152 + self.radiance.z * 0.0722
    }
}

/// Extract suns from background samples: anything brighter than the
/// threshold becomes a directional light with shadows, so HDR skies
/// cast proper sun shadows instead of only ambient light.
pub fn extract_suns(samples: &[SunCandidate], threshold: f32, max_suns: usize) -> Vec<SunCandidate> {
    let mut suns: Vec<SunCandidate> = samples.iter().copied()
        .filter(|s| s.luminance() > threshold.max(0.0))
        .collect();
    suns.sort_by(|a, b| b.luminance().partial_cmp(&a.luminance())
        .unwrap_or(std::cmp::Ordering::Equal));
    suns.truncate(max_suns);
    suns
}

/// Sun shadow resolution chosen from the sun's angular size: smaller
/// suns need sharper (higher resolution) shadow maps.
pub fn sun_shadow_resolution(angular_radius: f32, max_resolution: f32) -> u32 {
    if angular_radius <= 0.0 { return max_resolution as u32; }
    let wanted = (0.01 / angular_radius * 512.0).clamp(64.0, max_resolution.max(64.0));
    // Round down to a power of two for the tilemap pool.
    let mut res = 64u32;
    while (res * 2) as f32 <= wanted { res *= 2; }
    res
}

/// Background capture plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldSyncPlan {
    pub capture_background: bool,
    pub extract_suns: bool,
    pub sync_volume: bool,
    pub source: WorldSource,
}
pub fn sync_plan(
    has_scene_world: bool,
    use_studio_light: bool,
    has_volume: bool,
    world_changed: bool,
    use_sun_shadow: bool,
) -> WorldSyncPlan {
    WorldSyncPlan {
        capture_background: world_changed,
        extract_suns: world_changed && use_sun_shadow,
        sync_volume: has_volume,
        source: world_source_get(has_scene_world, use_studio_light),
    }
}

/// Background sample in a direction: colour scaled by strength and
/// faded by lookdev opacity.
pub fn background_sample(color: Vec3, strength: f32, opacity: f32) -> Vec3 {
    color * (strength * opacity.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_selection() {
        assert_eq!(world_source_get(true, false), WorldSource::Scene);
        assert_eq!(world_source_get(false, false), WorldSource::Default);
        assert_eq!(world_source_get(true, true), WorldSource::StudioLight);
    }
    #[test]
    fn sun_extraction_threshold_and_cap() {
        let samples = vec![
            SunCandidate { direction: Vec3::new(0.0,0.0,1.0), radiance: Vec3::splat(10.0), angular_radius: 0.01 },
            SunCandidate { direction: Vec3::new(1.0,0.0,0.0), radiance: Vec3::splat(0.1), angular_radius: 0.01 },
            SunCandidate { direction: Vec3::new(0.0,1.0,0.0), radiance: Vec3::splat(5.0), angular_radius: 0.01 },
        ];
        let suns = extract_suns(&samples, 0.5, 1);
        assert_eq!(suns.len(), 1);
        assert_eq!(suns[0].radiance, Vec3::splat(10.0));
    }
    #[test]
    fn shadow_resolution_power_of_two() {
        let r = sun_shadow_resolution(0.009, 2048.0);
        assert!(r.is_power_of_two() && r <= 2048);
        assert!(sun_shadow_resolution(0.001, 2048.0) >= r);
    }
}
