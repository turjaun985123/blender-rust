//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_values.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_values.hh";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written-partial: field execution and lazy conversion construction omitted, conversion rules kept";

#[derive(Clone,Debug,PartialEq)] pub enum SocketValue{Float(f32),Int(i32),Bool(bool),Vector([f32;3]),Color([f32;4]),String(String),Field(String),None}
impl SocketValue{pub fn is_field(&self)->bool{matches!(self,Self::Field(_))}}
pub fn execute_multi_function_on_value_variant<F>(inputs:&[SocketValue],outputs:&mut [SocketValue],
 func:F)->Result<(),String> where F:Fn(&[SocketValue])->Result<Vec<SocketValue>,String>{
 let any_field=inputs.iter().any(|v|v.is_field());
 let results=func(inputs)?;
 if results.len()!=outputs.len(){return Err("output count mismatch".into());}
 for(o,r)in outputs.iter_mut().zip(results){
  *o=if any_field&&!r.is_field(){SocketValue::Field(format!("{r:?}"))}else{r};}
 Ok(())}
pub fn implicitly_convert_socket_value(from_type:&str,from:&SocketValue,to_type:&str)->Option<SocketValue>{
 if from_type==to_type{return Some(from.clone());}
 match(from,to_type){
  (SocketValue::Int(i),"Float")=>Some(SocketValue::Float(*i as f32)),
  (SocketValue::Float(f),"Int")=>Some(SocketValue::Int(*f as i32)),
  (SocketValue::Bool(b),"Float")=>Some(SocketValue::Float(if *b{1.0}else{0.0})),
  (SocketValue::Bool(b),"Int")=>Some(SocketValue::Int(if *b{1}else{0})),
  (SocketValue::Float(f),"Vector")=>Some(SocketValue::Vector([*f;3])),
  (SocketValue::Float(f),"Color")=>Some(SocketValue::Color([*f,*f,*f,1.0])),
  (SocketValue::Vector(v),"Color")=>Some(SocketValue::Color([v[0],v[1],v[2],1.0])),
  _=>None}}
pub fn build_implicit_conversion_lazy_function(from_type:&str,to_type:&str)->Option<String>{
 let sample=match from_type{"Float"=>SocketValue::Float(0.0),"Int"=>SocketValue::Int(0),
  "Bool"=>SocketValue::Bool(false),"Vector"=>SocketValue::Vector([0.0;3]),_=>return None};
 implicitly_convert_socket_value(from_type,&sample,to_type).map(|_|format!("convert:{from_type}->{to_type}"))}
#[cfg(test)] mod tests{use super::*;#[test]fn convert(){
 assert_eq!(implicitly_convert_socket_value("Int",&SocketValue::Int(2),"Float"),Some(SocketValue::Float(2.0)));
 assert!(implicitly_convert_socket_value("String",&SocketValue::String("x".into()),"Float").is_none());
 let mut out=vec![SocketValue::None];
 execute_multi_function_on_value_variant(&[SocketValue::Field("f".into())],&mut out,|_|Ok(vec![SocketValue::Float(1.0)])).unwrap();
 assert!(out[0].is_field());}}
