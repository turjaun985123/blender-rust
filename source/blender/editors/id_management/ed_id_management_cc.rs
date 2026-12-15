//! Rust conversion of `source/blender/editors/id_management/ed_id_management.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/id_management/ed_id_management.cc";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: BKE_id_rename collision resolution and WM notifier/report recorded as actions over stand-in ID registry";

use std::collections::HashMap;
pub const LOG:&str="lib.id_management";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum IdRenameAction{Unchanged,UnchangedCollision,RenamedNoCollision,RenamedCollisionAdjusted,RenamedCollisionForced}
#[derive(Clone,Debug)]pub struct IdNewNameResult{pub action:IdRenameAction,pub final_name:String}
#[derive(Clone,Debug)]
pub struct Id{pub name:String,pub editable:bool} // name includes 2-char type prefix upstream
impl Id{pub fn display_name(&self)->&str{if self.name.len()>2{&self.name[2..]}else{&self.name}}}
#[derive(Clone,Debug,Default)]
pub struct Main{pub ids:Vec<Id>}
impl Main{
 pub fn name_exists(&self,prefix:&str,name:&str,except:usize)->bool{
  self.ids.iter().enumerate().any(|(i,id)|i!=except&&id.name==format!("{}{}",prefix,name))}
 pub fn unique_name(&self,prefix:&str,desired:&str,except:usize)->String{
  if !self.name_exists(prefix,desired,except){return desired.into();}
  for n in 1..1000{let cand=format!("{}.{:03}",desired,n);
   if !self.name_exists(prefix,&cand,except){return cand;}}
  desired.into()}}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{LogDebug(String),Notifier(&'static str),ReportInfo(String)}
/// RenameExistingSameRoot semantics: same-root collision adjusts with
/// numeric suffix; identical name is unchanged.
pub fn bke_id_rename_standin(bmain:&mut Main,index:usize,name:&str)->IdNewNameResult{
 let prefix=bmain.ids[index].name.get(..2).unwrap_or("").to_string();
 let current=bmain.ids[index].display_name().to_string();
 if current==name{return IdNewNameResult{action:IdRenameAction::Unchanged,final_name:current};}
 let unique=bmain.unique_name(&prefix,name,index);
 let action=if unique==name{IdRenameAction::RenamedNoCollision}else{IdRenameAction::RenamedCollisionAdjusted};
 bmain.ids[index].name=format!("{}{}",prefix,unique);
 IdNewNameResult{action,final_name:unique}}
pub fn ed_id_rename(bmain:&mut Main,index:usize,name:&str)->(bool,Vec<Action>){
 assert!(bmain.ids[index].editable,"ID_IS_EDITABLE");
 let old=bmain.ids[index].display_name().to_string();
 let result=bke_id_rename_standin(bmain,index,name);
 match result.action{
  IdRenameAction::Unchanged=>(false,vec![Action::LogDebug(format!("ID '{}' not renamed, already using the requested name",old))]),
  IdRenameAction::UnchangedCollision=>(false,vec![Action::LogDebug(format!("ID '{}' not renamed, requested new name '{}' would collide",old,name))]),
  IdRenameAction::RenamedNoCollision=>(true,vec![Action::LogDebug(format!("ID '{}' renamed without any collision",old)),Action::Notifier("NC_ID|NA_RENAME")]),
  IdRenameAction::RenamedCollisionAdjusted=>(true,vec![
    Action::LogDebug(format!("ID '{}' renamed with adjustment from '{}'",old,name)),
    Action::ReportInfo(format!("Data-block renamed to '{}', try again to force renaming it to '{}'",result.final_name,name)),
    Action::Notifier("NC_ID|NA_RENAME")]),
  IdRenameAction::RenamedCollisionForced=>(true,vec![
    Action::LogDebug(format!("ID '{}' forcefully renamed",old)),Action::Notifier("NC_ID|NA_RENAME")]),}}
pub fn rename_map(bmain:&Main)->HashMap<String,String>{
 bmain.ids.iter().map(|id|(id.name.clone(),id.display_name().to_string())).collect()}
#[cfg(test)]mod tests{use super::*;
 #[test]fn rename_paths(){let mut m=Main{ids:vec![Id{name:"OBCube".into(),editable:true},Id{name:"OBSphere".into(),editable:true}]};
  assert!(!ed_id_rename(&mut m,0,"Cube").0);
  assert!(ed_id_rename(&mut m,0,"Box").0);assert_eq!(m.ids[0].name,"OBBox");
  let (ok,actions)=ed_id_rename(&mut m,0,"Sphere");assert!(ok);
  assert_eq!(m.ids[0].name,"OBSphere.001");
  assert!(actions.iter().any(|a|matches!(a,Action::ReportInfo(_))));}}
