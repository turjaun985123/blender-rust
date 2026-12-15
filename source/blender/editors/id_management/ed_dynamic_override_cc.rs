//! Rust conversion of `source/blender/editors/id_management/ed_dynamic_override.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/id_management/ed_dynamic_override.cc";
pub const ORIGINAL_LINES: u32 = 278;
pub const STATUS: &str = "written-partial: RNA pointer resolution and depsgraph tagging recorded as actions; rule/property removal and mute logic over stand-ins";

#[derive(Clone,Debug,PartialEq)]pub struct DynOverrideProperty{pub rna_path:String,pub muted:bool,pub value:String}
#[derive(Clone,Debug,PartialEq)]pub struct DynOverrideRule{pub id_name:String,pub properties:Vec<DynOverrideProperty>}
#[derive(Clone,Debug,Default)]pub struct DynamicOverride{pub rules:Vec<DynOverrideRule>}
impl DynamicOverride{
 pub fn find_rule(&self,id_name:&str)->Option<usize>{self.rules.iter().position(|r|r.id_name==id_name)}
 pub fn remove_rule(&mut self,index:usize)->bool{if index<self.rules.len(){self.rules.remove(index);true}else{false}}
 pub fn remove_property(&mut self,rule:usize,property:usize)->bool{
  if let Some(r)=self.rules.get_mut(rule){if property<r.properties.len(){r.properties.remove(property);return true;}}false}
 pub fn toggle_mute_property(&mut self,rule:usize,property:usize)->Option<bool>{
  let p=self.rules.get_mut(rule)?.properties.get_mut(property)?;p.muted=!p.muted;Some(p.muted)}
 pub fn active_properties(&self)->Vec<(&str,&str)>{self.rules.iter().flat_map(|r|r.properties.iter().filter(|p|!p.muted).map(move|p|(r.id_name.as_str(),p.rna_path.as_str()))).collect()}}
#[derive(Clone,Debug,PartialEq)]pub enum Action{TagDepsgraph,Notifier(&'static str),UndoPush,ReportError(&'static str)}
fn finish(changed:bool)->(&'static str,Vec<Action>){
 if changed{("FINISHED",vec![Action::TagDepsgraph,Action::Notifier("NC_ID|NA_EDITED"),Action::UndoPush])}
 else{("CANCELLED",vec![Action::ReportError("rule/property not found")])}}
pub fn dynoverride_remove_rule_exec(data:&mut DynamicOverride,rule_index:Option<usize>,id_name:Option<&str>)->(&'static str,Vec<Action>){
 let idx=rule_index.or_else(||id_name.and_then(|n|data.find_rule(n)));
 finish(idx.map_or(false,|i|data.remove_rule(i)))}
pub fn dynoverride_remove_rule_property_exec(data:&mut DynamicOverride,rule:usize,property:usize)->(&'static str,Vec<Action>){
 finish(data.remove_property(rule,property))}
pub fn dynoverride_toggle_mute_rule_property_exec(data:&mut DynamicOverride,rule:usize,property:usize)->(&'static str,Vec<Action>){
 finish(data.toggle_mute_property(rule,property).is_some())}
#[derive(Clone,Debug)]pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str,pub flag:&'static str,pub properties:&'static[&'static str],pub poll:&'static str}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"SCENE_OT_dynoverride_remove_rule",name:"Remove Dynamic Override Rule",description:"Remove the given rule from the given Dynamic Override data-block",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&["data_path","rule_index"],poll:"scene_dynamic_override"},
 OperatorDef{idname:"SCENE_OT_dynoverride_remove_rule_property",name:"Remove Dynamic Override Rule Property",description:"Remove the given property from the given Dynamic Override rule",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&["data_path","rule_index","property_index"],poll:"scene_dynamic_override"},
 OperatorDef{idname:"SCENE_OT_dynoverride_toggle_mute_rule_property",name:"(Un)mute Dynamic Override Rule Property",description:"Toggle mute state of the given Dynamic Override rule property",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&["data_path","rule_index","property_index"],poll:"scene_dynamic_override"},
];
pub fn operatortypes_dynamic_override()->&'static[OperatorDef]{OPERATORS}
#[cfg(test)]mod tests{use super::*;
 fn fixture()->DynamicOverride{DynamicOverride{rules:vec![DynOverrideRule{id_name:"Cube".into(),properties:vec![
   DynOverrideProperty{rna_path:"location".into(),muted:false,value:"0".into()},
   DynOverrideProperty{rna_path:"scale".into(),muted:false,value:"1".into()}]}]}}
 #[test]fn remove_and_mute(){let mut d=fixture();
  assert_eq!(dynoverride_toggle_mute_rule_property_exec(&mut d,0,0).0,"FINISHED");
  assert_eq!(d.active_properties().len(),1);
  assert_eq!(dynoverride_remove_rule_property_exec(&mut d,0,1).0,"FINISHED");
  assert_eq!(dynoverride_remove_rule_exec(&mut d,None,Some("Cube")).0,"FINISHED");
  assert!(d.rules.is_empty());
  assert_eq!(dynoverride_remove_rule_exec(&mut d,Some(0),None).0,"CANCELLED");}}
