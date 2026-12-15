//! Rust equivalent of upstream `source/blender/editors/undo/memfile_undo.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/undo/memfile_undo.cc";
pub const ORIGINAL_LINES: u32 = 351;
pub const STATUS: &str = "written-partial: blend-file encode/decode as byte snapshot; depsgraph tagging via stand-ins";

#[derive(Clone,Debug,Default)] pub struct Id{pub name:String,pub recalc:u32,pub tag:u32,pub embedded_recalc:Vec<u32>}
pub const ID_TAG_UNDO_OLD_ID_REREAD_IN_PLACE:u32=1<<0;
#[derive(Clone,Debug,Default)] pub struct Main{pub ids:Vec<Id>,pub serialized:Vec<u8>}
#[derive(Clone,Debug,Default)] pub struct MemFileUndoStep{pub name:String,pub data:Vec<u8>,pub id_names:Vec<String>}
#[derive(Clone,Debug,Default)] pub struct UndoStep{pub name:String,pub memfile:Option<MemFileUndoStep>}
#[derive(Clone,Debug,Default)] pub struct UndoStack{pub steps:Vec<UndoStep>,pub active:Option<usize>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum UndoDirection{Undo=-1,Redo=1}
pub fn memfile_undosys_poll(_ctx_screen_active:bool)->bool{true} // catch-all: other polls run first
pub fn memfile_encode(bmain:&Main,_prev:Option<&[u8]>)->Vec<u8>{
 let mut out=bmain.serialized.clone();
 for id in &bmain.ids{out.extend_from_slice(id.name.as_bytes());out.push(0);}out}
pub fn memfile_undosys_step_encode(bmain:&Main,prev:Option<&UndoStep>,step:&mut UndoStep)->bool{
 let prev_data=prev.and_then(|p|p.memfile.as_ref()).map(|m|m.data.as_slice());
 step.memfile=Some(MemFileUndoStep{name:step.name.clone(),data:memfile_encode(bmain,prev_data),
  id_names:bmain.ids.iter().map(|i|i.name.clone()).collect()});true}
pub fn memfile_undosys_step_id_reused_cb(id:&Id,step:&MemFileUndoStep)->bool{step.id_names.contains(&id.name)}
pub fn memfile_undosys_step_decode(step:&UndoStep,bmain:&mut Main,_dir:UndoDirection,use_old_data:bool)->Vec<String>{
 let Some(mem)=&step.memfile else{return Vec::new()};
 if !use_old_data{bmain.serialized=mem.data.clone();}
 // Tag IDs whose recalc flags demand a depsgraph update after restore.
 let mut tagged=Vec::new();
 for id in &bmain.ids{let mut flags=id.recalc;
  if id.tag&ID_TAG_UNDO_OLD_ID_REREAD_IN_PLACE!=0{flags|=id.recalc;}
  if flags!=0||id.embedded_recalc.iter().any(|f|*f!=0){tagged.push(id.name.clone());}}
 tagged}
pub fn memfile_undosys_step_free(step:&mut UndoStep){step.memfile=None;}
#[derive(Clone,Debug)] pub struct UndoType{pub identifier:&'static str,pub flags:u32,pub step_size:usize}
pub fn ed_memfile_undosys_type(ut:&mut UndoType){ut.identifier="GLOBAL_UNDO";ut.flags=0;
 ut.step_size=std::mem::size_of::<MemFileUndoStep>();}
pub fn ed_undosys_autosave_compatible(stack:&UndoStack)->bool{
 stack.active.and_then(|i|stack.steps.get(i)).map(|s|s.memfile.is_some()).unwrap_or(false)}
pub fn ed_undosys_stack_memfile_id_changed_tag(stack:&mut UndoStack,id_name:&str){
 if let Some(i)=stack.active{if let Some(mem)=stack.steps.get_mut(i).and_then(|s|s.memfile.as_mut()){
  if !mem.id_names.iter().any(|n|n==id_name){mem.id_names.push(id_name.to_string());}}}}
pub fn total_memory(stack:&UndoStack)->usize{
 stack.steps.iter().map(|s|s.memfile.as_ref().map(|m|m.data.len()).unwrap_or(0)).sum()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn encode_decode_roundtrip(){let mut main=Main{ids:vec![Id{name:"Cube".into(),recalc:1,..Default::default()}],
   serialized:vec![1,2,3]};let mut step=UndoStep{name:"Edit".into(),memfile:None};
  assert!(memfile_undosys_step_encode(&main,None,&mut step));
  main.serialized=vec![9];let tagged=memfile_undosys_step_decode(&step,&mut main,UndoDirection::Undo,false);
  assert_eq!(tagged,vec!["Cube".to_string()]);assert!(main.serialized.starts_with(&[1,2,3]));
  memfile_undosys_step_free(&mut step);assert!(step.memfile.is_none());}
 #[test] fn type_registration(){let mut ut=UndoType{identifier:"",flags:9,step_size:0};
  ed_memfile_undosys_type(&mut ut);assert_eq!(ut.identifier,"GLOBAL_UNDO");assert_eq!(ut.flags,0);}}
