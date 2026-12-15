//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_abstract.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_abstract.cc";
pub const ORIGINAL_LINES: u32 = 587;
pub const STATUS: &str = "written-partial: pxr stage/prim authoring, sparse value writer, material creation, bbox cache extent computation";


use std::collections::{HashMap,HashSet};
pub fn make_safe_name(name:&str,allow_unicode:bool)->String{
 if name.is_empty(){return "_".into();}
 let mut out=String::new();let mut first=true;
 if name.chars().next().map_or(false,|c|c.is_ascii_digit()){out.push('_');first=false;}
 for c in name.chars(){
  let ok=c=='_'||if allow_unicode{if first{c.is_alphabetic()}else{c.is_alphanumeric()}}
   else if first{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()};
  out.push(if ok{c}else{'_'});first=false;
 }out}
#[derive(Clone,Debug,Default,PartialEq)] pub enum PropValue{#[default] None,Int(i32),Float(f32),Double(f64),Bool(bool),String(String),FloatArray(Vec<f32>),DoubleArray(Vec<f64>),IntArray(Vec<i32>),Group,Id}
#[derive(Clone,Debug,Default)] pub struct IdProperty{pub name:String,pub value:PropValue}
#[derive(Clone,Debug,Default)] pub struct Prim{
 pub path:String,pub type_name:String,pub attrs:HashMap<String,(String,PropValue)>,
 pub display_name:String,pub instanceable:bool,pub reference:Option<String>,
 pub accessibility:Vec<(String,String,String)>}
impl Prim{
 pub fn create_attribute(&mut self,name:&str,type_name:&str,value:PropValue){
  self.attrs.insert(name.to_string(),(type_name.to_string(),value));}}
#[derive(Clone,Debug,Default)] pub struct ExportParams{
 pub export_animation:bool,pub export_custom_properties:bool,pub author_blender_name:bool,
 pub allow_unicode:bool,pub use_instancing:bool,pub root_prim_path:String,
 pub custom_properties_namespace:String}
#[derive(Clone,Debug,Default)] pub struct HierarchyContext{
 pub object_name:String,pub object_type:String,pub active_uv:String,
 pub export_path:String,pub original_export_path:String,pub higher_up_export_path:String,
 pub is_prototype:bool,pub is_instance:bool,pub visible:bool}
pub const ACCESSIBILITY_BASE_NAMES:[&str;3]=["label","description","priority"];
pub fn parse_accessibility_property_name(name:&str,allow_unicode:bool)->Option<(String,String)>{
 let tokens:Vec<&str>=name.split(':').collect();
 if tokens.len()==3&&tokens[0]=="accessibility"&&ACCESSIBILITY_BASE_NAMES.contains(&tokens[2]){
  return Some((make_safe_name(tokens[1],allow_unicode),tokens[2].to_string()));
 }
 None}
pub fn is_valid_accessibility_priority(token:&str)->bool{matches!(token,"low"|"standard"|"high")}
pub fn vector_type_name(value:&PropValue)->Option<&'static str>{
 match value{
  PropValue::FloatArray(v)=>match v.len(){2=>Some("Float2"),3=>Some("Float3"),4=>Some("Float4"),_=>None},
  PropValue::DoubleArray(v)=>match v.len(){2=>Some("Double2"),3=>Some("Double3"),4=>Some("Double4"),_=>None},
  PropValue::IntArray(v)=>match v.len(){2=>Some("Int2"),3=>Some("Int3"),4=>Some("Int4"),_=>None},
  _=>None}}
#[derive(Clone,Debug)] pub struct UsdAbstractWriter{
 pub usd_path:String,pub export_file_path:String,pub params:ExportParams,pub time_code:f64,
 pub frame_has_been_written:bool,pub is_animated:bool,
 pub materials:HashMap<String,Prim>,pub prim_map:Vec<(String,String)>,pub warnings:Vec<String>}
impl UsdAbstractWriter{
 pub fn new(usd_path:String,params:ExportParams)->Self{
  Self{usd_path,export_file_path:String::new(),params,time_code:0.0,
   frame_has_been_written:false,is_animated:false,materials:HashMap::new(),prim_map:vec![],warnings:vec![]}}
 pub fn is_supported(&self)->bool{true}
 pub fn get_export_time_code(&self)->Option<f64>{if self.is_animated{Some(self.time_code)}else{None}}
 /// First frame decides animation; later frames skipped when not animated.
 pub fn write<F:FnMut(&mut Self,&HierarchyContext)>(&mut self,ctx:&HierarchyContext,check_animated:bool,mut do_write:F){
  if !self.frame_has_been_written{
   self.is_animated=self.params.export_animation&&check_animated;
  }else if !self.is_animated{return;}
  do_write(self,ctx);
  self.frame_has_been_written=true;}
 pub fn get_material_library_path(&self)->String{format!("{}/_materials",self.params.root_prim_path)}
 pub fn get_proto_material_root_path(&self,ctx:&HierarchyContext)->String{
  format!("{}{}/_materials",self.params.root_prim_path,ctx.higher_up_export_path)}
 pub fn ensure_usd_material_created(&mut self,ctx:&HierarchyContext,material_name:&str)->String{
  let safe=make_safe_name(material_name,self.params.allow_unicode);
  let path=format!("{}/{}",self.get_material_library_path(),safe);
  if !self.materials.contains_key(&path){
   let mut prim=Prim{path:path.clone(),type_name:"Material".into(),..Default::default()};
   self.write_id_properties(&mut prim,material_name,false,&[]);
   self.materials.insert(path.clone(),prim);
   self.add_to_prim_map(&path,material_name);
  }
  let _=ctx;path}
 pub fn ensure_usd_material(&mut self,ctx:&HierarchyContext,material_name:&str)->String{
  let library=self.ensure_usd_material_created(ctx,material_name);
  if !(self.params.use_instancing&&ctx.is_prototype){return library;}
  let leaf=library.rsplit('/').next().unwrap_or("").to_string();
  let proto_path=format!("{}/{}",self.get_proto_material_root_path(ctx),leaf);
  let mut prim=Prim{path:proto_path.clone(),type_name:"Material".into(),reference:Some(library),..Default::default()};
  prim.instanceable=false;
  self.materials.insert(proto_path.clone(),prim);
  proto_path}
 pub fn write_visibility(&self,ctx:&HierarchyContext,prim:&mut Prim){
  let token=if ctx.visible{"inherited"}else{"invisible"};
  prim.create_attribute("visibility","Token",PropValue::String(token.into()));}
 pub fn mark_as_instance(&mut self,ctx:&HierarchyContext,prim:&mut Prim)->bool{
  if ctx.export_path==ctx.original_export_path{
   self.warnings.push(format!("Reference error: export path matches reference path: {}",ctx.export_path));
   return false;}
  if ctx.original_export_path.is_empty()||!ctx.original_export_path.starts_with('/'){return false;}
  let ref_path=format!("{}{}",self.params.root_prim_path,ctx.original_export_path);
  prim.reference=Some(ref_path);prim.instanceable=true;true}
 pub fn write_id_properties(&self,prim:&mut Prim,id_name:&str,is_object:bool,props:&[IdProperty]){
  if !self.params.export_custom_properties{return;}
  if self.params.author_blender_name{
   let attr=if is_object{"userProperties:blender:object_name"}else{"userProperties:blender:data_name"};
   prim.create_attribute(attr,"String",PropValue::String(id_name.to_string()));
  }
  self.write_user_properties(prim,props);}
 pub fn write_user_properties(&self,prim:&mut Prim,props:&[IdProperty]){
  for prop in props{
   if prop.name=="displayName"{
    if let PropValue::String(s)=&prop.value{prim.display_name=s.clone();}
    continue;}
   if let Some((ns,base))=parse_accessibility_property_name(&prop.name,self.params.allow_unicode){
    if let PropValue::String(s)=&prop.value{
     if base!="priority"||is_valid_accessibility_priority(s){
      prim.accessibility.push((ns,base,s.clone()));
     }}
    continue;}
   let mut parts:Vec<String>=prop.name.split(':').map(|s|s.to_string()).collect();
   if !self.params.custom_properties_namespace.is_empty()&&parts.len()<2{
    parts.insert(0,self.params.custom_properties_namespace.clone());}
   let token=parts.iter().map(|p|make_safe_name(p,self.params.allow_unicode))
    .collect::<Vec<_>>().join(":");
   if prim.attrs.contains_key(&token){continue;}
   let (type_name,value)=match &prop.value{
    PropValue::Int(v)=>("Int",PropValue::Int(*v)),
    PropValue::Float(v)=>("Float",PropValue::Float(*v)),
    PropValue::Double(v)=>("Double",PropValue::Double(*v)),
    PropValue::String(s)=>("String",PropValue::String(s.clone())),
    PropValue::Bool(b)=>("Bool",PropValue::Bool(*b)),
    PropValue::FloatArray(_)|PropValue::DoubleArray(_)|PropValue::IntArray(_)=>{
     match vector_type_name(&prop.value){Some(t)=>(t,prop.value.clone()),None=>continue}},
    _=>continue, // group/id/array-of-id unsupported
   };
   prim.create_attribute(&token,type_name,value);
  }}
 pub fn author_extent(&self,prim:&mut Prim,bounds:Option<([f32;3],[f32;3])>){
  let (min,max)=bounds.unwrap_or(([0.0;3],[0.0;3]));
  let flat=vec![min[0],min[1],min[2],max[0],max[1],max[2]];
  prim.create_attribute("extent","Float3Array",PropValue::FloatArray(flat));}
 pub fn author_extent_from_points(&self,prim:&mut Prim,points:&[[f32;3]]){
  if points.is_empty(){self.author_extent(prim,None);return;}
  let mut min=[f32::INFINITY;3];let mut max=[f32::NEG_INFINITY;3];
  for p in points{for k in 0..3{min[k]=min[k].min(p[k]);max[k]=max[k].max(p[k]);}}
  self.author_extent(prim,Some((min,max)));}
 pub fn add_to_prim_map(&mut self,path:&str,id_name:&str){self.prim_map.push((path.to_string(),id_name.to_string()));}
 pub fn existing_attr_names(prim:&Prim)->HashSet<String>{prim.attrs.keys().cloned().collect()}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn write_frames(){let mut p=ExportParams::default();p.export_animation=false;
  let mut w=UsdAbstractWriter::new("/x".into(),p);let ctx=HierarchyContext::default();
  let mut count=0;w.write(&ctx,true,|_,_|count+=1);w.write(&ctx,true,|_,_|count+=1);
  assert_eq!(count,1);}
 #[test] fn user_props(){let mut p=ExportParams::default();p.export_custom_properties=true;
  p.custom_properties_namespace="userProperties".into();
  let w=UsdAbstractWriter::new("/x".into(),p);let mut prim=Prim::default();
  w.write_user_properties(&mut prim,&[
   IdProperty{name:"displayName".into(),value:PropValue::String("Hi".into())},
   IdProperty{name:"my prop".into(),value:PropValue::Int(3)},
   IdProperty{name:"accessibility:ns:priority".into(),value:PropValue::String("urgent".into())},
   IdProperty{name:"vec".into(),value:PropValue::FloatArray(vec![1.0,2.0,3.0])}]);
  assert_eq!(prim.display_name,"Hi");
  assert!(prim.attrs.contains_key("userProperties:my_prop"));
  assert!(prim.accessibility.is_empty());
  assert_eq!(prim.attrs["userProperties:vec"].0,"Float3");}
 #[test] fn instance_ref(){let mut w=UsdAbstractWriter::new("/x".into(),ExportParams::default());
  let ctx=HierarchyContext{export_path:"/a".into(),original_export_path:"/a".into(),..Default::default()};
  let mut prim=Prim::default();assert!(!w.mark_as_instance(&ctx,&mut prim));}}
