// Rust port of upstream `source/blender/blenkernel/intern/attribute_storage_access.cc` (commit 7d892b4e).
// Self-contained model of the original logic; no verbatim C++.
// Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/attribute_storage_access.cc";
pub const ORIGINAL_LINES: u32 = 336;
pub const STATUS: &str = "written-partial: vertex-group deletion/rename modelled on name list; reader/writer over modelled storage";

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

use std::collections::{HashMap,HashSet};
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq)]
pub enum AttrData { Single(AttrValue), Array(Rc<Vec<AttrValue>>) }
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute { pub name:String, pub domain:AttrDomain, pub data_type:AttrType, pub data:AttrData }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeStorage { pub attributes:Vec<Attribute>, pub vertex_groups:Vec<String> }
impl AttributeStorage{
    pub fn lookup(&self,n:&str)->Option<&Attribute>{self.attributes.iter().find(|a|a.name==n)}
    pub fn lookup_mut(&mut self,n:&str)->Option<&mut Attribute>{self.attributes.iter_mut().find(|a|a.name==n)}
    pub fn remove(&mut self,n:&str)->bool{ if let Some(i)=self.attributes.iter().position(|a|a.name==n){self.attributes.remove(i);true}else{false} }
}
pub type AttrUpdateOnChange = fn(&mut AttributeStorage);
#[derive(Clone, Debug)]
pub struct AttributeReader { pub domain:AttrDomain, pub data_type:AttrType, pub values:Vec<AttrValue>, pub is_single:bool }
impl AttributeReader{ pub fn get(&self,i:usize)->Option<&AttrValue>{ if self.is_single{self.values.first()}else{self.values.get(i)} } }
pub fn attribute_to_reader(attr:&Attribute,domain_size:usize)->AttributeReader{
    match &attr.data{
        AttrData::Single(v)=>AttributeReader{domain:attr.domain,data_type:attr.data_type,values:vec![v.clone()],is_single:true},
        AttrData::Array(a)=>{let mut v=(**a).clone(); v.truncate(domain_size.max(v.len())); AttributeReader{domain:attr.domain,data_type:attr.data_type,values:v,is_single:false}}
    }
}
/// Writer borrows storage mutably; `finish` runs the update callback.
pub struct AttributeWriter<'a>{ storage:&'a mut AttributeStorage, name:String, on_change:Option<AttrUpdateOnChange>, pub domain:AttrDomain, pub data_type:AttrType }
impl<'a> AttributeWriter<'a>{
    pub fn values_mut(&mut self)->&mut Vec<AttrValue>{
        let single=match &self.storage.lookup_mut(&self.name).expect("writer attribute exists").data{
            AttrData::Single(v)=>Some(v.clone()),
            AttrData::Array(_)=>None,
        };
        if let Some(v)=single{
            self.storage.lookup_mut(&self.name).expect("writer attribute exists").data=
                AttrData::Array(Rc::new(vec![v]));
        }
        match &mut self.storage.lookup_mut(&self.name).expect("writer attribute exists").data{
            AttrData::Array(a)=>Rc::make_mut(a),
            AttrData::Single(_)=>unreachable!("single value converted to array above"),
        }
    }
    pub fn finish(self){ if let Some(cb)=self.on_change{ cb(self.storage); } }
}
pub fn attribute_to_writer<'a>(storage:&'a mut AttributeStorage,name:&str,on_change:Option<AttrUpdateOnChange>)->Option<AttributeWriter<'a>>{
    let (domain,data_type)={let a=storage.lookup(name)?;(a.domain,a.data_type)};
    Some(AttributeWriter{storage,name:name.into(),on_change,domain,data_type})
}
pub fn attribute_init_to_list(data_type:AttrType,domain_size:usize)->AttrData{
    AttrData::Array(Rc::new(vec![AttrValue::default_for(data_type);domain_size]))
}
pub fn get_varray_attribute(storage:&AttributeStorage,name:&str,domain_size:usize)->Option<AttributeReader>{
    storage.lookup(name).map(|a|attribute_to_reader(a,domain_size))
}
pub fn get_span_attribute<'a>(storage:&'a AttributeStorage,name:&str)->Option<&'a [AttrValue]>{
    match &storage.lookup(name)?.data{ AttrData::Array(a)=>Some(a.as_slice()), AttrData::Single(_)=>None }
}
pub fn get_mutable_attribute<'a>(storage:&'a mut AttributeStorage,name:&str)->Option<&'a mut Vec<AttrValue>>{
    match &mut storage.lookup_mut(name)?.data{ AttrData::Array(a)=>Some(Rc::make_mut(a)), AttrData::Single(_)=>None }
}
pub fn try_delete_vertex_group(groups:&mut Vec<String>,name:&str)->bool{
    if let Some(i)=groups.iter().position(|g|g==name){groups.remove(i);true}else{false}
}
enum AttrOrGroup { Attr(usize), Group(usize) }
fn find_attr_or_group(storage:&AttributeStorage,name:&str)->Option<AttrOrGroup>{
    if let Some(i)=storage.attributes.iter().position(|a|a.name==name){return Some(AttrOrGroup::Attr(i));}
    storage.vertex_groups.iter().position(|g|g==name).map(AttrOrGroup::Group)
}
/// Rename attributes and/or vertex groups; returns names actually renamed.
/// Conflicting targets (already existing, not themselves renamed away) are skipped.
pub fn rename_attributes(storage:&mut AttributeStorage,map:&HashMap<String,String>)->HashSet<String>{
    let mut done=HashSet::new();
    let targets:HashSet<&String>=map.values().collect();
    for (old,new) in map{
        if old==new{continue;}
        let conflict=(storage.lookup(new).is_some()||storage.vertex_groups.iter().any(|g|g==new))
            && !map.contains_key(new);
        if conflict{continue;}
        match find_attr_or_group(storage,old){
            Some(AttrOrGroup::Attr(i))=>{storage.attributes[i].name=new.clone();done.insert(old.clone());}
            Some(AttrOrGroup::Group(i))=>{storage.vertex_groups[i]=new.clone();done.insert(old.clone());}
            None=>{}
        }
        let _=&targets;
    }
    done
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn access_and_rename(){
   let mut s=AttributeStorage::default();
   s.attributes.push(Attribute{name:"a".into(),domain:AttrDomain::Point,data_type:AttrType::Float,data:attribute_init_to_list(AttrType::Float,3)});
   s.vertex_groups.push("Group".into());
   assert_eq!(get_span_attribute(&s,"a").unwrap().len(),3);
   get_mutable_attribute(&mut s,"a").unwrap()[0]=AttrValue::Float(2.0);
   assert_eq!(get_varray_attribute(&s,"a",3).unwrap().get(0),Some(&AttrValue::Float(2.0)));
   let map=HashMap::from([("a".to_string(),"b".to_string()),("Group".to_string(),"Root".to_string())]);
   assert_eq!(rename_attributes(&mut s,&map).len(),2);
   assert!(s.lookup("b").is_some()); assert!(try_delete_vertex_group(&mut s.vertex_groups,"Root"));
 }
}
