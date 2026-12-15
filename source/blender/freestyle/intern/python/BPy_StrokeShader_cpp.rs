//! Python binding for StrokeShader: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_StrokeShader.cpp";
pub const ORIGINAL_LINES: u32 = 320;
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
    name: "StrokeShader", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "shade", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[GetSet { name: "name", writable: false }],
    type_constants: &[], registered_types: &["StrokeShader", "BezierCurveShader", "BlenderTextureShader", "CalligraphicShader", "ColorNoiseShader", "ConstantColorShader", "ConstrainedIncreasingThicknessShader", "GuidingLinesShader", "IncreasingColorShader", "SamplingShader", "SmoothingShader", "SpatialNoiseShader", "ThicknessNoiseShader", "TipRemoverShader"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Base stroke shader: `shade(stroke)` must be overridden by subclasses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StrokeShader { pub name: String, pub overridden: bool }
impl StrokeShader {
    pub fn new() -> Self { Self { name: "StrokeShader".to_string(), overridden: false } }
    pub fn subclass(name: &str) -> Self { Self { name: name.to_string(), overridden: true } }
    /// Applies the shader to a stand-in stroke vertex count, returning it shaded.
    pub fn shade<F: Fn(usize) -> usize>(&self, stroke_vertices: usize, f: F) -> Result<usize, String> {
        if !self.overridden { return Err("shade method not properly overridden".to_string()); }
        Ok(f(stroke_vertices)) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn shader_logic() {
        assert_eq!(TYPE_DESCRIPTOR.registered_types.len(), 14);
        assert!(StrokeShader::new().shade(3, |n| n).is_err());
        assert_eq!(StrokeShader::subclass("SamplingShader").shade(3, |n| n + 1).unwrap(), 4);
    }
}
