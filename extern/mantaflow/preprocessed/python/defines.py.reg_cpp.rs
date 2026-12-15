//! Rust port of `extern/mantaflow/preprocessed/python/defines.py.reg.cpp`.
//! Third-party: MantaFlow fluid solver framework (Tobias Pfaff, Nils Thuerey),
//! Apache License 2.0. The original registers the embedded Python source of
//! defines.py with the Pb registry under the name "python/defines.py";
//! `PbRegister_file_0` only keeps that registration alive.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/python/defines.py.reg.cpp";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

/// Registry key under which the embedded script is stored.
pub const REGISTERED_NAME: &str = "python/defines.py";

/// One `name = value` integer constant from the embedded script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Define { pub name: &'static str, pub value: i64 }

const fn d(name: &'static str, value: i64) -> Define { Define { name, value } }

/// Integer constants defined by the embedded defines.py source, in order.
/// (Aliases Real=float, false/true, Vec3=vec3, Vec4=vec4, Vec3Grid=VecGrid
/// are name aliases, listed in `ALIASES`.)
pub const DEFINES: &[Define] = &[
    d("FlagFluid", 1), d("FlagObstacle", 2), d("FlagEmpty", 4), d("FlagInflow", 8),
    d("FlagOutflow", 16), d("FlagStick", 64), d("FlagReserved", 256),
    d("TypeFluid", 1), d("TypeObstacle", 2), d("TypeEmpty", 4), d("TypeInflow", 8),
    d("TypeOutflow", 16), d("TypeStick", 64), d("TypeReserved", 256),
    d("IntEuler", 0), d("IntRK2", 1), d("IntRK4", 2),
    d("PcNone", 0), d("PcMIC", 1), d("PcMGDynamic", 2), d("PcMGStatic", 3),
    d("PtypeSpray", 2), d("PtypeBubble", 4), d("PtypeFoam", 8), d("PtypeTracer", 16),
    d("Compression_None", 0), d("Compression_Zip", 1), d("Compression_Blosc", 2),
    d("Precision_Full", 0), d("Precision_Half", 1), d("Precision_Mini", 2),
];

/// Name aliases from the embedded script: (python name, target name).
pub const ALIASES: &[(&str, &str)] = &[
    ("Real", "float"), ("false", "False"), ("true", "True"),
    ("Vec3", "vec3"), ("Vec4", "vec4"), ("Vec3Grid", "VecGrid"),
];

/// Look up a registered integer define by name.
pub fn lookup(name: &str) -> Option<i64> {
    DEFINES.iter().find(|x| x.name == name).map(|x| x.value)
}

/// Port of `PbRegister_file_0`: in C++ it only references the static
/// registration so the linker keeps it. Here it returns the registration
/// record (name + define count) for the caller's registry.
pub fn pb_register_file_0() -> (&'static str, usize) {
    (REGISTERED_NAME, DEFINES.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defines_lookup() {
        assert_eq!(lookup("FlagStick"), Some(64));
        assert_eq!(lookup("PtypeFoam"), Some(8));
        assert_eq!(lookup("Nope"), None);
        assert_eq!(pb_register_file_0().0, "python/defines.py");
    }
}
