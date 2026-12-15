//! Python binding for MediumType: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_MediumType.cpp";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Method { pub name: &'static str, pub flags: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSet { pub name: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub hierarchy: &'static str,
    pub basetype: bool, pub methods: &'static [Method], pub getsets: &'static [GetSet],
    pub type_constants: &'static [(&'static str, i64)], pub registered_types: &'static [&'static str] }
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "MediumType", base: "int", hierarchy: "int > :class:`MediumType`", basetype: false,
    methods: &[], getsets: &[],
    type_constants: &[], registered_types: &["MediumType"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stroke medium values (Stroke::MediumType order); constants live on Stroke upstream,
/// this type only registers the int subtype itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum MediumType { DryMedium = 0, HumidMedium = 1, OpaqueMedium = 2 }
impl MediumType {
    pub fn from_value(v: i64) -> Option<Self> {
        match v { 0 => Some(Self::DryMedium), 1 => Some(Self::HumidMedium),
            2 => Some(Self::OpaqueMedium), _ => None }
    }
    pub fn value(self) -> i64 { self as i64 }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn medium_values() {
        assert_eq!(TYPE_DESCRIPTOR.name, "MediumType");
        assert_eq!(TYPE_DESCRIPTOR.base, "int");
        assert!(TYPE_DESCRIPTOR.type_constants.is_empty());
        assert_eq!(MediumType::from_value(2), Some(MediumType::OpaqueMedium));
        assert_eq!(MediumType::from_value(3), None);
    }
}
