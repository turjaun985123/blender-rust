//! Python binding for StrokeAttribute: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_StrokeAttribute.cpp";
pub const ORIGINAL_LINES: u32 = 825;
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
    name: "StrokeAttribute", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "get_attribute_real", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "get_attribute_vec2", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "get_attribute_vec3", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "has_attribute_real", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "has_attribute_vec2", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "has_attribute_vec3", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "set_attribute_real", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "set_attribute_vec2", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "set_attribute_vec3", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[GetSet { name: "alpha", writable: true }, GetSet { name: "color", writable: true }, GetSet { name: "thickness", writable: true }, GetSet { name: "visible", writable: true }],
    type_constants: &[], registered_types: &["StrokeAttribute"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

use std::collections::BTreeMap;
/// Stand-in stroke attribute: color, alpha, thickness pair, visibility, named user attributes.
#[derive(Clone, Debug, PartialEq)]
pub struct StrokeAttribute { pub color: [f32; 3], pub alpha: f32, pub thickness: [f32; 2],
    pub visible: bool, pub real: BTreeMap<String, f32>, pub vec2: BTreeMap<String, [f32; 2]>,
    pub vec3: BTreeMap<String, [f32; 3]> }
impl Default for StrokeAttribute {
    fn default() -> Self { Self { color: [0.0; 3], alpha: 1.0, thickness: [1.0, 1.0], visible: true,
        real: BTreeMap::new(), vec2: BTreeMap::new(), vec3: BTreeMap::new() } }
}
impl StrokeAttribute {
    pub fn from_brother(brother: StrokeAttribute) -> Self { brother }
    pub fn new(red: f32, green: f32, blue: f32, alpha: f32, thickness_right: f32, thickness_left: f32) -> Self {
        Self { color: [red, green, blue], alpha, thickness: [thickness_right, thickness_left],
               ..Self::default() } }
    /// Interpolation constructor `__init__(attribute1, attribute2, t)`.
    pub fn interpolated(a: &StrokeAttribute, b: &StrokeAttribute, t: f32) -> Self {
        let mix = |x: f32, y: f32| x + (y - x) * t;
        Self { color: [mix(a.color[0], b.color[0]), mix(a.color[1], b.color[1]), mix(a.color[2], b.color[2])],
            alpha: mix(a.alpha, b.alpha),
            thickness: [mix(a.thickness[0], b.thickness[0]), mix(a.thickness[1], b.thickness[1])],
            visible: a.visible, ..Self::default() } }
    pub fn get_attribute_real(&self, name: &str) -> Option<f32> { self.real.get(name).copied() }
    pub fn get_attribute_vec2(&self, name: &str) -> Option<[f32; 2]> { self.vec2.get(name).copied() }
    pub fn get_attribute_vec3(&self, name: &str) -> Option<[f32; 3]> { self.vec3.get(name).copied() }
    pub fn has_attribute_real(&self, name: &str) -> bool { self.real.contains_key(name) }
    pub fn has_attribute_vec2(&self, name: &str) -> bool { self.vec2.contains_key(name) }
    pub fn has_attribute_vec3(&self, name: &str) -> bool { self.vec3.contains_key(name) }
    pub fn set_attribute_real(&mut self, name: &str, value: f32) { self.real.insert(name.to_string(), value); }
    pub fn set_attribute_vec2(&mut self, name: &str, value: [f32; 2]) { self.vec2.insert(name.to_string(), value); }
    pub fn set_attribute_vec3(&mut self, name: &str, value: [f32; 3]) { self.vec3.insert(name.to_string(), value); }
    pub fn set_alpha(&mut self, v: f64) -> Result<(), String> {
        if !v.is_finite() { return Err("value must be a number".to_string()); }
        self.alpha = v as f32; Ok(()) }
    pub fn set_visible(&mut self, v: bool) { self.visible = v; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn stroke_attribute_logic() {
        assert_eq!(TYPE_DESCRIPTOR.methods.len(), 9);
        let a = StrokeAttribute::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0);
        let b = StrokeAttribute::new(1.0, 1.0, 1.0, 1.0, 3.0, 3.0);
        let m = StrokeAttribute::interpolated(&a, &b, 0.5);
        assert_eq!(m.color, [0.5; 3]); assert_eq!(m.thickness, [2.0, 2.0]);
        let mut s = StrokeAttribute::default();
        s.set_attribute_real("w", 2.0);
        assert!(s.has_attribute_real("w"));
        assert_eq!(s.get_attribute_real("w"), Some(2.0));
        assert!(!s.has_attribute_vec3("w"));
    }
}
