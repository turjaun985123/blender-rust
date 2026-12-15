//! Particle instance modifier regression spec.
pub const ORIGINAL_PATH: &str = "tests/python/physics_particle_instance.py";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: particle instancing replaced by spec record referencing Cube";
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleInstanceSpec { pub name: &'static str,
    pub test_object: &'static str, pub expected_object: &'static str,
    pub modifier_name: &'static str, pub instance_object: &'static str,
    pub threshold: f64 }
pub const TESTS: &[ParticleInstanceSpec] = &[
    ParticleInstanceSpec { name: "ParticleInstanceSimple",
        test_object: "testParticleInstance",
        expected_object: "expectedParticleInstance",
        modifier_name: "ParticleInstance", instance_object: "Cube",
        threshold: 1e-3 },
];
pub const MODIFIER_TYPE: &str = "PARTICLE_INSTANCE";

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
    #[test] fn particle_instance_spec() {
        assert_eq!(TESTS[0].instance_object, "Cube");
        assert_eq!(TESTS[0].threshold, 1e-3);
        assert_eq!(main_mode(&["--run-all-tests".into()]), Some((true, None)));
    }
}
