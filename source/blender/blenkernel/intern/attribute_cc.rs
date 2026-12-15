//! Rust port of upstream `source/blender/blenkernel/intern/attribute.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/attribute.cc";
pub const ORIGINAL_LINES: u32 = 1015;
pub const STATUS: &str = "written-partial: ID types (Mesh/Curves/PointCloud/GreasePencil/BMesh) modelled as owner records with domain sizes and active/color/uv indices";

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

use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeOwnerType{Mesh,PointCloud,Curves,GreasePencil,GreasePencilDrawing,Invalid}
#[derive(Clone, Debug, PartialEq)]
pub struct StoredAttribute{pub name:String,pub domain:AttrDomain,pub data_type:AttrType,pub values:Vec<AttrValue>}
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeOwner{
    pub owner_type:AttributeOwnerType,
    pub domain_sizes:BTreeMap<String,usize>,
    pub attributes:Vec<StoredAttribute>,
    pub active_index:i32,
    pub active_color_index:i32,
    pub default_color_index:i32,
    pub active_uv_index:i32,
    pub required:Vec<String>,
}
impl AttributeOwner{
    pub fn from_id_type(id_type:&str)->Self{
        let owner_type=match id_type{"ME"=>AttributeOwnerType::Mesh,"PT"=>AttributeOwnerType::PointCloud,
            "CV"=>AttributeOwnerType::Curves,"GP"=>AttributeOwnerType::GreasePencil,_=>AttributeOwnerType::Invalid};
        Self{owner_type,domain_sizes:BTreeMap::new(),attributes:Vec::new(),active_index:-1,
             active_color_index:-1,default_color_index:-1,active_uv_index:-1,required:Vec::new()}
    }
    pub fn is_valid(&self)->bool{self.owner_type!=AttributeOwnerType::Invalid}
    pub fn domain_size(&self,d:AttrDomain)->usize{self.domain_sizes.get(d.io_name()).copied().unwrap_or(0)}
    pub fn set_domain_size(&mut self,d:AttrDomain,n:usize){self.domain_sizes.insert(d.io_name().into(),n);}
    pub fn find(&self,n:&str)->Option<&StoredAttribute>{self.attributes.iter().find(|a|a.name==n)}
    pub fn find_mut(&mut self,n:&str)->Option<&mut StoredAttribute>{self.attributes.iter_mut().find(|a|a.name==n)}
}
pub fn calc_unique_name(owner:&AttributeOwner,name:&str)->String{
    if owner.find(name).is_none(){return name.into();}
    for n in 1..{let c=format!("{name}.{n:03}");if owner.find(&c).is_none(){return c;}}
    unreachable!()
}
fn name_valid_for_builtin(name:&str,domain:AttrDomain,ty:AttrType)->bool{
    // Built-in names have fixed domain/type; others are free.
    match name{
        "position"=>domain==AttrDomain::Point&&ty==AttrType::Float3,
        ".edge_verts"|".corner_vert"|".corner_edge"=>true,
        "material_index"=>domain==AttrDomain::Face&&ty==AttrType::Int32,
        _=>true,
    }
}
pub fn attribute_new(owner:&mut AttributeOwner,name:&str,domain:AttrDomain,ty:AttrType)->Option<usize>{
    if !owner.is_valid()||!name_valid_for_builtin(name,domain,ty){return None;}
    let unique=calc_unique_name(owner,name);
    let n=owner.domain_size(domain);
    owner.attributes.push(StoredAttribute{name:unique,domain,data_type:ty,values:vec![AttrValue::default_for(ty);n]});
    Some(owner.attributes.len()-1)
}
pub fn attribute_rename(owner:&mut AttributeOwner,old:&str,new:&str)->bool{
    if old==new{return true;}
    if owner.find(new).is_some(){return false;}
    let Some(attr)=owner.find(old) else{return false};
    if !name_valid_for_builtin(new,attr.domain,attr.data_type){return false;}
    owner.find_mut(old).unwrap().name=new.into();
    true
}
pub fn attribute_remove(owner:&mut AttributeOwner,name:&str)->bool{
    if owner.required.iter().any(|r|r==name){return false;}
    if let Some(i)=owner.attributes.iter().position(|a|a.name==name){
        owner.attributes.remove(i);
        if owner.active_index as usize==i{owner.active_index=-1;}
        else if owner.active_index as usize>i{owner.active_index-=1;}
        true
    }else{false}
}
pub fn attributes_length(owner:&AttributeOwner)->usize{owner.attributes.len()}
pub fn attribute_domain_size(owner:&AttributeOwner,domain:AttrDomain)->usize{owner.domain_size(domain)}
pub fn attribute_required(owner:&AttributeOwner,name:&str)->bool{owner.required.iter().any(|r|r==name)}
pub fn attributes_active_name_get(owner:&AttributeOwner)->Option<&str>{
    if owner.active_index<0{None}else{owner.attributes.get(owner.active_index as usize).map(|a|a.name.as_str())}
}
pub fn attributes_active_set(owner:&mut AttributeOwner,name:&str){
    owner.active_index=owner.attributes.iter().position(|a|a.name==name).map(|i|i as i32).unwrap_or(-1);
}
pub fn attributes_active_clear(owner:&mut AttributeOwner){owner.active_index=-1;}
pub fn attributes_active_index_validate(owner:&mut AttributeOwner){
    if owner.active_index as usize>=owner.attributes.len(){owner.active_index=-1;}
}
pub fn attribute_from_index(owner:&AttributeOwner,index:usize)->Option<&str>{
    owner.attributes.get(index).map(|a|a.name.as_str())
}
pub fn attribute_to_index(owner:&AttributeOwner,name:&str)->i32{
    owner.attributes.iter().position(|a|a.name==name).map(|i|i as i32).unwrap_or(-1)
}
fn color_attrs(owner:&AttributeOwner)->Vec<usize>{
    owner.attributes.iter().enumerate()
        .filter(|(_,a)|matches!(a.data_type,AttrType::ColorByte|AttrType::ColorFloat))
        .map(|(i,_)|i).collect()
}
fn clamp_color_index(owner:&AttributeOwner,index:i32)->i32{
    let n=color_attrs(owner).len() as i32;
    if n==0{-1}else{index.clamp(0,n-1)}
}
pub fn active_color_name(owner:&AttributeOwner)->Option<String>{
    let idxs=color_attrs(owner);
    idxs.get(owner.active_color_index.max(0) as usize).map(|&i|owner.attributes[i].name.clone())
}
pub fn default_color_name(owner:&AttributeOwner)->Option<String>{
    let idxs=color_attrs(owner);
    idxs.get(owner.default_color_index.max(0) as usize).map(|&i|owner.attributes[i].name.clone())
}
pub fn active_color_set(owner:&mut AttributeOwner,name:Option<&str>){
    match name{
        None=>owner.active_color_index=-1,
        Some(n)=>{let idxs=color_attrs(owner);
            owner.active_color_index=idxs.iter().position(|&i|owner.attributes[i].name==n).map(|p|p as i32).unwrap_or(-1);}
    }
    owner.active_color_index=if owner.active_color_index<0{-1}else{clamp_color_index(owner,owner.active_color_index)};
}
pub fn default_color_set(owner:&mut AttributeOwner,name:Option<&str>){
    match name{
        None=>owner.default_color_index=-1,
        Some(n)=>{let idxs=color_attrs(owner);
            owner.default_color_index=idxs.iter().position(|&i|owner.attributes[i].name==n).map(|p|p as i32).unwrap_or(-1);}
    }
}
pub fn color_find(owner:&AttributeOwner,name:&str)->bool{
    owner.find(name).map(|a|matches!(a.data_type,AttrType::ColorByte|AttrType::ColorFloat)).unwrap_or(false)
}
fn uv_attrs(owner:&AttributeOwner)->Vec<usize>{
    owner.attributes.iter().enumerate()
        .filter(|(_,a)|a.data_type==AttrType::Float2&&a.domain==AttrDomain::Corner)
        .map(|(i,_)|i).collect()
}
pub fn uv_map_pin_name_get(uv_map_name:&str)->String{ format!(".uv_pinned.{uv_map_name}") }
pub fn active_uv_name(owner:&AttributeOwner)->Option<String>{
    uv_attrs(owner).get(owner.active_uv_index.max(0) as usize).map(|&i|owner.attributes[i].name.clone())
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn owner_ops(){
   let mut o=AttributeOwner::from_id_type("ME");
   o.set_domain_size(AttrDomain::Point,4);
   assert!(attribute_new(&mut o,"position",AttrDomain::Point,AttrType::Float3).is_some());
   assert!(attribute_new(&mut o,"position",AttrDomain::Face,AttrType::Float).is_none());
   attribute_new(&mut o,"Col",AttrDomain::Corner,AttrType::ColorByte);
   assert!(color_find(&o,"Col"));
   attributes_active_set(&mut o,"position");
   assert_eq!(attributes_active_name_get(&o),Some("position"));
   assert!(attribute_rename(&mut o,"Col","Color"));
   assert_eq!(uv_map_pin_name_get("UVMap"),".uv_pinned.UVMap");
   o.required.push("position".into());
   assert!(!attribute_remove(&mut o,"position"));
   assert!(attribute_remove(&mut o,"Color"));
 }
}
