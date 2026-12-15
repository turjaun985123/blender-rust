//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_utils.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_utils.hh";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";


#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PropertyImportMode{None=0,User=1,All=2}
#[derive(Clone,Debug,Default,PartialEq)] pub enum PropValue{#[default] None,Int(i32),Float(f32),Double(f64),Bool(bool),String(String),FloatArray(Vec<f32>),DoubleArray(Vec<f64>),IntArray(Vec<i32>)}
#[derive(Clone,Debug,Default)] pub struct Id{pub name:String,pub props:Vec<(String,PropValue)>}
#[derive(Clone,Debug,Default)] pub struct Attribute{pub name:String,pub type_name:String,pub custom:bool,pub value:PropValue}
/// Declaration: copy a prim's custom/accessibility attributes onto an ID.
pub fn set_id_props_from_prim(id:&mut Id,attrs:&[Attribute],mode:PropertyImportMode){
 for a in attrs{
  if !a.custom{continue;}
  let parts:Vec<&str>=a.name.split(':').collect();
  let is_user=parts.first()==Some(&"userProperties");
  if parts.len()>2&&is_user&&parts[1]=="blender"{continue;}
  if mode!=PropertyImportMode::All&&!is_user{continue;}
  if mode==PropertyImportMode::None{continue;}
  let name=if is_user{a.name["userProperties:".len()..].to_string()}else{a.name.clone()};
  id.props.push((name,a.value.clone()));
 }}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut id=Id::default();set_id_props_from_prim(&mut id,&[Attribute{name:"userProperties:foo".into(),custom:true,value:PropValue::Int(3),..Default::default()}],PropertyImportMode::User);assert_eq!(id.props[0].0,"foo");}}
