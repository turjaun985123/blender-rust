//! Python binding for EqualToChainingTimeStampUP1D: chaining timestamp equality.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryPredicate1D/BPy_EqualToChainingTimeStampUP1D.cpp";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), UInt(u32) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool, pub default: Option<&'static str> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub doc: &'static str, pub flags: u32, pub init_params: &'static [Param], pub methods: &'static [&'static str] }
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const INIT_PARAMS: &[Param] = &[Param { name: "ts", kind: "UInt", required: true, default: None }];
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "EqualToChainingTimeStampUP1D", base: "UnaryPredicate1D", doc: "chaining timestamp equality", flags: PY_TPFLAGS_BASETYPE,
    init_params: INIT_PARAMS, methods: &["__init__", "__call__"],
};
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interface1D {
    pub left_shape: Option<u64>, pub right_shape: Option<u64>,
    pub density: f64, pub timestamp: u32, pub chaining_timestamp: u32,
    pub quantitative_invisibility: i32, pub shape_id: (u32, u32),
    pub points: Vec<(f64, f64)>,
}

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
pub struct EqualToChainingTimeStampUP1D {
    pub ts: u32,
}
impl EqualToChainingTimeStampUP1D {
    /// Equivalent of the Python `__init__` argument parsing + construction.
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() > INIT_PARAMS.len() { return Err("too many arguments".to_string()); }
                let ts: u32 = arg(args,0,"ts")?;
        Ok(Self { ts })
    }
    pub fn get_name(&self) -> &'static str { "EqualToChainingTimeStampUP1D" }
    pub fn call(&self, inter: &Interface1D) -> bool { let _ = inter; inter.chaining_timestamp == self.ts }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn predicate() { let p = EqualToChainingTimeStampUP1D::init(&[PyArg::UInt(7)]).unwrap(); let i=Interface1D{chaining_timestamp:7,..Default::default()}; assert!(p.call(&i)); }
    #[test] fn arity() { assert!(EqualToChainingTimeStampUP1D::init(&[PyArg::Float(0.0); 9]).is_err()); assert_eq!(TYPE_DESCRIPTOR.base, "UnaryPredicate1D"); }
}
