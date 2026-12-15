//! Rust mirror of upstream `intern/cycles/scene/particles.cpp`.
//! Packing particle systems into the kernel array; index 0 is a dummy
//! particle so shader particle-info lookups stay valid with no data.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/particles.cpp";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written";
pub const NODE_TYPE_NAME: &str = "particle_system";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl From<Float3> for Float4 {
    fn from(v: Float3) -> Self { Self { x: v.x, y: v.y, z: v.z, w: 0.0 } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Particle {
    pub index: i32, pub age: f32, pub lifetime: f32,
    pub location: Float3, pub rotation: Float4, pub size: f32,
    pub velocity: Float3, pub angular_velocity: Float3,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleSystem { pub particles: Vec<Particle> }
impl ParticleSystem {
    pub fn tag_update(&self, manager: &mut ParticleSystemManager) { manager.tag_update(); }
}

/// Kernel-side packed particle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelParticle {
    pub index: i32, pub age: f32, pub lifetime: f32, pub size: f32,
    pub rotation: Float4, pub location: Float4,
    pub velocity: Float4, pub angular_velocity: Float4,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceParticles {
    pub particles: Vec<KernelParticle>,
    pub copy_to_device_requested: bool,
    pub freed: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub cancelled: bool,
    pub status: Vec<(String, String)>,
}
impl Progress {
    pub fn set_status(&mut self, a: &str, b: &str) {
        self.status.push((a.to_string(), b.to_string()));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParticleSystemManager { need_update: bool }
impl Default for ParticleSystemManager {
    fn default() -> Self { Self { need_update: true } }
}
impl ParticleSystemManager {
    pub fn new() -> Self { Self::default() }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool { self.need_update }

    /// Pack after one dummy; cancel mid-pack returns without device copy.
    pub fn device_update_particles(&self, dscene: &mut DeviceParticles,
        systems: &[ParticleSystem], progress: &Progress) {
        let n = 1 + systems.iter().map(|s| s.particles.len()).sum::<usize>();
        dscene.particles = vec![KernelParticle::default(); n];
        dscene.freed = false;
        let mut i = 1usize;
        for system in systems {
            for pa in &system.particles {
                dscene.particles[i] = KernelParticle {
                    index: pa.index, age: pa.age, lifetime: pa.lifetime,
                    size: pa.size, rotation: pa.rotation,
                    location: pa.location.into(), velocity: pa.velocity.into(),
                    angular_velocity: pa.angular_velocity.into(),
                };
                i += 1;
                if progress.cancelled { return; }
            }
        }
        dscene.copy_to_device_requested = true;
    }

    pub fn device_update(&mut self, dscene: &mut DeviceParticles,
        systems: &[ParticleSystem], progress: &mut Progress) {
        if !self.need_update() { return; }
        self.device_free(dscene);
        progress.set_status("Updating Particle Systems", "Copying Particles to device");
        self.device_update_particles(dscene, systems, progress);
        if progress.cancelled { return; }
        self.need_update = false;
    }

    pub fn device_free(&self, dscene: &mut DeviceParticles) {
        dscene.particles.clear();
        dscene.copy_to_device_requested = false;
        dscene.freed = true;
    }
}

/// First packed index per system (dummy at 0, first system at 1).
pub fn particle_offsets(systems: &[ParticleSystem]) -> Vec<usize> {
    let mut offsets = Vec::with_capacity(systems.len());
    let mut next = 1usize;
    for system in systems {
        offsets.push(next);
        next += system.particles.len();
    }
    offsets
}

#[cfg(test)]
mod tests {
    use super::*;
    fn particle(index: i32) -> Particle {
        Particle { index, age: 1.0, lifetime: 2.0,
            location: Float3 { x: 1.0, y: 2.0, z: 3.0 }, size: 0.5,
            ..Default::default() }
    }
    #[test]
    fn dummy_first_then_packed() {
        let systems = vec![
            ParticleSystem { particles: vec![particle(10), particle(11)] },
            ParticleSystem { particles: vec![particle(20)] },
        ];
        let mut mgr = ParticleSystemManager::new();
        let mut dev = DeviceParticles::default();
        let mut progress = Progress::default();
        mgr.device_update(&mut dev, &systems, &mut progress);
        assert_eq!(dev.particles.len(), 4);
        assert_eq!(dev.particles[0], KernelParticle::default());
        assert_eq!(dev.particles[1].index, 10);
        assert_eq!(dev.particles[3].index, 20);
        assert!(dev.copy_to_device_requested);
        assert!(!mgr.need_update());
        assert_eq!(particle_offsets(&systems), vec![1, 3]);
    }
    #[test]
    fn clean_noop_and_cancel_keeps_dirty() {
        let systems = vec![ParticleSystem { particles: vec![particle(1)] }];
        let mut mgr = ParticleSystemManager::new();
        mgr.need_update = false;
        let mut dev = DeviceParticles::default();
        let mut progress = Progress::default();
        mgr.device_update(&mut dev, &systems, &mut progress);
        assert!(dev.particles.is_empty());
        mgr.tag_update();
        progress.cancelled = true;
        mgr.device_update(&mut dev, &systems, &mut progress);
        assert!(mgr.need_update());
        assert!(!dev.copy_to_device_requested);
    }
}
