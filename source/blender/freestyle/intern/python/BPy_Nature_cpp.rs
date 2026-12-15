//! Python binding for Nature: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Nature.cpp";
pub const ORIGINAL_LINES: u32 = 265;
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
    name: "Nature", base: "int", hierarchy: "int > :class:`Nature`", basetype: false,
    methods: &[], getsets: &[],
    type_constants: &[("POINT", 0), ("S_VERTEX", 1), ("VIEW_VERTEX", 2), ("NON_T_VERTEX", 4), ("T_VERTEX", 8), ("CUSP", 16), ("NO_FEATURE", 0), ("SILHOUETTE", 1), ("BORDER", 2), ("CREASE", 4), ("RIDGE", 8), ("VALLEY", 16), ("SUGGESTIVE_CONTOUR", 32), ("MATERIAL_BOUNDARY", 64), ("EDGE_MARK", 128)], registered_types: &["Nature"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Vertex/edge nature bit flags, values verified against winged_edge/Nature.h.
pub mod nature {
    pub const POINT: u16 = 0; pub const S_VERTEX: u16 = 1 << 0; pub const VIEW_VERTEX: u16 = 1 << 1;
    pub const NON_T_VERTEX: u16 = 1 << 2; pub const T_VERTEX: u16 = 1 << 3; pub const CUSP: u16 = 1 << 4;
    pub const NO_FEATURE: u16 = 0; pub const SILHOUETTE: u16 = 1 << 0; pub const BORDER: u16 = 1 << 1;
    pub const CREASE: u16 = 1 << 2; pub const RIDGE: u16 = 1 << 3; pub const VALLEY: u16 = 1 << 4;
    pub const SUGGESTIVE_CONTOUR: u16 = 1 << 5; pub const MATERIAL_BOUNDARY: u16 = 1 << 6;
    pub const EDGE_MARK: u16 = 1 << 7;
}
/// int-subtype value; only `&`, `^`, `|` are defined upstream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Nature(pub i64);
impl Nature {
    pub fn bitwise(self, op: char, other: Nature) -> Result<Nature, String> {
        Ok(Nature(match op { '&' => self.0 & other.0, '^' => self.0 ^ other.0,
            '|' => self.0 | other.0, _ => return Err("operands must be a Nature object".to_string()) }))
    }
    pub fn and(self, o: Nature) -> Result<Nature, String> { self.bitwise('&', o) }
    pub fn xor(self, o: Nature) -> Result<Nature, String> { self.bitwise('^', o) }
    pub fn or(self, o: Nature) -> Result<Nature, String> { self.bitwise('|', o) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn nature_bits() {
        assert_eq!(TYPE_DESCRIPTOR.type_constants.len(), 15);
        assert_eq!(nature::EDGE_MARK, 128); assert_eq!(nature::CUSP, 16);
        let a = Nature((nature::SILHOUETTE | nature::CREASE) as i64);
        assert_eq!(a.and(Nature(nature::CREASE as i64)).unwrap().0, 4);
        assert_eq!(a.xor(a).unwrap().0, 0);
        assert!(a.bitwise('+', a).is_err());
    }
}
