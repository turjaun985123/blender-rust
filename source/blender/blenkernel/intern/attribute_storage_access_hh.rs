//! Rust port of upstream `source/blender/blenkernel/intern/attribute_storage_access.hh` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/attribute_storage_access.hh";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrDomain { Point, Edge, Face, Corner, Curve, Instance, Layer }
impl AttrDomain{
    pub fn all()->[Self;7]{[Self::Point,Self::Edge,Self::Face,Self::Corner,Self::Curve,Self::Instance,Self::Layer]}
    pub fn io_name(self)->&'static str{match self{Self::Point=>"point",Self::Edge=>"edge",Self::Face=>"face",Self::Corner=>"corner",Self::Curve=>"curve",Self::Instance=>"instance",Self::Layer=>"layer"}}
    pub fn from_io_name(s:&str)->Option<Self>{Self::all().into_iter().find(|d|d.io_name()==s)}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrType { Bool, Int8, Int16_2D, Int32, Int32_2D, Float, Float2, Float3, Float4, ColorByte, ColorFloat, Quaternion, Float4x4, String }
impl AttrType{
    pub fn io_name(self)->&'static str{match self{Self::Bool=>"bool",Self::Int8=>"int8",Self::Int16_2D=>"int16_2d",Self::Int32=>"int32",Self::Int32_2D=>"int32_2d",Self::Float=>"float",Self::Float2=>"float2",Self::Float3=>"float3",Self::Float4=>"float4",Self::ColorByte=>"color_byte",Self::ColorFloat=>"color_float",Self::Quaternion=>"quaternion",Self::Float4x4=>"float4x4",Self::String=>"string"}}
    pub fn from_io_name(s:&str)->Option<Self>{[Self::Bool,Self::Int8,Self::Int16_2D,Self::Int32,Self::Int32_2D,Self::Float,Self::Float2,Self::Float3,Self::Float4,Self::ColorByte,Self::ColorFloat,Self::Quaternion,Self::Float4x4,Self::String].into_iter().find(|t|t.io_name()==s)}
    pub fn element_size(self)->usize{match self{Self::Bool|Self::Int8=>1,Self::Int16_2D=>4,Self::Int32|Self::Float=>4,Self::Int32_2D|Self::Float2=>8,Self::Float3=>12,Self::Float4|Self::ColorByte|Self::ColorFloat|Self::Quaternion=>16,Self::Float4x4=>64,Self::String=>24}}
}
#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue { Bool(bool), Int(i64), Float(f32), Vec2([f32;2]), Vec3([f32;3]), Vec4([f32;4]), ColorByte([u8;4]), Mat4([f32;16]), Text(String) }
impl AttrValue{
    pub fn default_for(ty:AttrType)->Self{match ty{
        AttrType::Bool=>Self::Bool(false),
        AttrType::Int8|AttrType::Int32=>Self::Int(0),
        AttrType::Int16_2D|AttrType::Int32_2D=>Self::Vec2([0.0;2]),
        AttrType::Float=>Self::Float(0.0),
        AttrType::Float2=>Self::Vec2([0.0;2]),
        AttrType::Float3=>Self::Vec3([0.0;3]),
        AttrType::Float4|AttrType::ColorFloat=>Self::Vec4([0.0;4]),
        AttrType::Quaternion=>Self::Vec4([1.0,0.0,0.0,0.0]),
        AttrType::ColorByte=>Self::ColorByte([0;4]),
        AttrType::Float4x4=>{let mut m=[0.0;16];for i in 0..4{m[i*4+i]=1.0;}Self::Mat4(m)}
        AttrType::String=>Self::Text(String::new()),
    }}
    pub fn as_float(&self)->f32{match self{Self::Bool(b)=>if *b{1.0}else{0.0},Self::Int(i)=>*i as f32,Self::Float(f)=>*f,Self::Vec2(v)=>v[0],Self::Vec3(v)=>v[0],Self::Vec4(v)=>v[0],_=>0.0}}
    /// Implicit conversion used when adapting between attribute types.
    pub fn convert(&self,to:AttrType)->Self{
        let f=self.as_float();
        match to{
            AttrType::Bool=>Self::Bool(f!=0.0),
            AttrType::Int8|AttrType::Int32=>Self::Int(f as i64),
            AttrType::Float=>Self::Float(f),
            AttrType::Float2|AttrType::Int16_2D|AttrType::Int32_2D=>Self::Vec2(match self{Self::Vec2(v)=>*v,Self::Vec3(v)=>[v[0],v[1]],Self::Vec4(v)=>[v[0],v[1]],_=>[f,0.0]}),
            AttrType::Float3=>Self::Vec3(match self{Self::Vec3(v)=>*v,Self::Vec2(v)=>[v[0],v[1],0.0],Self::Vec4(v)=>[v[0],v[1],v[2]],_=>[f;3]}),
            AttrType::Float4|AttrType::ColorFloat|AttrType::Quaternion=>Self::Vec4(match self{Self::Vec4(v)=>*v,Self::Vec3(v)=>[v[0],v[1],v[2],1.0],Self::Vec2(v)=>[v[0],v[1],0.0,1.0],Self::ColorByte(c)=>[c[0] as f32/255.0,c[1] as f32/255.0,c[2] as f32/255.0,c[3] as f32/255.0],_=>[f,f,f,1.0]}),
            AttrType::ColorByte=>{let v=self.convert(AttrType::ColorFloat);if let Self::Vec4(c)=v{Self::ColorByte(c.map(|x|(x.clamp(0.0,1.0)*255.0).round() as u8))}else{Self::ColorByte([0;4])}}
            AttrType::Float4x4=>match self{Self::Mat4(m)=>Self::Mat4(*m),_=>Self::default_for(to)},
            AttrType::String=>Self::Text(format!("{self:?}")),
        }
    }
}

//! Header port: declarations + typed convenience wrappers.
use std::collections::{HashMap,HashSet};
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq)]
pub enum AttrData { Single(AttrValue), Array(Rc<Vec<AttrValue>>) }
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute { pub name:String, pub domain:AttrDomain, pub data_type:AttrType, pub data:AttrData }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeStorage { pub attributes:Vec<Attribute>, pub vertex_groups:Vec<String> }
impl AttributeStorage{ pub fn lookup(&self,n:&str)->Option<&Attribute>{self.attributes.iter().find(|a|a.name==n)} }
pub type AttrUpdateOnChange = fn(&mut AttributeStorage);
#[derive(Clone, Debug)]
pub struct AttributeReader{pub domain:AttrDomain,pub data_type:AttrType,pub values:Vec<AttrValue>,pub is_single:bool}
pub fn attribute_to_reader(attr:&Attribute)->AttributeReader{
    match &attr.data{AttrData::Single(v)=>AttributeReader{domain:attr.domain,data_type:attr.data_type,values:vec![v.clone()],is_single:true},
    AttrData::Array(a)=>AttributeReader{domain:attr.domain,data_type:attr.data_type,values:(**a).clone(),is_single:false}}
}
pub fn attribute_init_to_list(data_type:AttrType,size:usize)->AttrData{
    AttrData::Array(Rc::new(vec![AttrValue::default_for(data_type);size]))
}
pub fn get_varray_attribute(storage:&AttributeStorage,name:&str)->Option<AttributeReader>{
    storage.lookup(name).map(attribute_to_reader)
}
/// Typed wrapper: values converted to f32 (upstream `VArray<T>`).
pub fn get_varray_attribute_typed(storage:&AttributeStorage,name:&str)->Option<Vec<f32>>{
    get_varray_attribute(storage,name).map(|r|r.values.iter().map(|v|v.as_float()).collect())
}
pub fn get_span_attribute<'a>(storage:&'a AttributeStorage,name:&str)->Option<&'a [AttrValue]>{
    match &storage.lookup(name)?.data{AttrData::Array(a)=>Some(a.as_slice()),AttrData::Single(_)=>None}
}
pub fn get_mutable_attribute<'a>(storage:&'a mut AttributeStorage,name:&str)->Option<&'a mut Vec<AttrValue>>{
    let attr=storage.attributes.iter_mut().find(|a|a.name==name)?;
    match &mut attr.data{AttrData::Array(a)=>Some(Rc::make_mut(a)),AttrData::Single(_)=>None}
}
pub fn try_delete_vertex_group(groups:&mut Vec<String>,name:&str)->bool{
    if let Some(i)=groups.iter().position(|g|g==name){groups.remove(i);true}else{false}
}
pub fn rename_attributes(storage:&mut AttributeStorage,map:&HashMap<String,String>)->HashSet<String>{
    let mut done=HashSet::new();
    for (old,new) in map{
        if let Some(a)=storage.attributes.iter_mut().find(|a|a.name==*old){a.name=new.clone();done.insert(old.clone());}
        else if let Some(g)=storage.vertex_groups.iter_mut().find(|g|*g==old){*g=new.clone();done.insert(old.clone());}
    }
    done
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn header_api(){
   let mut s=AttributeStorage::default();
   s.attributes.push(Attribute{name:"x".into(),domain:AttrDomain::Point,data_type:AttrType::Float,data:attribute_init_to_list(AttrType::Float,2)});
   assert_eq!(get_varray_attribute_typed(&s,"x"),Some(vec![0.0,0.0]));
   assert_eq!(get_span_attribute(&s,"x").unwrap().len(),2);
 }
}
