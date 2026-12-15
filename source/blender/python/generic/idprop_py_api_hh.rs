//! Bridge port of `source/blender/python/generic/idprop_py_api.hh`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/idprop_py_api.hh";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) and live IDProperty/DNA storage not implemented; bridge logic over stand-ins only";


use std::collections::BTreeMap;
pub const TYPE_NAMES:[&str;8]=["IDPropertyGroup","IDPropertyArray","IDPropertyGroupViewKeys","IDPropertyGroupViewValues","IDPropertyGroupViewItems","IDPropertyGroupIterKeys","IDPropertyGroupIterValues","IDPropertyGroupIterItems"];
/// IDProperty value kinds (typecodes as exposed to Python).
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum PropType{String,Int,Float,Double,Bool,Group,Id,Struct,Array,IdArray}
impl PropType{
    pub fn typecode(self)->char{match self{PropType::String=>'S',PropType::Int=>'i',PropType::Float=>'f',PropType::Double=>'d',PropType::Bool=>'b',PropType::Group=>'G',PropType::Id=>'P',PropType::Struct=>'R',PropType::Array=>'A',PropType::IdArray=>'a'}}
    pub fn from_typecode(c:char)->Option<Self>{[PropType::String,PropType::Int,PropType::Float,PropType::Double,PropType::Bool,PropType::Group,PropType::Id,PropType::Struct,PropType::Array,PropType::IdArray].into_iter().find(|t|t.typecode()==c)}
}
#[derive(Clone,Debug,PartialEq)]
pub enum PropValue{String(String),Int(i32),Float(f32),Double(f64),Bool(bool),Group(BTreeMap<String,IdProperty>),Id(Option<u64>),Struct(BTreeMap<String,IdProperty>),Array(Vec<ArrayElem>),IdArray(Vec<Option<u64>>)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum ArrayElem{Int(i32),Float(f32),Double(f64),Bool(bool)}
impl ArrayElem{pub fn ty(&self)->PropType{match self{ArrayElem::Int(_)=>PropType::Int,ArrayElem::Float(_)=>PropType::Float,ArrayElem::Double(_)=>PropType::Double,ArrayElem::Bool(_)=>PropType::Bool}}}
impl PropValue{pub fn ty(&self)->PropType{match self{PropValue::String(_)=>PropType::String,PropValue::Int(_)=>PropType::Int,PropValue::Float(_)=>PropType::Float,PropValue::Double(_)=>PropType::Double,PropValue::Bool(_)=>PropType::Bool,PropValue::Group(_)=>PropType::Group,PropValue::Id(_)=>PropType::Id,PropValue::Struct(_)=>PropType::Struct,PropValue::Array(_)=>PropType::Array,PropValue::IdArray(_)=>PropType::IdArray}}}
#[derive(Clone,Debug,PartialEq)]
pub struct IdProperty{pub name:String,pub value:PropValue}
impl IdProperty{pub fn new(name:&str,value:PropValue)->Self{Self{name:name.to_string(),value}}}
/// Wrapper structs mirroring the CPython object layouts (owner/parent links).
#[derive(Clone,Debug,PartialEq)]
pub struct BPyIdProperty{pub owner_id:Option<u64>,pub prop:IdProperty,pub parent:Option<String>}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyIdArray{pub owner_id:Option<u64>,pub prop:IdProperty}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyIdGroupIter{pub group:String,pub keys:Vec<String>,pub pos:usize,pub len_init:usize,pub reversed:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyIdGroupView{pub group:Option<String>,pub reversed:bool}
pub fn idprop_init_types()->Vec<&'static str>{TYPE_NAMES.to_vec()}
#[cfg(test)] mod tests{use super::*;#[test]fn codes(){assert_eq!(PropType::from_typecode('G'),Some(PropType::Group));assert_eq!(PropValue::Int(1).ty().typecode(),'i');}}
