//! Particle system (object render type) regression spec.
pub const ORIGINAL_PATH: &str = "tests/python/physics_particle_system.py";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: particle simulation replaced by spec record referencing Cube";
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSystemSpec { pub name: &'static str,
    pub test_object: &'static str, pub expected_object: &'static str,
    pub modifier_name: &'static str, pub render_type: &'static str,
    pub instance_object: &'static str, pub frame_end: i32,
    pub threshold: f64 }
pub const TESTS: &[ParticleSystemSpec] = &[
    ParticleSystemSpec { name: "ParticleSystemTest",
        test_object: "testParticleSystem", expected_object: "expParticleSystem",
        modifier_name: "Particles", render_type: "OBJECT",
        instance_object: "Cube", frame_end: 20, threshold: 1e-3 },
];
pub const MODIFIER_TYPE: &str = "PARTICLE_SYSTEM";

pub fn main_mode(argv: &[String]) -> Option<(bool, Option<String>)> {
    // (do_compare, single test name): --run-all-tests compares,
    // --run-test <name> is visualization only.
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--run-all-tests" => return Some((true, None)),
            "--run-test" => return Some((false, argv.get(i + 1).cloned())),
            _ => i += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn particle_system_spec() {
        assert_eq!(TESTS[0].render_type, "OBJECT");
        assert_eq!(TESTS[0].frame_end, 20);
        assert_eq!(main_mode(&["--run-all-tests".into()]), Some((true, None)));
    }
}
