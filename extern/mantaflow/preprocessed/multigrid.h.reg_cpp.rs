//! Python registration for multigrid.h (MantaFlow `multigrid.h.reg.cpp`,
//! preprocessor-generated). Third-party: MantaFlow, Apache License 2.0.
//! Upstream registers nothing: the multigrid solver is internal-only.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/multigrid.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredClass { pub name: &'static str, pub base: &'static str,
    pub methods: &'static [&'static str] }
/// Upstream `PbRegister_file_4`: empty body, no classes registered.
pub fn register_file_4() -> &'static [RegisteredClass] { &[] }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn empty_registry() { assert!(register_file_4().is_empty()); } }
