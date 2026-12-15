//! Rust mirror of upstream `intern/cycles/scene/particles.h`.
//! Particle record, particle-system node and manager declaration surface.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/particles.h";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

/// One particle (`Particle` upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Particle {
    pub index: i32,
    pub age: f32,
    pub lifetime: f32,
    pub location: Float3,
    pub rotation: Float4,
    pub size: f32,
    pub velocity: Float3,
    pub angular_velocity: Float3,
}

pub const PARTICLE_SYSTEM_NODE_TYPE: &str = "particle_system";

/// `ParticleSystem` node: owns the particle array, has no sockets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleSystem {
    pub name: String,
    pub particles: Vec<Particle>,
}
impl ParticleSystem {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { PARTICLE_SYSTEM_NODE_TYPE }
}

/// Manager declaration; behaviour in the `.cpp` mirror.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParticleSystemManager { pub need_update: bool }
impl Default for ParticleSystemManager {
    fn default() -> Self { Self { need_update: true } }
}
impl ParticleSystemManager {
    pub fn new() -> Self { Self::default() }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool { self.need_update }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manager_starts_dirty() {
        let mut m = ParticleSystemManager::new();
        assert!(m.need_update());
        m.need_update = false;
        m.tag_update();
        assert!(m.need_update());
    }
    #[test]
    fn defaults() {
        let ps = ParticleSystem::new();
        assert!(ps.particles.is_empty());
        assert_eq!(ps.node_type_name(), "particle_system");
    }
}
