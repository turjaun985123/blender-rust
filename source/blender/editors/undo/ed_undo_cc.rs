//! Rust equivalent of upstream `source/blender/editors/undo/ed_undo.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/undo/ed_undo.cc";
pub const ORIGINAL_LINES: u32 = 1190;
pub const STATUS: &str = "written-partial: window-manager/job/callback side effects recorded as events; ID-change scan via stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum UndoStepDir{Undo,Redo}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum OperatorStatus{Finished,Cancelled}
#[derive(Clone,Debug,Default)] pub struct UndoEncodeHints{pub id_ref:Option<String>}
#[derive(Clone,Debug,Default)] pub struct UndoStep{pub name:String,pub type_id:String,pub grouped:bool,pub data_len:usize}
#[derive(Clone,Debug,Default)] pub struct UndoStack{pub steps:Vec<UndoStep>,pub active:Option<usize>,pub group_depth:u32}
impl UndoStack{pub fn active_step(&self)->Option<&UndoStep>{self.active.and_then(|i|self.steps.get(i))}
 pub fn has_redo(&self)->bool{match self.active{Some(i)=>i+1<self.steps.len(),None=>!self.steps.is_empty()}}
 pub fn total_memory(&self)->usize{self.steps.iter().map(|s|s.data_len).sum()}}
#[derive(Clone,Debug,Default)] pub struct Context{pub screen_active:bool,pub undo_init:bool,pub state_valid:bool,
 pub events:Vec<String>,pub changed_ids:Vec<String>,pub in_edit_mode:bool}
/// Stand-in for the window-manager owned stack.
pub fn ed_undo_stack_get(stack:&mut UndoStack)->&mut UndoStack{stack}
pub fn ed_undo_is_state_valid(ctx:&Context)->bool{ctx.state_valid}
pub fn ed_undo_group_begin(stack:&mut UndoStack){stack.group_depth+=1;}
pub fn ed_undo_group_end(stack:&mut UndoStack){stack.group_depth=stack.group_depth.saturating_sub(1);}
fn push_step(stack:&mut UndoStack,name:&str,grouped:bool){
 if let Some(i)=stack.active{stack.steps.truncate(i+1);}
 stack.steps.push(UndoStep{name:name.to_string(),type_id:"GLOBAL_UNDO".into(),grouped,data_len:name.len()});
 stack.active=Some(stack.steps.len()-1);}
pub fn ed_undo_push(ctx:&mut Context,stack:&mut UndoStack,name:&str,_hints:UndoEncodeHints){
 ctx.events.push(format!("push:{name}"));push_step(stack,name,stack.group_depth>0);}
pub fn ed_undo_grouped_check_by_name(stack:&UndoStack,name:&str)->bool{
 stack.active_step().map(|s|s.name==name).unwrap_or(false)}
pub fn ed_undo_grouped_push(ctx:&mut Context,stack:&mut UndoStack,name:&str,hints:UndoEncodeHints){
 if ed_undo_grouped_check_by_name(stack,name){return;}ed_undo_push(ctx,stack,name,hints);}
pub fn ed_undo_step_pre(ctx:&mut Context,dir:UndoStepDir){
 ctx.events.push("kill_jobs".into());
 ctx.events.push(match dir{UndoStepDir::Undo=>"undo_pre".into(),UndoStepDir::Redo=>"redo_pre".into()});}
pub fn ed_undo_step_post(ctx:&mut Context,dir:UndoStepDir){
 ctx.events.push(match dir{UndoStepDir::Undo=>"undo_post".into(),UndoStepDir::Redo=>"redo_post".into()});}
pub fn ed_undo_step_direction(ctx:&mut Context,stack:&mut UndoStack,dir:UndoStepDir)->OperatorStatus{
 ed_undo_step_pre(ctx,dir);
 let ok=match dir{UndoStepDir::Undo=>match stack.active{Some(0)=>{stack.active=None;true}Some(i)=>{stack.active=Some(i-1);true}None=>false},
  UndoStepDir::Redo=>match stack.active{Some(i) if i+1<stack.steps.len()=>{stack.active=Some(i+1);true}
   None if !stack.steps.is_empty()=>{stack.active=Some(0);true}_=>false}};
 ed_undo_step_post(ctx,dir);
 if ok{OperatorStatus::Finished}else{OperatorStatus::Cancelled}}
pub fn ed_undo_pop(ctx:&mut Context,stack:&mut UndoStack){let _=ed_undo_step_direction(ctx,stack,UndoStepDir::Undo);}
pub fn ed_undo_redo(ctx:&mut Context,stack:&mut UndoStack){let _=ed_undo_step_direction(ctx,stack,UndoStepDir::Redo);}
pub fn ed_undo_step_by_index(ctx:&mut Context,stack:&mut UndoStack,index:i32)->OperatorStatus{
 if index<0||index as usize>=stack.steps.len(){return OperatorStatus::Cancelled;}
 if stack.active==Some(index as usize){return OperatorStatus::Cancelled;}
 ed_undo_step_pre(ctx,if (index as usize)<stack.active.unwrap_or(0){UndoStepDir::Undo}else{UndoStepDir::Redo});
 stack.active=Some(index as usize);ed_undo_step_post(ctx,UndoStepDir::Redo);OperatorStatus::Finished}
pub fn ed_undo_step_by_name(ctx:&mut Context,stack:&mut UndoStack,name:&str)->OperatorStatus{
 match stack.steps.iter().rposition(|s|s.name==name){Some(i)=>ed_undo_step_by_index(ctx,stack,i as i32),
  None=>OperatorStatus::Cancelled}}
pub fn ed_undo_push_check_id_changes_outside_mode(ctx:&Context)->bool{!ctx.in_edit_mode&&!ctx.changed_ids.is_empty()}
pub fn ed_undo_push_check_id_changes_fn(ctx:&Context)->Vec<String>{ctx.changed_ids.clone()}
pub fn undo_encode_hints_from_context(ctx:&Context)->UndoEncodeHints{
 UndoEncodeHints{id_ref:ctx.changed_ids.first().cloned()}}
#[derive(Clone,Debug,Default)] pub struct Operator{pub idname:String,pub message:String,pub item:i32}
pub fn ed_undo_push_op(ctx:&mut Context,stack:&mut UndoStack,op:&Operator){
 let hints=undo_encode_hints_from_context(ctx);ed_undo_push(ctx,stack,&op.message,hints);}
pub fn ed_undo_grouped_push_op(ctx:&mut Context,stack:&mut UndoStack,op:&Operator){
 let hints=undo_encode_hints_from_context(ctx);ed_undo_grouped_push(ctx,stack,&op.message,hints);}
pub fn ed_undo_pop_op(ctx:&mut Context,stack:&mut UndoStack,_op:&Operator){ed_undo_pop(ctx,stack);}
pub fn ed_undo_is_valid(stack:&UndoStack,name:&str)->bool{stack.steps.iter().any(|s|s.name==name)}
pub fn ed_undo_has_redo_step(stack:&UndoStack)->bool{stack.has_redo()}
pub fn ed_undo_is_memfile_compatible(stack:&UndoStack)->bool{
 stack.active_step().map(|s|s.type_id=="GLOBAL_UNDO").unwrap_or(false)}
pub fn ed_undo_is_legacy_compatible_for_property(ctx:&Context,_property:&str)->Option<UndoEncodeHints>{
 if ctx.in_edit_mode{None}else{Some(undo_encode_hints_from_context(ctx))}}
pub fn ed_undo_refresh_for_op(ctx:&mut Context){ctx.events.push("refresh".into());}
pub fn ed_undosys_total_memory_calc(stack:&UndoStack)->usize{stack.total_memory()}
pub fn ed_undo_operator_repeat(ctx:&mut Context,stack:&mut UndoStack,op:&Operator)->bool{
 ed_undo_push_op(ctx,stack,op);true}
pub fn ed_undo_object_editmode_validate(objects:&[String])->Vec<String>{objects.to_vec()}

#[derive(Clone,Debug)] pub struct OperatorType{pub name:&'static str,pub description:&'static str,
 pub idname:&'static str,pub flags:u32,pub properties:&'static [PropertyDef]}
#[derive(Clone,Debug)] pub struct PropertyDef{pub name:&'static str,pub label:&'static str,pub kind:&'static str,
 pub default:&'static str,pub range:Option<(i32,i32)>}
pub const OPTYPE_INTERNAL:u32=1;
pub const OPERATORS:&[OperatorType]=&[
 OperatorType{name:"Undo",description:"Undo previous action",idname:"ED_OT_undo",flags:0,properties:&[]},
 OperatorType{name:"Undo Push",description:"Add an undo state (internal use only)",idname:"ED_OT_undo_push",
  flags:OPTYPE_INTERNAL,properties:&[PropertyDef{name:"message",label:"Undo Message",kind:"string",
  default:"Add an undo step *function may be moved*",range:None}]},
 OperatorType{name:"Redo",description:"Redo previous action",idname:"ED_OT_redo",flags:0,properties:&[]},
 OperatorType{name:"Undo and Redo",description:"Undo and redo previous action",idname:"ED_OT_undo_redo",flags:0,properties:&[]},
 OperatorType{name:"Undo History",description:"Undo to a specific action in history",idname:"ED_OT_undo_history",
  flags:0,properties:&[PropertyDef{name:"item",label:"Item",kind:"int",default:"0",range:Some((0,i32::MAX))}]}];
pub fn operator_by_idname(idname:&str)->Option<&'static OperatorType>{OPERATORS.iter().find(|o|o.idname==idname)}
pub fn ed_undo_is_init_poll(ctx:&Context)->bool{ctx.undo_init}
pub fn ed_undo_is_init_and_screenactive_poll(ctx:&Context)->bool{ctx.undo_init&&ctx.screen_active}
pub fn ed_undo_poll(ctx:&Context,stack:&UndoStack)->bool{ed_undo_is_init_and_screenactive_poll(ctx)&&stack.active.is_some()}
pub fn ed_undo_redo_poll(ctx:&Context,stack:&UndoStack)->bool{ed_undo_is_init_and_screenactive_poll(ctx)&&stack.has_redo()}
pub fn ed_undo_exec(ctx:&mut Context,stack:&mut UndoStack,_op:&Operator)->OperatorStatus{
 ed_undo_step_direction(ctx,stack,UndoStepDir::Undo)}
pub fn ed_undo_push_exec(ctx:&mut Context,stack:&mut UndoStack,op:&Operator)->OperatorStatus{
 ed_undo_push_op(ctx,stack,op);OperatorStatus::Finished}
pub fn ed_redo_exec(ctx:&mut Context,stack:&mut UndoStack,_op:&Operator)->OperatorStatus{
 ed_undo_step_direction(ctx,stack,UndoStepDir::Redo)}
pub fn undo_history_exec(ctx:&mut Context,stack:&mut UndoStack,op:&Operator)->OperatorStatus{
 ed_undo_step_by_index(ctx,stack,op.item)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn push_undo_redo(){let mut ctx=Context{screen_active:true,undo_init:true,state_valid:true,..Default::default()};
  let mut s=UndoStack::default();ed_undo_push(&mut ctx,&mut s,"A",UndoEncodeHints::default());
  ed_undo_push(&mut ctx,&mut s,"B",UndoEncodeHints::default());ed_undo_pop(&mut ctx,&mut s);
  assert_eq!(s.active_step().unwrap().name,"A");assert!(ed_undo_has_redo_step(&s));
  ed_undo_redo(&mut ctx,&mut s);assert_eq!(s.active_step().unwrap().name,"B");}
 #[test] fn grouped_dedupes(){let mut ctx=Context::default();let mut s=UndoStack::default();
  ed_undo_grouped_push(&mut ctx,&mut s,"Move",UndoEncodeHints::default());
  ed_undo_grouped_push(&mut ctx,&mut s,"Move",UndoEncodeHints::default());assert_eq!(s.steps.len(),1);}
 #[test] fn operators_registered(){assert_eq!(OPERATORS.len(),5);
  assert_eq!(operator_by_idname("ED_OT_undo_push").unwrap().properties[0].name,"message");
  assert_eq!(operator_by_idname("ED_OT_undo_history").unwrap().properties[0].name,"item");}
 #[test] fn history_by_index(){let mut ctx=Context::default();let mut s=UndoStack::default();
  for n in ["A","B","C"]{ed_undo_push(&mut ctx,&mut s,n,UndoEncodeHints::default());}
  assert_eq!(ed_undo_step_by_index(&mut ctx,&mut s,0),OperatorStatus::Finished);assert_eq!(s.active,Some(0));}}
