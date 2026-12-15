//! Python binding for Material: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_FrsMaterial.cpp";
pub const ORIGINAL_LINES: u32 = 607;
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
    name: "Material", base: "object", hierarchy: "", basetype: true,
    methods: &[], getsets: &[GetSet { name: "line", writable: true }, GetSet { name: "diffuse", writable: true }, GetSet { name: "specular", writable: true }, GetSet { name: "ambient", writable: true }, GetSet { name: "emission", writable: true }, GetSet { name: "shininess", writable: true }, GetSet { name: "priority", writable: true }],
    type_constants: &[], registered_types: &["Material"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stand-in material: RGBA line/diffuse/specular/ambient/emission, shininess, priority.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrsMaterial { pub line: [f32; 4], pub diffuse: [f32; 4], pub specular: [f32; 4],
    pub ambient: [f32; 4], pub emission: [f32; 4], pub shininess: f32, pub priority: i32 }
impl Default for FrsMaterial {
    fn default() -> Self { Self { line: [0.0; 4], diffuse: [0.0; 4], specular: [0.0; 4],
        ambient: [0.0; 4], emission: [0.0; 4], shininess: 0.0, priority: 0 } }
}
impl FrsMaterial {
    pub fn from_brother(brother: FrsMaterial) -> Self { brother }
    #[allow(clippy::too_many_arguments)]
    pub fn new(line: [f32; 4], diffuse: [f32; 4], ambient: [f32; 4], specular: [f32; 4],
               emission: [f32; 4], shininess: f32, priority: i32) -> Self {
        Self { line, diffuse, ambient, specular, emission, shininess, priority } }
    /// Mathutils subtype indices used by the color getsets upstream (order of registration).
    pub fn mathutils_subtype(name: &str) -> Option<&'static str> {
        match name { "line" => Some("MATHUTILS_SUBTYPE_LINE"), "diffuse" => Some("MATHUTILS_SUBTYPE_DIFFUSE"),
            "specular" => Some("MATHUTILS_SUBTYPE_SPECULAR"), "ambient" => Some("MATHUTILS_SUBTYPE_AMBIENT"),
            "emission" => Some("MATHUTILS_SUBTYPE_EMISSION"), _ => None } }
    pub fn set_shininess(&mut self, v: f64) -> Result<(), String> {
        if !v.is_finite() { return Err("value must be a number".to_string()); }
        self.shininess = v as f32; Ok(()) }
    pub fn set_priority(&mut self, v: i64) -> Result<(), String> {
        self.priority = i32::try_from(v).map_err(|_| "value must be an integer".to_string())?; Ok(()) }
    /// Only equality comparison is supported upstream.
    pub fn rich_compare(&self, other: &FrsMaterial, op: &str) -> Result<bool, String> {
        match op { "==" => Ok(self == other), "!=" => Ok(self != other),
            _ => Err("Material does not support this comparison type".to_string()) } }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn material_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "Material");
        assert_eq!(TYPE_DESCRIPTOR.getsets.len(), 7);
        let mut m = FrsMaterial::default();
        m.set_shininess(0.5).unwrap(); m.set_priority(2).unwrap();
        assert!(m.rich_compare(&m, "==").unwrap());
        assert!(m.rich_compare(&m, "<").is_err());
        assert_eq!(FrsMaterial::mathutils_subtype("diffuse"), Some("MATHUTILS_SUBTYPE_DIFFUSE"));
    }
}
