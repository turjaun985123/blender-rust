//! Python binding for WithinImageBoundaryUP1D: interface intersects image boundary rectangle.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryPredicate1D/BPy_WithinImageBoundaryUP1D.cpp";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), UInt(u32) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool, pub default: Option<&'static str> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub doc: &'static str, pub flags: u32, pub init_params: &'static [Param], pub methods: &'static [&'static str] }
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const INIT_PARAMS: &[Param] = &[Param { name: "xmin", kind: "Float", required: true, default: None }, Param { name: "ymin", kind: "Float", required: true, default: None }, Param { name: "xmax", kind: "Float", required: true, default: None }, Param { name: "ymax", kind: "Float", required: true, default: None }];
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "WithinImageBoundaryUP1D", base: "UnaryPredicate1D", doc: "interface intersects image boundary rectangle", flags: PY_TPFLAGS_BASETYPE,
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
pub struct WithinImageBoundaryUP1D {
    pub xmin: f64 ,
    pub ymin: f64 ,
    pub xmax: f64 ,
    pub ymax: f64,
}
impl WithinImageBoundaryUP1D {
    /// Equivalent of the Python `__init__` argument parsing + construction.
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() > INIT_PARAMS.len() { return Err("too many arguments".to_string()); }
                let xmin: f64 = arg(args,0,"xmin")?;
        let ymin: f64 = arg(args,1,"ymin")?;
        let xmax: f64 = arg(args,2,"xmax")?;
        let ymax: f64 = arg(args,3,"ymax")?;
        Ok(Self { xmin, ymin, xmax, ymax })
    }
    pub fn get_name(&self) -> &'static str { "WithinImageBoundaryUP1D" }
    pub fn call(&self, inter: &Interface1D) -> bool { let _ = inter; inter.points.iter().any(|&(x,y)| x>=self.xmin && x<=self.xmax && y>=self.ymin && y<=self.ymax) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn predicate() { let p = WithinImageBoundaryUP1D::init(&[PyArg::Float(0.0),PyArg::Float(0.0),PyArg::Float(1.0),PyArg::Float(1.0)]).unwrap(); let i=Interface1D{points:vec![(0.5,0.5)],..Default::default()}; assert!(p.call(&i)); }
    #[test] fn arity() { assert!(WithinImageBoundaryUP1D::init(&[PyArg::Float(0.0); 9]).is_err()); assert_eq!(TYPE_DESCRIPTOR.base, "UnaryPredicate1D"); }
}
