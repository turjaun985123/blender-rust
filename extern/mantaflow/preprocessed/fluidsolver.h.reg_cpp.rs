//! Generated registration unit for `fluidsolver.h`
//! (`fluidsolver.h.reg.cpp`): the Python-bridge registration table for
//! `FluidSolver` (class, methods, properties) as data.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fluidsolver.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";
/// One registered name: (class, member, kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration {
    pub class: &'static str,
    pub member: &'static str,
    pub kind: RegKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegKind { Class, Method, Property }
/// Upstream `PbRegister_file_6` table contents.
pub const REGISTRATIONS: &[Registration] = &[
    Registration { class: "FluidSolver", member: "Solver", kind: RegKind::Class },
    Registration { class: "FluidSolver", member: "getGridSize", kind: RegKind::Method },
    Registration { class: "FluidSolver", member: "printMemInfo", kind: RegKind::Method },
    Registration { class: "FluidSolver", member: "step", kind: RegKind::Method },
    Registration { class: "FluidSolver", member: "adaptTimestep", kind: RegKind::Method },
    Registration { class: "FluidSolver", member: "create", kind: RegKind::Method },
    Registration { class: "FluidSolver", member: "timestep", kind: RegKind::Property },
    Registration { class: "FluidSolver", member: "timeTotal", kind: RegKind::Property },
    Registration { class: "FluidSolver", member: "frame", kind: RegKind::Property },
    Registration { class: "FluidSolver", member: "cflCond", kind: RegKind::Property },
    Registration { class: "FluidSolver", member: "timestepMin", kind: RegKind::Property },
    Registration { class: "FluidSolver", member: "timestepMax", kind: RegKind::Property },
    Registration { class: "FluidSolver", member: "frameLength", kind: RegKind::Property },
    Registration { class: "FluidSolver", member: "timePerFrame", kind: RegKind::Property },
];
/// Look up a registration by class and member name.
pub fn lookup(class: &str, member: &str) -> Option<&'static Registration> {
    REGISTRATIONS.iter().find(|r| r.class == class && r.member == member)
}
pub fn members_of(class: &str, kind: RegKind) -> Vec<&'static str> {
    REGISTRATIONS.iter()
        .filter(|r| r.class == class && r.kind == kind)
        .map(|r| r.member).collect()
}
/// Upstream `PbRegister_file_6`: returns the table it would register.
pub fn pb_register_file_6() -> &'static [Registration] { REGISTRATIONS }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_lookup() {
        assert_eq!(lookup("FluidSolver", "step").unwrap().kind, RegKind::Method);
        assert_eq!(members_of("FluidSolver", RegKind::Property).len(), 8);
        assert!(lookup("FluidSolver", "nope").is_none());
        assert_eq!(pb_register_file_6().len(), REGISTRATIONS.len());
    }
}
