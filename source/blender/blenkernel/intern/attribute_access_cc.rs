//! Rust port of upstream `source/blender/blenkernel/intern/attribute_access.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/attribute_access.cc";
pub const ORIGINAL_LINES: u32 = 1036;
pub const STATUS: &str = "written-partial: geometry-component providers (mesh/curves/etc.) modelled as domain-size maps + storage; field evaluation modelled as value vectors";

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

use std::collections::{BTreeMap,HashMap,HashSet};
pub const NO_PROCEDURAL_ACCESS_MESSAGE:&str="Attribute is not accessible procedurally";
pub fn allow_procedural_attribute_access(name:&str)->bool{
    for prefix in [".corner",".edge",".select",".sculpt",".hide",".uv"]{
        if name.starts_with(prefix){return false;}
    }
    if name==".reference_index"{return false;}
    if name.starts_with(".uv_pinned."){return false;}
    true
}
pub fn attribute_type_to_cpp_type(ty:AttrType)->&'static str{
    match ty{AttrType::Bool=>"bool",AttrType::Int8=>"int8_t",AttrType::Int16_2D=>"short2",AttrType::Int32=>"int",AttrType::Int32_2D=>"int2",AttrType::Float=>"float",AttrType::Float2=>"float2",AttrType::Float3=>"float3",AttrType::Float4=>"float4",AttrType::ColorByte=>"ColorGeometry4b",AttrType::ColorFloat=>"ColorGeometry4f",AttrType::Quaternion=>"Quaternion",AttrType::Float4x4=>"float4x4",AttrType::String=>"std::string"}
}
pub fn cpp_type_to_attribute_type(name:&str)->Option<AttrType>{
    [AttrType::Bool,AttrType::Int8,AttrType::Int16_2D,AttrType::Int32,AttrType::Int32_2D,AttrType::Float,AttrType::Float2,AttrType::Float3,AttrType::Float4,AttrType::ColorByte,AttrType::ColorFloat,AttrType::Quaternion,AttrType::Float4x4,AttrType::String]
        .into_iter().find(|t|attribute_type_to_cpp_type(*t)==name)
}
fn complexity(ty:AttrType)->i32{match ty{
    AttrType::Bool=>0,AttrType::Int8=>1,AttrType::Int32=>2,AttrType::Float=>3,AttrType::Int16_2D=>4,
    AttrType::Int32_2D=>5,AttrType::Float2=>6,AttrType::Float3=>7,AttrType::Float4=>8,
    AttrType::ColorByte=>9,AttrType::Quaternion=>10,AttrType::ColorFloat=>11,AttrType::Float4x4=>12,AttrType::String=>13}}
pub fn attribute_data_type_highest_complexity(types:&[AttrType])->AttrType{
    types.iter().copied().max_by_key(|t|complexity(*t)).unwrap_or(AttrType::Float)
}
fn domain_priority(d:AttrDomain)->i32{match d{
    AttrDomain::Instance=>0,AttrDomain::Layer=>1,AttrDomain::Curve=>2,AttrDomain::Face=>3,
    AttrDomain::Edge=>4,AttrDomain::Point=>5,AttrDomain::Corner=>6}}
pub fn attribute_domain_highest_priority(domains:&[AttrDomain])->AttrDomain{
    domains.iter().copied().max_by_key(|d|domain_priority(*d)).unwrap_or(AttrDomain::Corner)
}
#[derive(Clone, Debug, PartialEq)]
pub struct StoredAttribute{pub name:String,pub domain:AttrDomain,pub data_type:AttrType,pub values:Vec<AttrValue>,pub is_single:bool,pub anonymous:bool}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryAttributes{
    pub domain_sizes:BTreeMap<String,usize>,
    pub attributes:Vec<StoredAttribute>,
}
impl GeometryAttributes{
    pub fn domain_size(&self,d:AttrDomain)->usize{self.domain_sizes.get(d.io_name()).copied().unwrap_or(0)}
    pub fn set_domain_size(&mut self,d:AttrDomain,n:usize){self.domain_sizes.insert(d.io_name().into(),n);}
    pub fn find(&self,name:&str)->Option<&StoredAttribute>{self.attributes.iter().find(|a|a.name==name)}
    pub fn find_mut(&mut self,name:&str)->Option<&mut StoredAttribute>{self.attributes.iter_mut().find(|a|a.name==name)}
}
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeReader{pub domain:AttrDomain,pub data_type:AttrType,pub values:Vec<AttrValue>}
impl AttributeReader{
    pub fn get(&self,i:usize)->Option<&AttrValue>{self.values.get(i).or_else(||self.values.first())}
    pub fn adapted(&self,to_type:Option<AttrType>,to_domain:Option<AttrDomain>,domain_size:usize)->Self{
        let ty=to_type.unwrap_or(self.data_type);
        let mut values:Vec<AttrValue>=self.values.iter().map(|v|v.convert(ty)).collect();
        if let Some(d)=to_domain{
            if d!=self.domain && domain_size>0{
                // Domain adaptation model: broadcast/truncate to target size
                // (real interpolation needs topology, supplied by providers).
                let fill=values.first().cloned().unwrap_or_else(||AttrValue::default_for(ty));
                values.resize(domain_size,fill);
            }
            return Self{domain:d,data_type:ty,values};
        }
        Self{domain:self.domain,data_type:ty,values}
    }
}
pub struct AttributeAccessor<'a>{geo:&'a GeometryAttributes}
impl<'a> AttributeAccessor<'a>{
    pub fn new(geo:&'a GeometryAttributes)->Self{Self{geo}}
    pub fn lookup(&self,name:&str,domain:Option<AttrDomain>,data_type:Option<AttrType>)->Option<AttributeReader>{
        let a=self.geo.find(name)?;
        let reader=AttributeReader{domain:a.domain,data_type:a.data_type,values:a.values.clone()};
        Some(reader.adapted(data_type,domain,domain.map(|d|self.geo.domain_size(d)).unwrap_or(0)))
    }
    pub fn lookup_or_default(&self,name:&str,domain:AttrDomain,data_type:AttrType,default:AttrValue)->AttributeReader{
        self.lookup(name,Some(domain),Some(data_type)).unwrap_or_else(||AttributeReader{
            domain,data_type,values:vec![default;self.geo.domain_size(domain)]})
    }
    pub fn all_names(&self)->HashSet<String>{self.geo.attributes.iter().map(|a|a.name.clone()).collect()}
    pub fn has_anonymous(&self)->bool{self.geo.attributes.iter().any(|a|a.anonymous)}
    pub fn domain_size(&self,d:AttrDomain)->usize{self.geo.domain_size(d)}
}
pub struct MutableAttributeAccessor<'a>{geo:&'a mut GeometryAttributes}
impl<'a> MutableAttributeAccessor<'a>{
    pub fn new(geo:&'a mut GeometryAttributes)->Self{Self{geo}}
    pub fn as_accessor(&self)->AttributeAccessor<'_>{AttributeAccessor::new(self.geo)}
    pub fn remove_anonymous(&mut self){self.geo.attributes.retain(|a|!a.anonymous);}
    pub fn remove(&mut self,name:&str)->bool{
        if let Some(i)=self.geo.attributes.iter().position(|a|a.name==name){self.geo.attributes.remove(i);true}else{false}
    }
    pub fn lookup_for_write(&mut self,name:&str)->Option<&mut StoredAttribute>{self.geo.find_mut(name)}
    pub fn lookup_or_add_for_write(&mut self,name:&str,domain:AttrDomain,data_type:AttrType)->&mut StoredAttribute{
        if self.geo.find(name).is_none(){
            let n=self.geo.domain_size(domain);
            self.geo.attributes.push(StoredAttribute{name:name.into(),domain,data_type,
                values:vec![AttrValue::default_for(data_type);n],is_single:false,anonymous:name.starts_with('.')});
        }
        self.geo.find_mut(name).unwrap()
    }
    pub fn ensure_for_write(&mut self,name:&str,domain:AttrDomain,data_type:AttrType)->&mut StoredAttribute{
        // Replace if domain/type mismatch.
        let mismatch=self.geo.find(name).map(|a|a.domain!=domain||a.data_type!=data_type).unwrap_or(false);
        if mismatch{self.remove(name);}
        self.lookup_or_add_for_write(name,domain,data_type)
    }
    pub fn rename(&mut self,old:&str,new:&str)->bool{
        if self.geo.find(new).is_some(){return false;}
        if let Some(a)=self.geo.find_mut(old){a.name=new.into();true}else{false}
    }
    pub fn rename_map(&mut self,map:&HashMap<String,String>)->HashSet<String>{
        let mut done=HashSet::new();
        for (old,new) in map{ if self.rename(old,new){done.insert(old.clone());} }
        done
    }
}
/// Validator: fields referencing non-procedural attributes are replaced by defaults.
pub fn validate_field_names(names:&[String])->Vec<String>{
    names.iter().filter(|n|allow_procedural_attribute_access(n)).cloned().collect()
}
#[derive(Clone, Debug)]
pub struct AttributeTransferData{pub name:String,pub domain:AttrDomain,pub data_type:AttrType,pub values:Vec<AttrValue>}
pub fn retrieve_attributes_for_transfer(src:&GeometryAttributes,skip:&HashSet<String>)->Vec<AttributeTransferData>{
    src.attributes.iter().filter(|a|!skip.contains(&a.name))
        .map(|a|AttributeTransferData{name:a.name.clone(),domain:a.domain,data_type:a.data_type,values:a.values.clone()}).collect()
}
/// Gather `src` values at `indices` into `dst` (creating attributes as needed).
/// Single-value sources broadcast; out-of-range indices get the default.
pub fn gather_attributes(src:&GeometryAttributes,dst:&mut GeometryAttributes,indices:&[usize],domain:AttrDomain){
    for a in &src.attributes{
        if a.domain!=domain{continue;}
        let values:Vec<AttrValue>=indices.iter().map(|&i|{
            if a.is_single{a.values.first().cloned()}else{a.values.get(i).cloned()}
                .unwrap_or_else(||AttrValue::default_for(a.data_type))
        }).collect();
        match dst.find_mut(&a.name){
            Some(existing)=>{existing.values=values;existing.domain=domain;existing.data_type=a.data_type;}
            None=>dst.attributes.push(StoredAttribute{name:a.name.clone(),domain,data_type:a.data_type,values,is_single:false,anonymous:a.anonymous}),
        }
    }
}
pub fn gather_attributes_group_to_group(src:&GeometryAttributes,dst:&mut GeometryAttributes,src_indices:&[usize],dst_indices:&[usize],domain:AttrDomain){
    let mut tmp=GeometryAttributes::default(); tmp.domain_sizes=dst.domain_sizes.clone();
    gather_attributes(src,&mut tmp,src_indices,domain);
    for a in tmp.attributes{
        let size=dst.domain_size(domain);
        let entry=match dst.find_mut(&a.name){
            Some(e)=>e,
            None=>{dst.attributes.push(StoredAttribute{name:a.name.clone(),domain,data_type:a.data_type,
                values:vec![AttrValue::default_for(a.data_type);size],is_single:false,anonymous:a.anonymous});
                dst.find_mut(&a.name).unwrap()}
        };
        for (k,&di) in dst_indices.iter().enumerate(){
            if di<entry.values.len(){ if let Some(v)=a.values.get(k){entry.values[di]=v.clone();} }
        }
    }
}
pub fn copy_attributes(src:&GeometryAttributes,dst:&mut GeometryAttributes){
    for a in &src.attributes{
        match dst.find_mut(&a.name){
            Some(e)=>{*e=a.clone();}
            None=>dst.attributes.push(a.clone()),
        }
    }
}
pub fn fill_attribute_range_default(dst:&mut GeometryAttributes,name:&str,range:std::ops::Range<usize>){
    if let Some(a)=dst.find_mut(name){
        let d=AttrValue::default_for(a.data_type);
        for i in range{ if i<a.values.len(){a.values[i]=d.clone();} }
    }
}
/// Transform a custom-normal (float3) attribute by the normal matrix
/// (inverse-transpose approximated by the upper 3x3; renormalized).
pub fn transform_custom_normal_attribute(values:&mut [AttrValue],m:&[f32;16]){
    for v in values{
        if let AttrValue::Vec3(n)=v{
            let x=m[0]*n[0]+m[4]*n[1]+m[8]*n[2];
            let y=m[1]*n[0]+m[5]*n[1]+m[9]*n[2];
            let z=m[2]*n[0]+m[6]*n[1]+m[10]*n[2];
            let len=(x*x+y*y+z*z).sqrt();
            *n=if len>0.0{[x/len,y/len,z/len]}else{[0.0,0.0,1.0]};
        }
    }
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn accessor_flow(){
   assert!(!allow_procedural_attribute_access(".select_vert"));
   assert!(allow_procedural_attribute_access("position"));
   assert_eq!(attribute_data_type_highest_complexity(&[AttrType::Bool,AttrType::Float3]),AttrType::Float3);
   assert_eq!(attribute_domain_highest_priority(&[AttrDomain::Face,AttrDomain::Corner]),AttrDomain::Corner);
   let mut geo=GeometryAttributes::default(); geo.set_domain_size(AttrDomain::Point,3);
   { let mut m=MutableAttributeAccessor::new(&mut geo);
     m.lookup_or_add_for_write("weight",AttrDomain::Point,AttrType::Float).values[1]=AttrValue::Float(0.5); }
   let acc=AttributeAccessor::new(&geo);
   let r=acc.lookup("weight",None,Some(AttrType::Int32)).unwrap();
   assert_eq!(r.values[1],AttrValue::Int(0));
   assert!(acc.all_names().contains("weight"));
 }
}
