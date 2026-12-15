//! Grease Pencil stroke point/stroke proxies.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/grease_pencil/stroke.py";
pub const ORIGINAL_LINES: u32 = 408;
pub const STATUS: &str = "written-partial: bpy drawing/attribute storage omitted (in-memory attribute store stand-in); attribute tables, slice logic and stroke/point/handle proxies ported";

use std::collections::HashMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BezierHandle{Left=1,Right=2}
impl BezierHandle{pub fn name(self)->&'static str{match self{Self::Left=>"left",Self::Right=>"right"}}}
pub const VALUE_TYPES:&[&str]=&["FLOAT","INT","STRING","BOOLEAN","INT8","INT32_2D","QUATERNION","FLOAT4X4"];
pub const VECTOR_TYPES:&[&str]=&["FLOAT_VECTOR"];
pub const COLOR_TYPES:&[&str]=&["FLOAT_COLOR","BYTE_COLOR"];
pub fn attribute_field(ty:&str)->Result<&'static str,String>{
 if VALUE_TYPES.contains(&ty){Ok("value")}
 else if VECTOR_TYPES.contains(&ty){Ok("vector")}
 else if COLOR_TYPES.contains(&ty){Ok("color")}
 else{Err(format!("Unknown type {ty:?}"))}}
#[derive(Clone,Debug,PartialEq)] pub enum AttrValue{Float(f64),Int(i64),Bool(bool),
 Vector([f64;3]),Color([f64;4]),Str(String)}
#[derive(Clone,Debug)] pub struct Attribute{pub ty:String,pub domain:String,pub data:Vec<AttrValue>}
#[derive(Clone,Debug,Default)] pub struct AttributeStore{pub attrs:HashMap<String,Attribute>,
 pub domain_sizes:HashMap<String,usize>}
impl AttributeStore{
 pub fn get(&self,name:&str)->Option<&Attribute>{self.attrs.get(name)}
 pub fn new_attribute(&mut self,name:&str,ty:&str,domain:&str)->bool{
  let size=*self.domain_sizes.get(domain).unwrap_or(&0);
  self.attrs.insert(name.into(),Attribute{ty:ty.into(),domain:domain.into(),
   data:vec![AttrValue::Float(0.0);size]});true}
 pub fn domain_size(&self,domain:&str)->usize{*self.domain_sizes.get(domain).unwrap_or(&0)}}
pub struct AttributeGetterSetter{pub index:usize,pub domain:String}
impl AttributeGetterSetter{
 pub fn get_attribute(&self,store:&AttributeStore,name:&str,ty:&str,default:AttrValue)
  ->Result<AttrValue,String>{
  attribute_field(ty)?;
  match store.get(name){Some(a)=>Ok(a.data.get(self.index).cloned().unwrap_or(default)),
   None=>Ok(default)}}
 pub fn set_attribute(&self,store:&mut AttributeStore,name:&str,ty:&str,value:AttrValue,
  default:AttrValue)->Result<(),String>{
  attribute_field(ty)?;
  if !store.attrs.contains_key(name){
   if !store.new_attribute(name,ty,&self.domain){
    return Err(format!("Could not create attribute {name} of type {ty:?}"));}
   let num=store.domain_size(&self.domain);
   if let Some(a)=store.attrs.get_mut(name){
    for i in 0..num.min(a.data.len()){a.data[i]=default.clone();}}}
  if let Some(a)=store.attrs.get_mut(name){
   if self.index<a.data.len(){a.data[self.index]=value;}}
  Ok(())}}
#[derive(Clone,Copy,Debug)] pub struct SliceHelper{pub start:i64,pub stop:i64,pub size:i64}
#[derive(Clone,Copy,Debug,PartialEq)] pub enum SliceKey{Index(i64),Range(i64,i64)}
impl SliceHelper{
 pub fn new(start:i64,stop:i64)->Self{Self{start,stop,size:stop-start}}
 pub fn len(&self)->i64{self.size}
 pub fn is_valid_index(&self,key:i64)->bool{
  if self.size<=0{return false;}
  if key<0{key.abs()<=self.size}else{key.abs()<self.size}}
 pub fn getitem_index(&self,key:i64)->Result<i64,String>{
  if !self.is_valid_index(key){return Err(format!("Key {key} is out of range"));}
  Ok(self.start+key.rem_euclid(self.size))}
 pub fn getitem_slice(&self,start:Option<i64>,stop:Option<i64>,step:Option<i64>)
  ->Result<(i64,i64),String>{
  if step.map(|s|s!=1).unwrap_or(false){return Err("Step values != 1 not supported".into());}
  let mut start=start.unwrap_or(0);let mut stop=stop.unwrap_or(self.size);
  if start<0{start+=self.size;} if stop<0{stop+=self.size;}
  start=start.clamp(0,self.size);stop=stop.clamp(0,self.size);
  Ok((self.start+start,self.start+stop))}}
/// (prop_name, attribute_name, type, default, doc)
pub const POINT_ATTRIBUTES:&[(&str,&str,&str,&str,&str)]=&[
 ("radius","radius","FLOAT","0.01","The radius of the point."),
 ("opacity","opacity","FLOAT","1.0","The opacity of the point."),
 ("vertex_color","vertex_color","FLOAT_COLOR","(0,0,0,0)","The color for this point. The alpha value is used as a mix factor with the base color of the stroke."),
 ("rotation","rotation","FLOAT","0.0","The rotation for this point. Used to rotate textures."),
 ("delta_time","delta_time","FLOAT","0.0","The time delta in seconds since the start of the stroke.")];
pub const STROKE_ATTRIBUTES:&[(&str,&str,&str,&str,&str)]=&[
 ("cyclic","cyclic","BOOLEAN","false","The closed state for this stroke."),
 ("material_index","material_index","INT","0","The index of the material for this stroke."),
 ("fill_id","fill_id","INT","0","The fill id of this stroke."),
 ("hide_stroke","hide_stroke","BOOLEAN","false","The stroke visibility state."),
 ("softness","softness","FLOAT","0.0","Used by the renderer to generate a soft gradient from the stroke center line to the edges."),
 ("start_cap","start_cap","INT8","0","The type of start cap of this stroke."),
 ("end_cap","end_cap","INT8","0","The type of end cap of this stroke."),
 ("aspect_ratio","aspect_ratio","FLOAT","1.0","The aspect ratio (x/y) used for textures. "),
 ("fill_opacity","fill_opacity","FLOAT","1.0","The opacity of the fill."),
 ("fill_color","fill_color","FLOAT_COLOR","(0,0,0,0)","The color of the fill."),
 ("time_start","init_time","FLOAT","0.0","A time value for when the stroke was created.")];
pub const BEZIER_CURVE_TYPE:i64=2;
#[derive(Clone,Copy,Debug)] pub struct StrokePoint{pub curve_index:usize,pub point_index:usize}
impl StrokePoint{
 pub fn position(&self,store:&AttributeStore)->[f64;3]{
  match store.get("position").and_then(|a|a.data.get(self.point_index)){
   Some(AttrValue::Vector(v))=>*v,_=>[0.0;3]}}
 pub fn set_position(&self,store:&mut AttributeStore,value:[f64;3])->bool{
  // Returns true when positions changed (original tags the drawing).
  if let Some(a)=store.attrs.get_mut("position"){
   if self.point_index<a.data.len(){a.data[self.point_index]=AttrValue::Vector(value);return true;}}
  false}
 pub fn select(&self,store:&AttributeStore)->bool{
  match store.get(".selection"){Some(a)=>{
    let idx=if a.domain=="CURVE"{self.curve_index}else{self.point_index};
    matches!(a.data.get(idx),Some(AttrValue::Bool(true)))}
   None=>true}}
 pub fn handle(&self,curve_type:i64,side:BezierHandle)->Option<StrokePointHandle>{
  if curve_type==BEZIER_CURVE_TYPE{Some(StrokePointHandle{point:*self,handle:side})}else{None}}}
#[derive(Clone,Copy,Debug)] pub struct StrokePointHandle{pub point:StrokePoint,pub handle:BezierHandle}
impl StrokePointHandle{
 pub fn position_attr(&self)->String{format!("handle_{}",self.handle.name())}
 pub fn type_attr(&self)->String{format!("handle_type_{}",self.handle.name())} // read-only
 pub fn select_attr(&self)->String{format!(".selection_handle_{}",self.handle.name())}}
#[derive(Clone,Copy,Debug)] pub struct Stroke{pub curve_index:usize,
 pub points_start_index:i64,pub points_end_index:i64}
impl Stroke{
 pub fn points(&self)->SliceHelper{SliceHelper::new(self.points_start_index,self.points_end_index)}
 /// Returns (new_size, slice of new points); drawing resize is the caller's stand-in.
 pub fn add_points(&mut self,count:i64)->(i64,SliceHelper){
  let previous_end=self.points_end_index;
  let new_size=self.points_end_index-self.points_start_index+count;
  self.points_end_index=self.points_start_index+new_size;
  (new_size,SliceHelper::new(previous_end,self.points_end_index))}
 pub fn remove_points(&mut self,count:i64)->i64{
  let mut new_size=self.points_end_index-self.points_start_index-count;
  if new_size<1{new_size=1;} // a stroke needs at least one point
  self.points_end_index=self.points_start_index+new_size;new_size}
 pub fn curve_type(&self,store:&AttributeStore)->i64{
  match store.get("curve_type").and_then(|a|a.data.get(self.curve_index)){
   Some(AttrValue::Int(v))=>*v,_=>0}}
 pub fn select(&self,store:&AttributeStore)->bool{
  match store.get(".selection"){Some(a)=>{
    if a.domain=="CURVE"{matches!(a.data.get(self.curve_index),Some(AttrValue::Bool(true)))}
    else{(self.points_start_index..self.points_end_index)
     .any(|i|matches!(a.data.get(i as usize),Some(AttrValue::Bool(true))))}}
   None=>true}}}
pub fn stroke_from_offsets(curve_offsets:&[i64],key:i64)->Stroke{
 Stroke{curve_index:key as usize,points_start_index:curve_offsets[key as usize],
  points_end_index:curve_offsets[key as usize+1]}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn slices(){let s=SliceHelper::new(10,15);
  assert_eq!(s.len(),5);assert_eq!(s.getitem_index(-1).unwrap(),14);
  assert!(s.getitem_index(5).is_err());
  assert_eq!(s.getitem_slice(Some(-2),None,None).unwrap(),(13,15));}
 #[test] fn tables(){assert_eq!(POINT_ATTRIBUTES.len(),5);assert_eq!(STROKE_ATTRIBUTES.len(),11);}}
