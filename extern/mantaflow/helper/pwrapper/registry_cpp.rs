//! Wrapper registry implementation
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/pwrapper/registry.cpp` (817 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/registry.cpp";
pub const ORIGINAL_LINES: u32 = 817;
pub const STATUS: &str = "written-partial: CPython module creation (PyInit_manta_main), PyTypeObject construction and callback trampolines unported";

use std::collections::{HashMap,HashSet};
#[derive(Clone,Debug,Default)]
pub struct Method{pub name:String,pub doc:String}
#[derive(Clone,Debug,Default)]
pub struct GetSet{pub name:String,pub has_getter:bool,pub has_setter:bool}
#[derive(Clone,Debug,Default)]
pub struct ClassData{pub name:String,pub c_name:String,pub base:Option<String>,pub methods:Vec<Method>,pub getsets:Vec<GetSet>,pub operators:HashMap<String,String>,pub has_constructor:bool,pub constructor_disabled:bool}
#[derive(Default,Debug)]
pub struct WrapperRegistry{pub classes:HashMap<String,ClassData>,pub enums:HashMap<String,i64>,pub external_initializers:Vec<String>,pub python_paths:Vec<String>,pub python_code:Vec<String>,pub dummy_types:HashSet<String>}
pub fn replace_all(s:&str,from:&str,to:&str)->String{if from.is_empty(){s.into()}else{s.replace(from,to)}}
impl WrapperRegistry{
 pub fn new()->Self{Self::default()}
 pub fn get_or_construct_class(&mut self,name:&str)->&mut ClassData{self.classes.entry(name.into()).or_insert_with(||ClassData{name:name.into(),c_name:name.into(),..Default::default()})}
 pub fn add_class(&mut self,name:&str,c_name:&str,base:Option<&str>){let c=self.get_or_construct_class(name);c.c_name=c_name.into();c.base=base.map(|s|s.into());}
 pub fn add_enum_entry(&mut self,name:&str,value:i64){self.enums.insert(name.into(),value);}
 pub fn add_external_initializer(&mut self,n:&str){self.external_initializers.push(n.into());}
 pub fn add_python_path(&mut self,p:&str){if !self.python_paths.iter().any(|x|x==p){self.python_paths.push(p.into());}}
 pub fn add_python_code(&mut self,c:&str){self.python_code.push(c.into());}
 pub fn add_get_set(&mut self,cls:&str,name:&str,get:bool,set:bool){self.get_or_construct_class(cls).getsets.push(GetSet{name:name.into(),has_getter:get,has_setter:set});}
 pub fn add_method(&mut self,cls:&str,name:&str,doc:&str){let c=self.get_or_construct_class(cls);if !c.methods.iter().any(|m|m.name==name){c.methods.push(Method{name:name.into(),doc:doc.into()});}}
 pub fn add_operator(&mut self,cls:&str,op:&str,func:&str){self.get_or_construct_class(cls).operators.insert(op.into(),func.into());}
 pub fn add_constructor(&mut self,cls:&str){let c=self.get_or_construct_class(cls);c.has_constructor=true;c.constructor_disabled=false;}
 pub fn disable_constructor(&mut self,cls:&str){self.get_or_construct_class(cls).constructor_disabled=true;}
 pub fn add_parent_methods(&mut self,cls:&str){let base=self.classes.get(cls).and_then(|c|c.base.clone());if let Some(b)=base{let ms=self.classes.get(&b).map(|c|c.methods.clone()).unwrap_or_default();for m in ms{self.add_method(cls,&m.name,&m.doc);}}}
 pub fn register_baseclasses(&mut self){let names:Vec<_>=self.classes.keys().cloned().collect();for n in names{self.add_parent_methods(&n);}}
 pub fn register_meta(&mut self){for n in ["__class__","__name__"]{self.add_enum_entry(n,0);}}
 pub fn register_operators(&mut self,cls:&str){for op in ["__add__","__sub__","__mul__","__truediv__"]{self.add_operator(cls,op,op);}}
 pub fn register_dummy_types(&mut self){for n in ["Vec3","Vec4","Real","int","bool","string"]{self.dummy_types.insert(n.into());}}
 pub fn lookup(&self,name:&str)->Option<&ClassData>{self.classes.get(name)}
 pub fn cb_get_class(&self,name:&str)->Option<&str>{self.lookup(name).map(|c|c.name.as_str())}
 pub fn cb_get_c_name(&self,name:&str)->Option<&str>{self.lookup(name).map(|c|c.c_name.as_str())}
 pub fn cb_get_template(&self,name:&str)->Option<String>{name.split('<').next().map(|s|s.to_string())}
}
#[cfg(test)]mod tests{use super::*;#[test]fn reg(){let mut r=WrapperRegistry::new();r.add_class("Base","Base",None);r.add_method("Base","run","");r.add_class("Child","Child",Some("Base"));r.register_baseclasses();assert_eq!(r.lookup("Child").unwrap().methods.len(),1);assert_eq!(replace_all("a-b","-","_"),"a_b");}}
