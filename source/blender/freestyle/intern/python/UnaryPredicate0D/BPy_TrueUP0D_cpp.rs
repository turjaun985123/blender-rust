//! Python binding for TrueUP0D: always true.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryPredicate0D/BPy_TrueUP0D.cpp";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), UInt(u32) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool, pub default: Option<&'static str> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub doc: &'static str, pub flags: u32, pub init_params: &'static [Param], pub methods: &'static [&'static str] }
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const INIT_PARAMS: &[Param] = &[];
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "TrueUP0D", base: "UnaryPredicate0D", doc: "always true", flags: PY_TPFLAGS_BASETYPE,
    init_params: INIT_PARAMS, methods: &["__init__", "__call__"],
};
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interface0D { pub point: (f64, f64), pub quantitative_invisibility: i32 }

fn arg<T: FromPyArg>(args: &[PyArg], i: usize, name: &str) -> Result<T, String> {
    args.get(i).ok_or_else(|| format!("missing argument: {name}")).and_then(|a| T::from_py_arg(*a, name))
}
fn opt_arg<T: FromPyArg>(args: &[PyArg], i: usize, name: &str, default: T) -> Result<T, String> {
    match args.get(i) { None => Ok(default), Some(a) => T::from_py_arg(*a, name) }
}
trait FromPyArg: Sized { fn from_py_arg(a: PyArg, name: &str) -> Result<Self, String>; }
impl FromPyArg for f64 { fn from_py_arg(a: PyArg, _n: &str) -> Result<Self,String> { Ok(match a { PyArg::Float(v)=>v, PyArg::Int(v)=>v as f64, PyArg::UInt(v)=>v as f64 }) } }
impl FromPyArg for i32 { fn from_py_arg(a: PyArg, n: &str) -> Result<Self,String> { match a { PyArg::Int(v)=>Ok(v), _=>Err(format!("{n}: expected int")) } } }
impl FromPyArg for u32 { fn from_py_arg(a: PyArg, n: &str) -> Result<Self,String> { match a { PyArg::UInt(v)=>Ok(v), PyArg::Int(v) if v>=0=>Ok(v as u32), _=>Err(format!("{n}: expected unsigned int")) } } }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrueUP0D {
}
impl TrueUP0D {
    /// Equivalent of the Python `__init__` argument parsing + construction.
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() > INIT_PARAMS.len() { return Err("too many arguments".to_string()); }
        // No arguments accepted.
        Ok(Self)
    }
    pub fn get_name(&self) -> &'static str { "TrueUP0D" }
    pub fn call(&self, inter: &Interface0D) -> bool { let _ = inter; true }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn predicate() { let p = TrueUP0D::init(&[]).unwrap(); assert!(p.call(&Interface0D::default())); }
    #[test] fn arity() { assert!(TrueUP0D::init(&[PyArg::Float(0.0); 9]).is_err()); assert_eq!(TYPE_DESCRIPTOR.base, "UnaryPredicate0D"); }
}
