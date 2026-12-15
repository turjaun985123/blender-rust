//! Rust equivalent of upstream Blender file `source/blender/io/otio/intern/otio_metadata.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/intern/otio_metadata.cc";
pub const ORIGINAL_LINES: u32 = 495;
pub const STATUS: &str = "written-partial: RNA/IDProperty access replaced by generic property records";

#[derive(Clone,Debug,PartialEq)] pub enum MetaValue{Bool(bool),Int(i64),Float(f64),Str(String),
 List(Vec<MetaValue>),Dict(std::collections::BTreeMap<String,MetaValue>)}
pub type AnyDictionary=std::collections::BTreeMap<String,MetaValue>;
#[derive(Clone,Debug)] pub struct Property{pub name:String,pub value:MetaValue,pub read_only:bool,pub is_pointer:bool}
pub fn skip_property(p:&Property)->bool{p.read_only||p.is_pointer||p.name.starts_with('_')}
pub fn property_value(p:&Property)->MetaValue{p.value.clone()}
pub fn rna_to_dictionary(props:&[Property])->AnyDictionary{
 props.iter().filter(|p|!skip_property(p)).map(|p|(p.name.clone(),property_value(p))).collect()}
pub fn to_number(value:&MetaValue)->Option<f64>{match value{
 MetaValue::Bool(b)=>Some(if *b{1.0}else{0.0}),MetaValue::Int(i)=>Some(*i as f64),
 MetaValue::Float(f)=>Some(*f),MetaValue::Str(s)=>s.parse().ok(),_=>None}}
pub fn find<'a>(dict:&'a AnyDictionary,key:&str)->Option<&'a MetaValue>{dict.get(key)}
pub fn find_by_name<'a>(items:&'a [AnyDictionary],name:&str)->Option<&'a AnyDictionary>{
 items.iter().find(|d|matches!(d.get("name"),Some(MetaValue::Str(s)) if s==name))}
pub fn hex_to_color(hex:&str)->Vec<f64>{
 let h=hex.trim_start_matches('#');let v=u32::from_str_radix(h,16).unwrap_or(0);
 match h.len(){8=>vec![((v>>24)&255) as f64/255.0,((v>>16)&255) as f64/255.0,((v>>8)&255) as f64/255.0,(v&255) as f64/255.0],
  _=>vec![((v>>16)&255) as f64/255.0,((v>>8)&255) as f64/255.0,(v&255) as f64/255.0,1.0]}}
pub fn set_number(props:&mut [Property],name:&str,value:f64)->bool{
 for p in props.iter_mut(){if p.name==name&&!p.read_only{
   p.value=match p.value{MetaValue::Int(_)=>MetaValue::Int(value.round() as i64),
     MetaValue::Bool(_)=>MetaValue::Bool(value!=0.0),_=>MetaValue::Float(value)};return true;}}
 false}
pub fn set_property(props:&mut [Property],name:&str,value:MetaValue)->bool{
 for p in props.iter_mut(){if p.name==name&&!p.read_only{p.value=value;return true;}}false}
pub fn rna_from_dictionary(props:&mut [Property],dict:&AnyDictionary)->usize{
 let mut applied=0;
 for (k,v) in dict{if let Some(n)=to_number(v){if set_number(props,k,n){applied+=1;continue;}}
  if set_property(props,k,v.clone()){applied+=1;}}
 applied}
#[derive(Clone,Debug,Default)] pub struct Keyframe{pub frame:f64,pub value:f64}
pub fn insert_keyframes(curve:&mut Vec<Keyframe>,mut keys:Vec<Keyframe>){
 curve.append(&mut keys);curve.sort_by(|a,b|a.frame.partial_cmp(&b.frame).unwrap_or(std::cmp::Ordering::Equal));
 curve.dedup_by(|a,b|(a.frame-b.frame).abs()<1e-9);}
pub fn resize_collection<T:Clone>(items:&mut Vec<T>,size:usize,fill:T){items.resize(size,fill);}
pub fn curve_mapping_clip(v:f64,min:f64,max:f64)->f64{v.clamp(min,max)}
/// Foreign (non-Blender) metadata round-trips under a reserved key.
pub fn add_foreign_metadata(properties:&mut AnyDictionary,object_metadata:&AnyDictionary){
 for (k,v) in object_metadata{if k!="blender"{properties.insert(k.clone(),v.clone());}}}
pub fn store_foreign_metadata(object_metadata:&AnyDictionary)->AnyDictionary{
 let mut out=AnyDictionary::new();add_foreign_metadata(&mut out,object_metadata);out}
#[cfg(test)] mod tests{use super::*;#[test] fn round_trip(){
 let mut props=vec![Property{name:"blend_alpha".into(),value:MetaValue::Float(1.0),read_only:false,is_pointer:false},
  Property{name:"_hidden".into(),value:MetaValue::Int(1),read_only:false,is_pointer:false}];
 let dict=rna_to_dictionary(&props);assert_eq!(dict.len(),1);
 assert_eq!(rna_from_dictionary(&mut props,&dict),1);
 assert_eq!(hex_to_color("#ff8000ff")[3],1.0);}}
