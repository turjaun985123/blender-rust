// Rust mirror of `source/blender/nodes/NOD_geometry_nodes_closure_eval.hh` (upstream 7d892b4e).
// Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_closure_eval.hh";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: lazy-function eager evaluation reduced to callable stand-in";

use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq)] pub enum SocketValue{Float(f32),Int(i32),Bool(bool),String(String),None}
#[derive(Clone,Debug,PartialEq)] pub struct InputItem{pub key:String,pub type_name:String,pub value:SocketValue}
#[derive(Clone,Debug,PartialEq)] pub struct OutputItem{pub key:String,pub type_name:String,pub value:Option<SocketValue>}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ClosureEagerEvalParams{pub inputs:Vec<InputItem>,pub outputs:Vec<OutputItem>,pub user_data:Option<String>}
#[derive(Clone)] pub struct Closure{pub defaults:BTreeMap<String,SocketValue>,
 pub func:std::sync::Arc<dyn Fn(&BTreeMap<String,SocketValue>)->BTreeMap<String,SocketValue>+Send+Sync>}
impl std::fmt::Debug for Closure{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
 f.debug_struct("Closure").field("defaults",&self.defaults).field("func",&"<dyn Fn>").finish()}}
pub fn evaluate_closure_eagerly(closure:&Closure,params:&mut ClosureEagerEvalParams){
 let mut inputs=closure.defaults.clone();
 for i in&params.inputs{inputs.insert(i.key.clone(),i.value.clone());}
 let outputs=(closure.func)(&inputs);
 for o in&mut params.outputs{o.value=outputs.get(&o.key).cloned().or(Some(SocketValue::None));}}
#[cfg(test)] mod tests{use super::*;#[test]fn eager(){
 let c=Closure{defaults:BTreeMap::new(),func:std::sync::Arc::new(|i|{
  let mut o=BTreeMap::new();o.insert("out".into(),i.get("in").cloned().unwrap_or(SocketValue::None));o})};
 let mut p=ClosureEagerEvalParams{inputs:vec![InputItem{key:"in".into(),type_name:"Float".into(),value:SocketValue::Float(3.0)}],
  outputs:vec![OutputItem{key:"out".into(),type_name:"Float".into(),value:None}],user_data:None};
 evaluate_closure_eagerly(&c,&mut p);assert_eq!(p.outputs[0].value,Some(SocketValue::Float(3.0)));}}
