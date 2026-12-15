//! Rust port of upstream `source/blender/blenkernel/intern/attribute_storage.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/attribute_storage.cc";
pub const ORIGINAL_LINES: u32 = 661;
pub const STATUS: &str = "written-partial: blend DNA read/write modelled as field records; implicit sharing via Rc copy-on-write";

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

use std::collections::HashSet;
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq)]
pub enum AttrData { Single(AttrValue), Array(Rc<Vec<AttrValue>>) }
impl AttrData{
    pub fn len(&self,domain_size:usize)->usize{match self{Self::Single(_)=>domain_size,Self::Array(a)=>a.len()}}
    pub fn get(&self,i:usize)->Option<&AttrValue>{match self{Self::Single(v)=>Some(v),Self::Array(a)=>a.get(i)}}
    /// Copy-on-write: shared arrays are cloned before mutation (upstream
    /// `values_for_write` unshares when strong users > 1).
    pub fn values_for_write(&mut self)->&mut Vec<AttrValue>{
        match self{
            Self::Single(v)=>{ let v=v.clone(); *self=Self::Array(Rc::new(vec![v])); self.values_for_write() }
            Self::Array(a)=>Rc::make_mut(a),
        }
    }
    pub fn shared_users(&self)->usize{match self{Self::Single(_)=>1,Self::Array(a)=>Rc::strong_count(a)}}
}
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute { name:String, domain:AttrDomain, data_type:AttrType, data:AttrData }
impl Attribute{
    pub fn new(name:impl Into<String>,domain:AttrDomain,data_type:AttrType,data:AttrData)->Self{Self{name:name.into(),domain,data_type,data}}
    pub fn default_array(name:impl Into<String>,domain:AttrDomain,data_type:AttrType,domain_size:usize)->Self{
        Self::new(name,domain,data_type,AttrData::Array(Rc::new(vec![AttrValue::default_for(data_type);domain_size])))
    }
    pub fn name(&self)->&str{&self.name} pub fn domain(&self)->AttrDomain{self.domain}
    pub fn data_type(&self)->AttrType{self.data_type} pub fn data(&self)->&AttrData{&self.data}
    pub fn data_mut(&mut self)->&mut AttrData{&mut self.data}
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeStorage { attributes: Vec<Attribute> }
impl AttributeStorage{
    pub fn new()->Self{Self::default()}
    pub fn count(&self)->usize{self.attributes.len()}
    pub fn is_empty(&self)->bool{self.attributes.is_empty()}
    pub fn iter(&self)->impl Iterator<Item=&Attribute>{self.attributes.iter()}
    pub fn at_index(&self,i:usize)->Option<&Attribute>{self.attributes.get(i)}
    pub fn index_of(&self,name:&str)->Option<usize>{self.attributes.iter().position(|a|a.name==name)}
    pub fn lookup(&self,name:&str)->Option<&Attribute>{self.attributes.iter().find(|a|a.name==name)}
    pub fn lookup_mut(&mut self,name:&str)->Option<&mut Attribute>{self.attributes.iter_mut().find(|a|a.name==name)}
    pub fn add(&mut self,name:impl Into<String>,domain:AttrDomain,data_type:AttrType,data:AttrData)->&mut Attribute{
        self.attributes.push(Attribute::new(name,domain,data_type,data));
        self.attributes.last_mut().unwrap()
    }
    pub fn remove(&mut self,name:&str)->bool{
        if let Some(i)=self.index_of(name){self.attributes.remove(i);true}else{false}
    }
    pub fn remove_many(&mut self,names:&HashSet<String>)->bool{
        let before=self.attributes.len();
        self.attributes.retain(|a|!names.contains(&a.name));
        self.attributes.len()!=before
    }
    /// `foo` -> `foo`, then `foo_2`, `foo_3`, ... (first free suffix from 2,
    /// but skipping taken names; upstream scans existing suffixes).
    pub fn unique_name_calc(&self,name:&str)->String{
        if self.lookup(name).is_none(){return name.into();}
        for n in 2.. { let c=format!("{name}_{n}"); if self.lookup(&c).is_none(){return c;} }
        unreachable!()
    }
    pub fn rename(&mut self,old:&str,new_name:impl Into<String>)->bool{
        if let Some(a)=self.lookup_mut(old){a.name=new_name.into();true}else{false}
    }
    pub fn rename_many(&mut self,renames:&[(String,String)]){
        // Two-phase so swaps do not collide midway.
        for (old,_) in renames { if let Some(a)=self.lookup_mut(old){a.name=format!("\0tmp:{old}");} }
        for (old,new) in renames { let tmp=format!("\0tmp:{old}"); if let Some(a)=self.attributes.iter_mut().find(|a|a.name==tmp){a.name=new.clone();} }
    }
    pub fn resize(&mut self,domain:AttrDomain,new_size:usize){
        for a in &mut self.attributes{
            if a.domain!=domain{continue;}
            if let AttrData::Array(arr)=&mut a.data{
                let v=Rc::make_mut(arr);
                v.resize(new_size,AttrValue::default_for(a.data_type));
            }
        }
    }
    pub fn count_memory(&self)->usize{
        self.attributes.iter().map(|a|a.name.len()+a.data.len(0)*a.data_type.element_size()).sum()
    }
    pub fn foreach_working_space_color(&self,mut f:impl FnMut(&str,&AttrValue)){
        for a in &self.attributes{
            if matches!(a.data_type,AttrType::ColorByte|AttrType::ColorFloat){
                if let Some(v)=a.data.get(0){f(&a.name,v);}
            }
        }
    }
    // Blend IO model: (name, domain io-name, type io-name, values).
    pub fn blend_write(&self)->Vec<(String,String,String,Vec<AttrValue>)>{
        self.attributes.iter().map(|a|{
            let vals=match &a.data{AttrData::Single(v)=>vec![v.clone()],AttrData::Array(v)=>(**v).clone()};
            (a.name.clone(),a.domain.io_name().into(),a.data_type.io_name().into(),vals)
        }).collect()
    }
    pub fn blend_read(records:Vec<(String,String,String,Vec<AttrValue>)>)->Option<Self>{
        let mut s=Self::new();
        for (name,domain,ty,vals) in records{
            s.add(name,AttrDomain::from_io_name(&domain)?,AttrType::from_io_name(&ty)?,AttrData::Array(Rc::new(vals)));
        }
        Some(s)
    }
}
pub fn read_attr_type(dna_type:i16)->Option<AttrType>{
    Some(match dna_type{0=>AttrType::Bool,1=>AttrType::Int8,2=>AttrType::Int32,3=>AttrType::Float,4=>AttrType::Float2,5=>AttrType::Float3,6=>AttrType::ColorByte,7=>AttrType::ColorFloat,_=>return None})
}
pub fn read_attr_domain(dna_domain:i8)->Option<AttrDomain>{
    Some(match dna_domain{0=>AttrDomain::Point,1=>AttrDomain::Edge,2=>AttrDomain::Face,3=>AttrDomain::Corner,4=>AttrDomain::Curve,5=>AttrDomain::Instance,6=>AttrDomain::Layer,_=>return None})
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn storage_ops(){
   let mut s=AttributeStorage::new();
   s.add("foo",AttrDomain::Corner,AttrType::Float,AttrData::Array(Rc::new(vec![AttrValue::Float(1.5);4])));
   assert_eq!(s.count(),1); assert_eq!(s.lookup("foo").unwrap().domain(),AttrDomain::Corner);
   assert_eq!(s.unique_name_calc("foo"),"foo_2");
   s.resize(AttrDomain::Corner,2);
   assert_eq!(s.lookup("foo").unwrap().data().len(0),2);
   assert!(s.rename("foo","bar")); assert!(s.remove("bar")); assert!(s.is_empty());
 }
}
