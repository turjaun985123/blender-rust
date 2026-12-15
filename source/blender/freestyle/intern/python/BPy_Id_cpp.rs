//! Python binding for Id: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Id.cpp";
pub const ORIGINAL_LINES: u32 = 217;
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
    name: "Id", base: "object", hierarchy: "", basetype: true,
    methods: &[], getsets: &[GetSet { name: "first", writable: true }, GetSet { name: "second", writable: true }],
    type_constants: &[], registered_types: &["Id"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stand-in for the wrapped `Id` (two ints; copy or first/second construction).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id { pub first: i32, pub second: i32 }
impl Id {
    pub fn new(first: i32, second: i32) -> Self { Self { first, second } }
    pub fn from_brother(brother: Id) -> Self { brother }
    /// Rich comparison: only equality/ordering on (first, second) is supported.
    pub fn rich_compare(&self, other: &Id, op: &str) -> Result<bool, String> {
        Ok(match op { "==" => self == other, "!=" => self != other,
            "<" => self < other, "<=" => self <= other, ">" => self > other, ">=" => self >= other,
            _ => return Err("invalid argument(s)".to_string()) })
    }
    pub fn set_first(&mut self, v: i64) -> Result<(), String> {
        self.first = i32::try_from(v).map_err(|_| "value must be an integer".to_string())?; Ok(()) }
    pub fn set_second(&mut self, v: i64) -> Result<(), String> {
        self.second = i32::try_from(v).map_err(|_| "value must be an integer".to_string())?; Ok(()) }
    pub fn repr(&self) -> String { format!("Id({}, {})", self.first, self.second) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn id_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "Id");
        let mut id = Id::default(); assert_eq!((id.first, id.second), (0, 0));
        id.set_first(3).unwrap(); id.set_second(4).unwrap();
        assert!(id.rich_compare(&Id::new(3, 4), "==").unwrap());
        assert!(id.rich_compare(&Id::new(3, 5), "<").unwrap());
        assert!(id.set_first(i64::MAX).is_err());
        assert_eq!(Id::from_brother(id), id);
    }
}
