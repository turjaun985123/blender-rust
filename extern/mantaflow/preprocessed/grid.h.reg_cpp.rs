//! Generated registration unit for `grid.h.reg.cpp`
//! (`grid.h.reg.cpp.reg.cpp`): Python-bridge registration table
//! (classes, methods, enum values) as data.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/grid.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 260;
pub const STATUS: &str = "written";
pub const CLASSES: &[&str] = &[
    "FlagGrid",
    "Grid",
    "GridBase",
    "IntGrid",
    "MACGrid",
    "PbClass",
    "RealGrid",
    "VecGrid",
];
pub const METHODS: &[&str] = &[
    "add",
    "addConst",
    "addScaled",
    "clamp",
    "clear",
    "copyFrom",
    "countCells",
    "fillGrid",
    "getDataPointer",
    "getGridType",
    "getL1",
    "getL2",
    "getMax",
    "getMaxAbs",
    "getMin",
    "getSize",
    "getSizeT",
    "getSizeX",
    "getSizeY",
    "getSizeZ",
    "getStrideT",
    "initDomain",
    "is3D",
    "is4D",
    "join",
    "load",
    "mult",
    "multConst",
    "permuteAxes",
    "permuteAxesCopyToGrid",
    "printGrid",
    "safeDivide",
    "save",
    "setBound",
    "setBoundMAC",
    "setBoundNeumann",
    "setConst",
    "setName",
    "stomp",
    "sub",
    "updateFromLevelset",
];
pub const ENUM_VALUES: &[&str] = &[
    "CellType_TypeEmpty",
    "CellType_TypeFluid",
    "CellType_TypeInflow",
    "CellType_TypeNone",
    "CellType_TypeObstacle",
    "CellType_TypeOpen",
    "CellType_TypeOutflow",
    "CellType_TypeReserved",
    "CellType_TypeStick",
    "GridType_TypeFlags",
    "GridType_TypeInt",
    "GridType_TypeLevelset",
    "GridType_TypeMAC",
    "GridType_TypeNone",
    "GridType_TypeReal",
    "GridType_TypeVec3",
];
pub fn is_registered_class(name: &str) -> bool { CLASSES.contains(&name) }
pub fn is_registered_method(name: &str) -> bool { METHODS.contains(&name) }
pub fn is_registered_enum(name: &str) -> bool { ENUM_VALUES.contains(&name) }
/// Upstream `pb_register_file_7`: returns (classes, methods, enum values) it registers.
pub fn pb_register_file_7() -> (&'static [&'static str], &'static [&'static str],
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
        let (c, m, e) = pb_register_file_7();
        assert_eq!(c.len(), CLASSES.len());
        assert_eq!(m.len(), METHODS.len());
        assert_eq!(e.len(), ENUM_VALUES.len());
    }
}
