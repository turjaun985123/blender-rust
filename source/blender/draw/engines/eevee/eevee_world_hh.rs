//! World interface: background, volume presence, sun disc parameters.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_world.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 134;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: world state and sun parameters mirrored; node-tree evaluation is a descriptor";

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

/// World shader facts resolved at sync time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldFacts {
    pub has_surface: bool,
    pub has_volume_scatter: bool,
    pub has_volume_absorption: bool,
    pub background_color: Vec3,
    pub background_strength: f32,
    pub sun_threshold: f32,
    pub sun_angle: f32,
    pub sun_shadow_max_resolution: f32,
    pub sun_shadow_filter_radius: f32,
    pub sun_shadow_jitter_overblur: f32,
    pub use_sun_shadow: bool,
    pub use_sun_shadow_jitter: bool,
}
impl Default for WorldFacts {
    fn default() -> Self {
        Self {
            has_surface: true, has_volume_scatter: false, has_volume_absorption: false,
            background_color: Vec3::splat(0.05), background_strength: 1.0,
            sun_threshold: 0.5, sun_angle: 0.009,
            sun_shadow_max_resolution: 2048.0, sun_shadow_filter_radius: 1.0,
            sun_shadow_jitter_overblur: 0.0,
            use_sun_shadow: true, use_sun_shadow_jitter: false,
        }
    }
}

/// The world as the engine tracks it between syncs.
#[derive(Clone, Debug, Default)]
pub struct World {
    pub facts: WorldFacts,
    pub ready: bool,
    pub use_studio_light: bool,
    pub lookdev_opacity: f32,
    pub lookdev_blur: f32,
}
impl World {
    pub fn sync(&mut self, facts: WorldFacts) {
        self.facts = facts;
        self.ready = true;
    }
    pub fn has_volume(&self) -> bool {
        self.facts.has_volume_scatter || self.facts.has_volume_absorption
    }
    pub fn has_volume_absorption(&self) -> bool { self.facts.has_volume_absorption }
    pub fn has_volume_scatter(&self) -> bool { self.facts.has_volume_scatter }
    pub fn is_ready(&self) -> bool { self.ready }
    pub fn sun_threshold(&self) -> f32 { self.facts.sun_threshold }
    pub fn sun_angle(&self) -> f32 { self.facts.sun_angle }
    pub fn sun_shadow_max_resolution(&self) -> f32 { self.facts.sun_shadow_max_resolution }
    pub fn sun_shadow_filter_radius(&self) -> f32 { self.facts.sun_shadow_filter_radius }
    pub fn sun_shadow_jitter_overblur(&self) -> f32 { self.facts.sun_shadow_jitter_overblur }
    pub fn use_sun_shadow(&self) -> bool { self.facts.use_sun_shadow }
    pub fn use_sun_shadow_jitter(&self) -> bool { self.facts.use_sun_shadow_jitter }
    /// Background opacity: studio-light (lookdev) mode can fade the
    /// background out; scene world is always fully opaque.
    pub fn background_opacity(&self) -> f32 {
        if self.use_studio_light { self.lookdev_opacity.clamp(0.0, 1.0) } else { 1.0 }
    }
    pub fn background_blur(&self) -> f32 {
        if self.use_studio_light { self.lookdev_blur.max(0.0) } else { 0.0 }
    }
    /// Effective background radiance before tone mapping.
    pub fn background_radiance(&self) -> Vec3 {
        self.facts.background_color * self.facts.background_strength
    }
    /// Volume sync is only needed when the world has a volume.
    pub fn sync_volume_needed(&self) -> bool { self.has_volume() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookdev_background_controls() {
        let mut w = World::default();
        assert_eq!(w.background_opacity(), 1.0);
        w.use_studio_light = true;
        w.lookdev_opacity = 0.25;
        w.lookdev_blur = 0.5;
        assert_eq!(w.background_opacity(), 0.25);
        assert_eq!(w.background_blur(), 0.5);
    }
    #[test]
    fn volume_presence() {
        let mut w = World::default();
        assert!(!w.has_volume());
        w.sync(WorldFacts { has_volume_scatter: true, ..WorldFacts::default() });
        assert!(w.has_volume() && w.sync_volume_needed() && w.is_ready());
    }
}
