//! Python registration for levelset.h (MantaFlow `levelset.h.reg.cpp`,
//! preprocessor-generated). Third-party: MantaFlow, Apache License 2.0.
//! No verbatim upstream code; the registry table is data, not the Pb glue.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/levelset.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredClass { pub name: &'static str, pub base: &'static str,
    pub methods: &'static [&'static str] }
pub const LEVELSET_GRID: RegisteredClass = RegisteredClass {
    name: "LevelsetGrid", base: "Grid<Real>",
    methods: &["LevelsetGrid", "reinitMarching", "createMesh", "join",
               "subtract", "initFromFlags", "fillHoles", "floodFill"],
};
/// Upstream `PbRegister_file_11` (registrations _R_11.._R_19).
pub fn register_file_11() -> &'static [RegisteredClass] { &[LEVELSET_GRID] }
pub fn find_method(name: &str) -> Option<usize> {
    LEVELSET_GRID.methods.iter().position(|m| *m == name)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn registry_shape() {
        let r = register_file_11();
        assert_eq!(r.len(), 1); assert_eq!(r[0].base, "Grid<Real>");
        assert_eq!(r[0].methods.len(), 8);
        assert_eq!(find_method("floodFill"), Some(7));
        assert!(find_method("nope").is_none());
    } }
