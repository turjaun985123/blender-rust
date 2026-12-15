//! Generated registration unit for `grid4d.h.reg.cpp`
//! (`grid4d.h.reg.cpp.reg.cpp`): Python-bridge registration table
//! (classes, methods, enum values) as data.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/grid4d.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written";
pub const CLASSES: &[&str] = &[
    "Grid4Int",
    "Grid4Real",
    "Grid4Vec3",
    "Grid4Vec4",
    "Grid4d",
    "Grid4dBase",
    "PbClass",
];
pub const METHODS: &[&str] = &[
    "add",
    "addConst",
    "addScaled",
    "clamp",
    "clear",
    "copyFrom",
    "getMax",
    "getMaxAbs",
    "getMin",
    "getSize",
    "getSizeT",
    "getSizeX",
    "getSizeY",
    "getSizeZ",
    "is3D",
    "is4D",
    "load",
    "mult",
    "multConst",
    "printGrid",
    "save",
    "setBound",
    "setBoundNeumann",
    "setConst",
    "sub",
];
pub const ENUM_VALUES: &[&str] = &[
    ,
];
pub fn is_registered_class(name: &str) -> bool { CLASSES.contains(&name) }
pub fn is_registered_method(name: &str) -> bool { METHODS.contains(&name) }
pub fn is_registered_enum(name: &str) -> bool { ENUM_VALUES.contains(&name) }
/// Upstream `pb_register_file_8`: returns (classes, methods, enum values) it registers.
pub fn pb_register_file_8() -> (&'static [&'static str], &'static [&'static str],
                   &'static [&'static str])
{
    (CLASSES, METHODS, ENUM_VALUES)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_contents() {
        assert!(!CLASSES.is_empty() && !METHODS.is_empty());
        assert!(is_registered_method("add"));
        assert!(!is_registered_class("NoSuchClass"));
        let (c, m, e) = pb_register_file_8();
        assert_eq!(c.len(), CLASSES.len());
        assert_eq!(m.len(), METHODS.len());
        assert_eq!(e.len(), ENUM_VALUES.len());
    }
}
