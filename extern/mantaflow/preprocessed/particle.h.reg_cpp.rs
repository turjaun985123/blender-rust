//! Python registration for particle classes (MantaFlow
//! `particle.h.reg.cpp`, preprocessor-generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/particle.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 442;
pub const STATUS: &str = "written-partial: CPython PbRegister wrapper bodies unported; registry table ported";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredMember { pub name: &'static str, pub kind: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug)]
pub struct RegisteredClass {
    pub name: &'static str, pub base: &'static str,
    pub members: &'static [RegisteredMember], pub methods: &'static [&'static str],
}
const fn m(name: &'static str, kind: &'static str) -> RegisteredMember {
    RegisteredMember { name, kind, writable: true }
}
const PARTICLE_BASE_MEMBERS: &[RegisteredMember] = &[
    m("pos", "PdataVec3"), m("flag", "PdataInt"),
];
const BASIC_MEMBERS: &[RegisteredMember] = &[
    m("pos", "PdataVec3"), m("vel", "PdataVec3"), m("flag", "PdataInt"),
];
const INDEX_MEMBERS: &[RegisteredMember] = &[
    m("pos", "PdataVec3"), m("sourceIndex", "PdataInt"), m("flag", "PdataInt"),
];
/// Classes published by upstream `PbRegister_file_10`.
pub const REGISTERED: &[RegisteredClass] = &[
    RegisteredClass { name: "ParticleDataBase", base: "PbClass", members: &[],
        methods: &["getSizeSlow", "addEntry", "clampMin", "clampMax"] },
    RegisteredClass { name: "ParticleBase", base: "PbClass",
        members: PARTICLE_BASE_MEMBERS,
        methods: &["addBuffered", "clear", "kill", "compress",
                   "insertBufferedParticles", "clone", "infoString",
                   "registerPdataReal", "registerPdataVec3", "registerPdataInt",
                   "getPosPdata", "setPosPdata", "transformPositions",
                   "advectInGrid", "projectOutside", "projectOutOfBnd"] },
    RegisteredClass { name: "BasicParticleSystem", base: "ParticleBase",
        members: BASIC_MEMBERS,
        methods: &["add", "writeParticlesText", "printParts", "save", "load"] },
    RegisteredClass { name: "ParticleIndexSystem", base: "ParticleBase",
        members: INDEX_MEMBERS, methods: &["add", "getSourceIndex"] },
    RegisteredClass { name: "PdataReal", base: "ParticleDataBase", members: &[],
        methods: &["get", "set", "clampMin", "clampMax"] },
    RegisteredClass { name: "PdataVec3", base: "ParticleDataBase", members: &[],
        methods: &["get", "set", "clampMin", "clampMax"] },
    RegisteredClass { name: "PdataInt", base: "ParticleDataBase", members: &[],
        methods: &["get", "set"] },
];
pub fn register_file_10() -> &'static [RegisteredClass] { REGISTERED }
pub fn find_class(name: &str) -> Option<&'static RegisteredClass> {
    REGISTERED.iter().find(|c| c.name == name)
}
pub fn has_method(class: &str, method: &str) -> bool {
    find_class(class).map(|c| c.methods.contains(&method)).unwrap_or(false)
}
/// Inheritance walk over the registry (single inheritance, as upstream).
pub fn is_subclass(class: &str, ancestor: &str) -> bool {
    let mut cur = class;
    for _ in 0..16 {
        if cur == ancestor { return true; }
        match find_class(cur) { Some(c) => cur = c.base, None => return false }
    }
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registry_and_inheritance() {
        assert_eq!(register_file_10().len(), 7);
        assert!(is_subclass("BasicParticleSystem", "ParticleBase"));
        assert!(is_subclass("PdataVec3", "ParticleDataBase"));
        assert!(!is_subclass("ParticleBase", "BasicParticleSystem"));
        assert!(has_method("ParticleBase", "compress"));
        assert!(!has_method("PdataInt", "clampMin"));
    }
}
