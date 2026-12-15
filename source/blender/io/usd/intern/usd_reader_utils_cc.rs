//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_utils.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_utils.cc";
pub const ORIGINAL_LINES: u32 = 334;
pub const STATUS: &str = "written-partial: pxr attribute/accessibility API sampling, BKE IDProperty allocation";


#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PropertyImportMode{None=0,User=1,All=2}
#[derive(Clone,Debug,Default,PartialEq)] pub enum PropValue{#[default] None,Int(i32),Float(f32),Double(f64),Bool(bool),String(String),FloatArray(Vec<f32>),DoubleArray(Vec<f64>),IntArray(Vec<i32>)}
#[derive(Clone,Debug,Default)] pub struct Id{pub name:String,pub props:Vec<(String,PropValue)>}
impl Id{
 fn set(&mut self,name:&str,v:PropValue){
  if let Some(e)=self.props.iter_mut().find(|(n,_)|n==name){e.1=v;}else{self.props.push((name.to_string(),v));}}
 pub fn get(&self,name:&str)->Option<&PropValue>{self.props.iter().find(|(n,_)|n==name).map(|(_,v)|v)}}
#[derive(Clone,Debug,Default)] pub struct Attribute{pub name:String,pub type_name:String,pub custom:bool,pub value:PropValue}
#[derive(Clone,Debug,Default)] pub struct Accessibility{pub namespace:String,pub label:Option<String>,pub description:Option<String>,pub priority:Option<String>}
fn set_array_prop(id:&mut Id,name:&str,type_name:&str,value:&PropValue,warnings:&mut Vec<String>)->bool{
 // Vector types Float2/3/4, Double2/3/4, Int2/3/4, Half2/3/4 (half widens
 // to float) become flat arrays; wrong lengths are rejected.
 let (elem,arity)=match type_name{
  "Float2"|"Half2"=>("float",2),"Float3"|"Half3"=>("float",3),"Float4"|"Half4"=>("float",4),
  "Double2"=>("double",2),"Double3"=>("double",3),"Double4"=>("double",4),
  "Int2"=>("int",2),"Int3"=>("int",3),"Int4"=>("int",4),_=>return false};
 let len=match value{PropValue::FloatArray(v)=>v.len(),PropValue::DoubleArray(v)=>v.len(),
  PropValue::IntArray(v)=>v.len(),_=>0};
 if len!=arity{warnings.push(format!("Invalid array length for prop {name}"));return true;}
 let _=elem;id.set(name,value.clone());true}
fn set_accessibility(id:&mut Id,base:&str,ns:&str,value:Option<&String>){
 if let Some(v)=value{
  let name=format!("accessibility:{ns}:{base}");
  if id.get(&name).is_none(){id.set(&name,PropValue::String(v.clone()));}}}
pub fn set_id_props_from_prim(id:&mut Id,attrs:&[Attribute],accessibility:&[Accessibility],mode:PropertyImportMode)->Vec<String>{
 let mut warnings=Vec::new();
 for api in accessibility{
  set_accessibility(id,"label",&api.namespace,api.label.as_ref());
  set_accessibility(id,"description",&api.namespace,api.description.as_ref());
  set_accessibility(id,"priority",&api.namespace,api.priority.as_ref());
 }
 for attr in attrs{
  if !attr.custom{continue;}
  let parts:Vec<&str>=attr.name.split(':').collect();
  let is_user=parts.first()==Some(&"userProperties");
  if parts.len()>2&&is_user&&parts[1]=="blender"{continue;}
  if mode!=PropertyImportMode::All&&!is_user{continue;}
  let name=if is_user{attr.name["userProperties:".len()..].to_string()}else{attr.name.clone()};
  match attr.type_name.as_str(){
   "Int"|"Float"|"Double"|"Bool"|"String"|"Token"|"Asset"=>id.set(&name,attr.value.clone()),
   "Half"=>if let PropValue::Double(d)=attr.value{id.set(&name,PropValue::Float(d as f32));},
   other=>{set_array_prop(id,&name,other,&attr.value,&mut warnings);}
  }
 }
 warnings}
#[cfg(test)] mod tests{use super::*;
 fn attr(name:&str,t:&str,v:PropValue)->Attribute{Attribute{name:name.into(),type_name:t.into(),custom:true,value:v}}
 #[test] fn filtering(){let mut id=Id::default();
  set_id_props_from_prim(&mut id,&[attr("userProperties:a","Int",PropValue::Int(1)),
   attr("userProperties:blender:object_name","String",PropValue::String("x".into())),
   attr("custom:b","Int",PropValue::Int(2))],&[],PropertyImportMode::User);
  assert_eq!(id.props.len(),1);assert_eq!(id.get("a"),Some(&PropValue::Int(1)));}
 #[test] fn vec_and_half(){let mut id=Id::default();
  let w=set_id_props_from_prim(&mut id,&[attr("userProperties:v","Float3",PropValue::FloatArray(vec![1.0,2.0])),
   attr("userProperties:h","Half",PropValue::Double(0.5))],&[],PropertyImportMode::All);
  assert_eq!(w.len(),1);assert_eq!(id.get("h"),Some(&PropValue::Float(0.5)));}}
