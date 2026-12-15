//! Rust equivalent of upstream Blender file `source/blender/io/otio/intern/otio_metadata.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/intern/otio_metadata.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)] pub enum MetaValue{Bool(bool),Int(i64),Float(f64),Str(String),
 List(Vec<MetaValue>),Dict(std::collections::BTreeMap<String,MetaValue>)}
pub type AnyDictionary=std::collections::BTreeMap<String,MetaValue>;
pub fn find<'a>(dict:&'a AnyDictionary,key:&str)->Option<&'a MetaValue>{dict.get(key)}
pub fn to_number(value:&MetaValue)->Option<f64>{match value{
 MetaValue::Bool(b)=>Some(if *b{1.0}else{0.0}),MetaValue::Int(i)=>Some(*i as f64),
 MetaValue::Float(f)=>Some(*f),MetaValue::Str(s)=>s.parse().ok(),_=>None}}
pub fn hex_to_color(hex:&str)->Vec<f64>{
 let h=hex.trim_start_matches('#');
 let v=u32::from_str_radix(h,16).unwrap_or(0);
 match h.len(){8=>vec![((v>>24)&255) as f64/255.0,((v>>16)&255) as f64/255.0,((v>>8)&255) as f64/255.0,(v&255) as f64/255.0],
  _=>vec![((v>>16)&255) as f64/255.0,((v>>8)&255) as f64/255.0,(v&255) as f64/255.0,1.0]}}
#[cfg(test)] mod tests{use super::*;#[test] fn meta(){assert_eq!(to_number(&MetaValue::Int(3)),Some(3.0));
 assert_eq!(hex_to_color("ff8000"),vec![1.0,128.0/255.0,0.0,1.0]);}}
