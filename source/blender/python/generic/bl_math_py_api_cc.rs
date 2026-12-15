//! Bridge port of `source/blender/python/generic/bl_math_py_api.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/bl_math_py_api.cc";
pub const ORIGINAL_LINES: u32 = 183;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


/// Argument-count errors mirror the Python signatures.
#[derive(Clone,Debug,PartialEq,Eq)] pub enum ArgError{WrongCount{func:&'static str,got:usize}}
impl std::fmt::Display for ArgError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{ArgError::WrongCount{func,got}=>write!(f,"{}(): wrong number of arguments ({})",func,got)}}}
impl std::error::Error for ArgError{}
pub fn clamp_value(x:f64,minv:f64,maxv:f64)->f64{
    // C CLAMP macro: lower bound applied, then upper (order matters if min>max).
    let mut v=x;if v<minv{v=minv;}if v>maxv{v=maxv;}v
}
/// `clamp(value)` or `clamp(value, min, max)`; two args are rejected by design.
pub fn py_bl_math_clamp(args:&[f64])->Result<f64,ArgError>{
    match args.len(){1=>Ok(clamp_value(args[0],0.0,1.0)),3=>Ok(clamp_value(args[0],args[1],args[2])),n=>Err(ArgError::WrongCount{func:"clamp",got:n})}
}
pub fn py_bl_math_lerp(args:&[f64])->Result<f64,ArgError>{
    if args.len()!=3{return Err(ArgError::WrongCount{func:"lerp",got:args.len()});}
    Ok(args[0]*(1.0-args[2])+args[1]*args[2])
}
pub fn py_bl_math_smoothstep(args:&[f64])->Result<f64,ArgError>{
    if args.len()!=3{return Err(ArgError::WrongCount{func:"smoothstep",got:args.len()});}
    let t=clamp_value((args[2]-args[0])/(args[1]-args[0]),0.0,1.0);
    Ok(t*t*(3.0-2.0*t))
}
pub const FUNCTIONS:[(&str,&str);3]=[
    ("clamp","clamp(value, min=0, max=1)"),
    ("lerp","lerp(from_value, to_value, factor)"),
    ("smoothstep","smoothstep(from_value, to_value, value)"),
];
pub fn dispatch(name:&str,args:&[f64])->Result<f64,ArgError>{
    match name{"clamp"=>py_bl_math_clamp(args),"lerp"=>py_bl_math_lerp(args),"smoothstep"=>py_bl_math_smoothstep(args),_=>Err(ArgError::WrongCount{func:"bl_math",got:args.len()})}
}
#[cfg(test)] mod tests{use super::*;
#[test]fn math(){assert_eq!(py_bl_math_clamp(&[2.0]).unwrap(),1.0);assert!(py_bl_math_clamp(&[0.5,0.0]).is_err());
assert_eq!(py_bl_math_lerp(&[0.0,10.0,0.25]).unwrap(),2.5);
assert_eq!(py_bl_math_smoothstep(&[0.0,1.0,0.5]).unwrap(),0.5);
assert_eq!(py_bl_math_smoothstep(&[0.0,1.0,9.0]).unwrap(),1.0);}}
