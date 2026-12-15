//! Legacy texture UV: empty UV name falls back to the active UV map, one hair exists.
pub const ORIGINAL_PATH: &str = "tests/python/physics_particle_legacy_texture_uv.py";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: evaluated particle system replaced by stand-in particle list";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle { pub is_exist: bool }
#[derive(Clone, Debug)]
pub struct ParticleObject { pub name: String, pub particles: Vec<Particle> }
pub const OBJECT_NAME: &str = "testParticleLegacyTextureUV";
/// Exit-code style check from main(): frame 1, evaluated object,
/// exactly one deterministic parent hair particle and it must exist.
pub fn check(obj: &ParticleObject) -> Result<(), String> {
    if obj.particles.len() != 1 {
        return Err(format!(
            "Expected exactly one deterministic parent hair particle, got {}",
            obj.particles.len()));
    }
    let existing = obj.particles.iter().filter(|p| p.is_exist).count();
    if existing != 1 {
        return Err(format!(
            "Expected the empty legacy texture UV name to use the active UV map, \
             got {existing} existing particles"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn single_existing_particle_passes() {
        let obj = ParticleObject { name: OBJECT_NAME.into(),
            particles: vec![Particle { is_exist: true }] };
        assert!(check(&obj).is_ok());
    }
    #[test] fn missing_or_extra_particles_fail() {
        let none = ParticleObject { name: OBJECT_NAME.into(),
            particles: vec![Particle { is_exist: false }] };
        assert!(check(&none).unwrap_err().contains("active UV map"));
        let two = ParticleObject { name: OBJECT_NAME.into(),
            particles: vec![Particle { is_exist: true },
                            Particle { is_exist: true }] };
        assert!(check(&two).unwrap_err().contains("exactly one"));
    }
}
