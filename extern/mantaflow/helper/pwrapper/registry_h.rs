//! Wrapper registry declarations
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/pwrapper/registry.h` (109 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/registry.h";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written";

use std::collections::HashMap;
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PbArgs{pub positional:Vec<String>,pub keywords:HashMap<String,String>}
impl PbArgs{pub fn len(&self)->usize{self.positional.len()} pub fn get(&self,i:usize)->Option<&str>{self.positional.get(i).map(|s|s.as_str())}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct PbClass{pub name:String,pub c_name:String,pub base:Option<String>,pub is_template:bool}
pub trait Namify{fn name()->&'static str;}
macro_rules! namify{($t:ty,$n:expr)=>{impl Namify for $t{fn name()->&'static str{$n}}}}
namify!(i32,"int");namify!(f32,"Real");namify!(f64,"double");namify!(bool,"bool");namify!(String,"string");
pub type InitFunc=fn(&str);
pub type GenericFunction=fn(&str,&PbArgs)->Result<String,String>;
pub type OperatorFunction=fn(&str,&str)->Result<String,String>;
pub type Constructor=fn(&PbArgs)->Result<String,String>;
pub type Getter=fn(&str)->Result<String,String>;
pub type Setter=fn(&str,&str)->Result<(),String>;
#[derive(Clone,Debug,Default)]
pub struct Register{pub class_name:String,pub methods:Vec<String>}
impl Register{pub fn new(name:&str)->Self{Self{class_name:name.into(),methods:vec![]}} pub fn method(mut self,m:&str)->Self{self.methods.push(m.into());self}}
pub fn can_convert(from:&str,to:&str)->bool{from==to||matches!((from,to),("int","Real")|("int","double")|("Real","double"))}
pub fn setup(python_lifecycle:bool,paths:&[&str])->Vec<String>{let mut v=vec![];if python_lifecycle{v.push("init-python".into());}v.extend(paths.iter().map(|s|s.to_string()));v}
pub fn finalize(python_lifecycle:bool)->bool{python_lifecycle}
pub fn manta_ensure_registration()->bool{true}
#[cfg(test)]mod tests{use super::*;#[test]fn conv(){assert!(can_convert("int","Real"));assert_eq!(<f32 as Namify>::name(),"Real");}}
