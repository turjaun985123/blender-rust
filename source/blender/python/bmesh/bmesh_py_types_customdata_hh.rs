//! Bridge port of `source/blender/python/bmesh/bmesh_py_types_customdata.hh`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_types_customdata.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum HType{Vert,Edge,Face,Loop}
/// Custom-data layer kinds exposed to Python.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum LayerType{Deform,Float,Bool,Int,FloatVector,FloatColor,Color,String,Shape,Skin,Uv}
impl LayerType{
    pub fn py_name(self)->&'static str{match self{LayerType::Deform=>"deform",LayerType::Float=>"float",LayerType::Bool=>"bool",LayerType::Int=>"int",LayerType::FloatVector=>"float_vector",LayerType::FloatColor=>"float_color",LayerType::Color=>"color",LayerType::String=>"string",LayerType::Shape=>"shape",LayerType::Skin=>"skin",LayerType::Uv=>"uv"}}
    pub fn from_py_name(s:&str)->Option<Self>{[LayerType::Deform,LayerType::Float,LayerType::Bool,LayerType::Int,LayerType::FloatVector,LayerType::FloatColor,LayerType::Color,LayerType::String,LayerType::Shape,LayerType::Skin,LayerType::Uv].into_iter().find(|t|t.py_name()==s)}
    /// Singleton layers (only one may exist per element kind).
    pub fn is_singleton(self)->bool{matches!(self,LayerType::Skin|LayerType::Shape)}
    pub fn valid_for(self,h:HType)->bool{match self{LayerType::Uv|LayerType::Color|LayerType::FloatColor=>h==HType::Loop,LayerType::Skin|LayerType::Shape|LayerType::Deform=>h==HType::Vert,_=>true}}
}
pub const TYPE_NAMES:[&str;6]=["BMLayerAccessVert","BMLayerAccessEdge","BMLayerAccessFace","BMLayerAccessLoop","BMLayerCollection","BMLayerItem"];
#[derive(Clone,Debug,PartialEq)] pub struct BPyBmLayerAccess{pub bm:Option<u64>,pub htype:HType}
#[derive(Clone,Debug,PartialEq)] pub struct BPyBmLayerCollection{pub bm:Option<u64>,pub htype:HType,pub ty:LayerType}
#[derive(Clone,Debug,PartialEq)] pub struct BPyBmLayerItem{pub bm:Option<u64>,pub htype:HType,pub ty:LayerType,pub index:usize}
pub fn create_layer_access(bm:u64,htype:HType)->BPyBmLayerAccess{BPyBmLayerAccess{bm:Some(bm),htype}}
pub fn create_layer_collection(bm:u64,htype:HType,ty:LayerType)->Option<BPyBmLayerCollection>{ty.valid_for(htype).then_some(BPyBmLayerCollection{bm:Some(bm),htype,ty})}
pub fn create_layer_item(bm:u64,htype:HType,ty:LayerType,index:usize)->Option<BPyBmLayerItem>{ty.valid_for(htype).then_some(BPyBmLayerItem{bm:Some(bm),htype,ty,index})}
pub fn bpy_bm_init_types_customdata()->Vec<&'static str>{TYPE_NAMES.to_vec()}
#[cfg(test)] mod tests{use super::*;#[test]fn validity(){assert!(LayerType::Uv.valid_for(HType::Loop));assert!(!LayerType::Uv.valid_for(HType::Vert));assert_eq!(LayerType::from_py_name("float_color"),Some(LayerType::FloatColor));}}
