//! Particle data for dupli instances: when a shader needs the particle
//! attribute, the originating particle (age, lifetime, transform, velocity)
//! is attached to the instance object.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/particles.cpp";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written-partial: depsgraph dupli/particle DNA are stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Particle {
    pub index: i32,
    pub age: f32,
    pub lifetime: f32,
    pub location: [f32; 3],
    pub rotation: [f32; 4],
    pub size: f32,
    pub velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BlenderParticle {
    pub time: f32,
    pub lifetime: f32,
    pub location: [f32; 3],
    pub rotation: [f32; 4],
    pub size: f32,
    pub velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct ParticleSystem {
    pub particles: Vec<Particle>,
    pub tagged_update: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ParticleObject {
    pub hide_on_missing_motion: bool,
    pub needs_particle_attribute: bool,
    pub geometry_modified: bool,
    pub particle_system: Option<usize>,
    pub particle_index: Option<usize>,
    pub particle_index_modified: bool,
}

pub struct DupliParticleInput<'a> {
    pub has_particle_system: bool,
    pub persistent_id: &'a [i32],
    pub particles: &'a [BlenderParticle],
    pub current_time: f32,
    pub first_use: bool,
    pub need_update: bool,
    pub object_manager_need_update: bool,
}

pub struct DupliParticleResult {
    pub handled: bool,
    pub tag_particle_modified: bool,
}

/// Returns whether the object received particle data. Child particles
/// (persistent index beyond the parent count) are not handled upstream.
pub fn sync_dupli_particle(
    input: &DupliParticleInput,
    object: &mut ParticleObject,
    psys: &mut ParticleSystem,
    psys_index: usize,
) -> DupliParticleResult {
    let none = DupliParticleResult { handled: false, tag_particle_modified: false };
    if !input.has_particle_system {
        return none;
    }
    object.hide_on_missing_motion = true;
    if !object.needs_particle_attribute {
        return none;
    }
    let index = input.persistent_id.first().copied().unwrap_or(0);
    if index < 0 || index as usize >= input.particles.len() {
        return none;
    }
    // No update needed: data already present and nothing changed.
    if !input.need_update && !object.geometry_modified
        && !input.object_manager_need_update
    {
        return DupliParticleResult { handled: true, tag_particle_modified: false };
    }
    if input.first_use {
        psys.particles.clear();
        psys.tagged_update = true;
    }
    let b_pa = &input.particles[index as usize];
    psys.particles.push(Particle {
        index,
        age: input.current_time - b_pa.time,
        lifetime: b_pa.lifetime,
        location: b_pa.location,
        rotation: b_pa.rotation,
        size: b_pa.size,
        velocity: b_pa.velocity,
        angular_velocity: b_pa.angular_velocity,
    });
    object.particle_system = Some(psys_index);
    object.particle_index = Some(psys.particles.len() - 1);
    DupliParticleResult {
        handled: true,
        tag_particle_modified: object.particle_index_modified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_and_child_rejection() {
        let particles = vec![BlenderParticle { time: 1.0, lifetime: 4.0,
            size: 0.5, ..Default::default() }];
        let mut object = ParticleObject { needs_particle_attribute: true,
            particle_index_modified: true, ..Default::default() };
        let mut psys = ParticleSystem::default();
        let input = DupliParticleInput { has_particle_system: true,
            persistent_id: &[0, 0], particles: &particles, current_time: 3.0,
            first_use: true, need_update: true, object_manager_need_update: false };
        let r = sync_dupli_particle(&input, &mut object, &mut psys, 0);
        assert!(r.handled && r.tag_particle_modified);
        assert!(object.hide_on_missing_motion);
        assert_eq!(psys.particles[0].age, 2.0);
        assert_eq!(object.particle_index, Some(0));

        let child = DupliParticleInput { persistent_id: &[7], ..input };
        assert!(!sync_dupli_particle(&child, &mut object, &mut psys, 0).handled);
    }
}
