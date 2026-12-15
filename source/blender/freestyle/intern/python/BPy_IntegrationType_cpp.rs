//! Python binding for IntegrationType: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_IntegrationType.cpp";
pub const ORIGINAL_LINES: u32 = 272;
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
    name: "IntegrationType", base: "int", hierarchy: "int > :class:`IntegrationType`", basetype: false,
    methods: &[Method { name: "integrate", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[],
    type_constants: &[("MEAN", 0), ("MIN", 1), ("MAX", 2), ("FIRST", 3), ("LAST", 4)], registered_types: &["IntegrationType", "Integrator"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Integration methods in upstream enum order (Interface1D.h).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum IntegrationType { Mean = 0, Min = 1, Max = 2, First = 3, Last = 4 }
impl Default for IntegrationType { fn default() -> Self { Self::Mean } }
/// `Integrator.integrate(func, it, it_end, integration_type=MEAN)` over evaluated values.
/// Unsupported function kinds are rejected by name, as upstream.
pub fn integrate(values: &[f64], func_type: &str, t: IntegrationType) -> Result<f64, String> {
    if !matches!(func_type, "UnaryFunction0DDouble" | "UnaryFunction0DFloat" | "UnaryFunction0DUnsigned") {
        return Err(format!("unsupported function type: {func_type}"));
    }
    if values.is_empty() { return Ok(0.0); }
    Ok(match t {
        IntegrationType::Mean => values.iter().sum::<f64>() / values.len() as f64,
        IntegrationType::Min => values.iter().copied().fold(f64::INFINITY, f64::min),
        IntegrationType::Max => values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        IntegrationType::First => values[0],
        IntegrationType::Last => values[values.len() - 1],
    })
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn integrate_logic() {
        assert_eq!(TYPE_DESCRIPTOR.registered_types, &["IntegrationType", "Integrator"][..]);
        let v = [1.0, 2.0, 6.0];
        assert_eq!(integrate(&v, "UnaryFunction0DDouble", IntegrationType::Mean).unwrap(), 3.0);
        assert_eq!(integrate(&v, "UnaryFunction0DFloat", IntegrationType::Last).unwrap(), 6.0);
        assert_eq!(integrate(&v, "UnaryFunction0DUnsigned", IntegrationType::Min).unwrap(), 1.0);
        assert!(integrate(&v, "UnaryFunction0DVec3f", IntegrationType::Mean).is_err());
    }
}
