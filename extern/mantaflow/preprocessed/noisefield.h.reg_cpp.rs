//! Python registration for wavelet noise field (MantaFlow
//! `noisefield.h.reg.cpp`, preprocessor-generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/noisefield.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredMember { pub name: &'static str, pub kind: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug)]
pub struct RegisteredClass {
    pub name: &'static str, pub base: &'static str,
    pub members: &'static [RegisteredMember], pub methods: &'static [&'static str],
}
const MEMBERS: &[RegisteredMember] = &[
    RegisteredMember { name: "posOffset", kind: "Vec3", writable: true },
    RegisteredMember { name: "posScale", kind: "Vec3", writable: true },
    RegisteredMember { name: "valOffset", kind: "Real", writable: true },
    RegisteredMember { name: "valScale", kind: "Real", writable: true },
    RegisteredMember { name: "clamp", kind: "bool", writable: true },
    RegisteredMember { name: "clampNeg", kind: "Real", writable: true },
    RegisteredMember { name: "clampPos", kind: "Real", writable: true },
    RegisteredMember { name: "timeAnim", kind: "Real", writable: true },
];
pub const WAVELET_NOISE_FIELD: RegisteredClass = RegisteredClass {
    name: "WaveletNoiseField", base: "PbClass", members: MEMBERS,
    methods: &["evaluate", "evaluateVec", "evaluateCurl"],
};
/// Upstream `PbRegister_file_13`.
pub fn register_file_13() -> &'static [RegisteredClass] { &[WAVELET_NOISE_FIELD] }
pub fn find_member(name: &str) -> Option<&'static RegisteredMember> {
    MEMBERS.iter().find(|m| m.name == name)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registry_shape() {
        let r = register_file_13();
        assert_eq!(r.len(), 1); assert_eq!(r[0].members.len(), 8);
        assert!(find_member("clampPos").unwrap().writable);
        assert!(find_member("nope").is_none());
    }
}
