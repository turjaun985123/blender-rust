//! Python registration for mesh.h (MantaFlow `mesh.h.reg.cpp`,
//! preprocessor-generated). Third-party: MantaFlow, Apache License 2.0.
//! No verbatim upstream code; registry tables are data, not the Pb glue.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/mesh.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 239;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredClass { pub name: &'static str, pub base: &'static str,
    pub alias: Option<&'static str>, pub methods: &'static [&'static str] }
const MESH_METHODS: &[&str] = &["Mesh", "clear", "fromShape", "advectInGrid",
    "scale", "offset", "rotate", "computeVelocity", "load", "save",
    "computeLevelset", "getLevelset", "applyMeshToGrid",
    "getNodesDataPointer", "getTrisDataPointer", "create"];
/// MeshDataImpl<int> only: also registers setConstIntFlag + getDataPointer.
const MDATA_INT_METHODS: &[&str] = &["MeshDataImpl", "clear", "setSource",
    "setConst", "setConstRange", "copyFrom", "add", "sub", "addConst",
    "addScaled", "mult", "multConst", "safeDiv", "clamp", "clampMin",
    "clampMax", "getMaxAbs", "getMax", "getMin", "sum", "sumSquare",
    "sumMagnitude", "setConstIntFlag", "printMdata", "save", "load",
    "getDataPointer"];
const MDATA_REAL_METHODS: &[&str] = &["MeshDataImpl", "clear", "setSource",
    "setConst", "setConstRange", "copyFrom", "add", "sub", "addConst",
    "addScaled", "mult", "multConst", "safeDiv", "clamp", "clampMin",
    "clampMax", "getMaxAbs", "getMax", "getMin", "sum", "sumSquare",
    "sumMagnitude", "printMdata", "save", "load", "getDataPointer"];
/// Vec3 flavour registers neither setConstIntFlag nor getDataPointer.
const MDATA_VEC3_METHODS: &[&str] = &["MeshDataImpl", "clear", "setSource",
    "setConst", "setConstRange", "copyFrom", "add", "sub", "addConst",
    "addScaled", "mult", "multConst", "safeDiv", "clamp", "clampMin",
    "clampMax", "getMaxAbs", "getMax", "getMin", "sum", "sumSquare",
    "sumMagnitude", "printMdata", "save", "load"];
pub const CLASSES: &[RegisteredClass] = &[
    RegisteredClass { name: "Mesh", base: "PbClass", alias: None,
        methods: MESH_METHODS },
    RegisteredClass { name: "MeshDataBase", base: "PbClass", alias: None,
        methods: &["MeshDataBase"] },
    RegisteredClass { name: "MeshDataImpl<int>", base: "MeshDataBase",
        alias: Some("MdataInt"), methods: MDATA_INT_METHODS },
    RegisteredClass { name: "MeshDataImpl<Real>", base: "MeshDataBase",
        alias: Some("MdataReal"), methods: MDATA_REAL_METHODS },
    RegisteredClass { name: "MeshDataImpl<Vec3>", base: "MeshDataBase",
        alias: Some("MdataVec3"), methods: MDATA_VEC3_METHODS },
];
/// Upstream `PbRegister_file_9` (registrations _R_9.._R_113).
pub fn register_file_9() -> &'static [RegisteredClass] { CLASSES }
pub fn find_class(name: &str) -> Option<&'static RegisteredClass> {
    CLASSES.iter().find(|c| c.name == name || c.alias == Some(name))
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn registry_shape() {
        let r = register_file_9();
        assert_eq!(r.len(), 5);
        assert_eq!(find_class("MdataReal").unwrap().name, "MeshDataImpl<Real>");
        assert!(find_class("Mesh").unwrap().methods.contains(&"advectInGrid"));
        assert!(!find_class("MdataVec3").unwrap().methods.contains(&"getDataPointer"));
        assert!(find_class("nope").is_none());
    } }
