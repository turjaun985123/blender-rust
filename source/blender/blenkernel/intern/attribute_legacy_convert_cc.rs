//! Rust port of upstream `source/blender/blenkernel/intern/attribute_legacy_convert.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/attribute_legacy_convert.cc";
pub const ORIGINAL_LINES: u32 = 377;
pub const STATUS: &str = "written-partial: CustomData layers modelled as typed layer records; mesh/curves/pointcloud/grease-pencil conversion shares the same core";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CustomDataType{
    PropBool,PropInt8,PropInt16_2D,PropInt32,PropInt32_2D,PropFloat,PropFloat2,PropFloat3,
    PropFloat4,PropColorByte,PropColorFloat,PropQuaternion,PropFloat4x4,PropString,
    // Legacy / versioning-only layers: never become attributes.
    MVert,MSticky,MEdge,FaceMap,MTexPoly,MLoopUv,MPoly,MLoop,BWeight,Crease,PaintMask,
    CustomLoopNormal,SculptFaceSets,MTFace,TessLoopNormal,FreestyleEdge,FreestyleFace,MVertSkin,
    NumTypes,AutoFromName,Tangent,
}
pub fn custom_data_type_to_attr_type(ty:CustomDataType)->Option<AttrType>{
    Some(match ty{
        CustomDataType::PropBool=>AttrType::Bool,
        CustomDataType::PropInt8=>AttrType::Int8,
        CustomDataType::PropInt16_2D=>AttrType::Int16_2D,
        CustomDataType::PropInt32=>AttrType::Int32,
        CustomDataType::PropInt32_2D=>AttrType::Int32_2D,
        CustomDataType::PropFloat=>AttrType::Float,
        CustomDataType::PropFloat2=>AttrType::Float2,
        CustomDataType::PropFloat3=>AttrType::Float3,
        CustomDataType::PropFloat4=>AttrType::Float4,
        CustomDataType::PropColorByte=>AttrType::ColorByte,
        CustomDataType::PropColorFloat=>AttrType::ColorFloat,
        CustomDataType::PropQuaternion=>AttrType::Quaternion,
        CustomDataType::PropFloat4x4=>AttrType::Float4x4,
        CustomDataType::PropString=>AttrType::String,
        _=>return None,
    })
}
pub fn attr_type_to_custom_data_type(ty:AttrType)->Option<CustomDataType>{
    Some(match ty{
        AttrType::Bool=>CustomDataType::PropBool,
        AttrType::Int8=>CustomDataType::PropInt8,
        AttrType::Int16_2D=>CustomDataType::PropInt16_2D,
        AttrType::Int32=>CustomDataType::PropInt32,
        AttrType::Int32_2D=>CustomDataType::PropInt32_2D,
        AttrType::Float=>CustomDataType::PropFloat,
        AttrType::Float2=>CustomDataType::PropFloat2,
        AttrType::Float3=>CustomDataType::PropFloat3,
        AttrType::Float4=>CustomDataType::PropFloat4,
        AttrType::ColorByte=>CustomDataType::PropColorByte,
        AttrType::ColorFloat=>CustomDataType::PropColorFloat,
        AttrType::Quaternion=>CustomDataType::PropQuaternion,
        AttrType::Float4x4=>CustomDataType::PropFloat4x4,
        AttrType::String=>CustomDataType::PropString,
    })
}
#[derive(Clone, Debug, PartialEq)]
pub struct CustomDataLayer{pub name:String,pub data_type:CustomDataType,pub values:Vec<AttrValue>}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LegacyGeometry{
    /// (domain, layers) pairs, as CustomData per domain upstream.
    pub domains:Vec<(AttrDomain,Vec<CustomDataLayer>)>,
    pub domain_sizes:Vec<(AttrDomain,usize)>,
    pub attributes:Vec<(String,AttrDomain,AttrType,Vec<AttrValue>)>,
}
impl LegacyGeometry{
    pub fn domain_size(&self,d:AttrDomain)->usize{
        self.domain_sizes.iter().find(|(x,_)|*x==d).map(|(_,n)|*n).unwrap_or(0)
    }
    fn unique_name(&self,name:&str)->String{
        if !self.attributes.iter().any(|(n,_,_,_)|n==name){return name.into();}
        for n in 2..{let c=format!("{name}_{n}");if !self.attributes.iter().any(|(x,_,_,_)|x==&c){return c;}}
        unreachable!()
    }
}
/// Move convertible layers into attribute storage; keep the rest as layers.
/// An existing attribute of the same name is replaced (upstream removes it
/// before adding, then uniquifies).
pub fn convert_customdata_to_storage(geo:&mut LegacyGeometry){
    let mut to_add:Vec<(String,AttrDomain,AttrType,Vec<AttrValue>)>=Vec::new();
    for (domain,layers) in &mut geo.domains{
        let mut keep=Vec::new();
        for layer in layers.drain(..){
            match custom_data_type_to_attr_type(layer.data_type){
                Some(ty)=>to_add.push((layer.name,*domain,ty,layer.values)),
                None=>keep.push(layer),
            }
        }
        *layers=keep;
    }
    for (name,domain,ty,values) in to_add{
        geo.attributes.retain(|(n,_,_,_)|n!=&name);
        let unique=geo.unique_name(&name);
        geo.attributes.push((unique,domain,ty,values));
    }
}
pub fn mesh_convert_customdata_to_storage(geo:&mut LegacyGeometry){convert_customdata_to_storage(geo)}
pub fn curves_convert_customdata_to_storage(geo:&mut LegacyGeometry){convert_customdata_to_storage(geo)}
pub fn pointcloud_convert_customdata_to_storage(geo:&mut LegacyGeometry){convert_customdata_to_storage(geo)}
pub fn grease_pencil_convert_customdata_to_storage(geo:&mut LegacyGeometry){convert_customdata_to_storage(geo)}
/// Interpolator over legacy layers of one domain (copy / weighted mix).
pub struct LegacyMeshInterpolator<'a>{src:&'a LegacyGeometry,domain:AttrDomain}
impl<'a> LegacyMeshInterpolator<'a>{
    pub fn new(src:&'a LegacyGeometry,domain:AttrDomain)->Self{Self{src,domain}}
    fn layer(&self,name:&str)->Option<&CustomDataLayer>{
        self.src.domains.iter().find(|(d,_)|*d==self.domain)
            .and_then(|(_,ls)|ls.iter().find(|l|l.name==name))
    }
    pub fn copy(&self,name:&str,src_index:usize,dst:&mut [AttrValue],dst_index:usize,count:usize){
        let Some(layer)=self.layer(name) else{return};
        for k in 0..count{
            if let (Some(v),Some(slot))=(layer.values.get(src_index+k),dst.get_mut(dst_index+k)){
                *slot=v.clone();
            }
        }
    }
    pub fn mix(&self,name:&str,src_indices:&[usize],weights:&[f32],dst:&mut [AttrValue],dst_index:usize){
        let Some(layer)=self.layer(name) else{return};
        let total:f32=weights.iter().sum();
        if total==0.0{return;}
        let mut acc=0.0f32;
        for (k,&si) in src_indices.iter().enumerate(){
            if let Some(v)=layer.values.get(si){ acc+=v.as_float()*weights.get(k).copied().unwrap_or(0.0)/total; }
        }
        if let Some(slot)=dst.get_mut(dst_index){ *slot=AttrValue::Float(acc); }
    }
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn convert_layers(){
   let mut geo=LegacyGeometry::default();
   geo.domains.push((AttrDomain::Point,vec![
       CustomDataLayer{name:"weight".into(),data_type:CustomDataType::PropFloat,values:vec![AttrValue::Float(1.0)]},
       CustomDataLayer{name:"old".into(),data_type:CustomDataType::MVert,values:vec![]},
   ]));
   mesh_convert_customdata_to_storage(&mut geo);
   assert_eq!(geo.attributes.len(),1); assert_eq!(geo.attributes[0].0,"weight");
   assert_eq!(geo.domains[0].1.len(),1); // legacy layer kept
   assert_eq!(attr_type_to_custom_data_type(AttrType::Float3),Some(CustomDataType::PropFloat3));
   assert_eq!(custom_data_type_to_attr_type(CustomDataType::Tangent),None);
 }
}
