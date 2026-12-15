//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_material.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_material.cc";
pub const ORIGINAL_LINES: u32 = 520;
pub const STATUS: &str = "written-partial: RNA operator registration and depsgraph tagging recorded as actions; material slot logic implemented";

use std::collections::HashSet;
#[derive(Clone,Debug,PartialEq)] pub struct MaterialSlot{pub name:String,pub hidden:bool,pub locked:bool,
  pub stroke_color:[f32;4],pub fill_color:[f32;4],pub show_stroke:bool,pub show_fill:bool}
impl MaterialSlot{pub fn new(name:&str)->Self{Self{name:name.into(),hidden:false,locked:false,
  stroke_color:[0.,0.,0.,1.],fill_color:[1.,1.,1.,1.],show_stroke:true,show_fill:false}}}
#[derive(Clone,Debug,Default)] pub struct Materials{pub slots:Vec<MaterialSlot>,pub active:Option<usize>}
impl Materials{
 pub fn reveal(&mut self)->usize{let mut c=0;for s in &mut self.slots{if s.hidden{s.hidden=false;c+=1;}}c}
 /// Hide active (or, with invert, all but active).
 pub fn hide(&mut self,invert:bool)->usize{let Some(a)=self.active else{return 0};let mut c=0;
   for (i,s) in self.slots.iter_mut().enumerate(){if (i==a)!=invert&&!s.hidden{s.hidden=true;c+=1;}}c}
 pub fn lock_all(&mut self){for s in &mut self.slots{s.locked=true;}}
 pub fn unlock_all(&mut self){for s in &mut self.slots{s.locked=false;}}
 /// Lock+hide materials not in `used` indices.
 pub fn lock_unused(&mut self,used:&HashSet<usize>)->usize{let mut c=0;
   for (i,s) in self.slots.iter_mut().enumerate(){if !used.contains(&i){
     if !s.locked||!s.hidden{c+=1;}s.locked=true;s.hidden=true;}}c}
 /// Lock materials not used by any selected stroke.
 pub fn lock_unselected(&mut self,selected_used:&HashSet<usize>)->usize{let mut c=0;
   for (i,s) in self.slots.iter_mut().enumerate(){if !selected_used.contains(&i)&&!s.locked{
     s.locked=true;c+=1;}}c}
 pub fn isolate(&mut self)->bool{let Some(a)=self.active else{return false};
   let already=self.slots.iter().enumerate().all(|(i,s)|s.hidden==(i!=a)&&s.locked==(i!=a));
   for (i,s) in self.slots.iter_mut().enumerate(){
     if already{s.hidden=false;s.locked=false;}else{s.hidden=i!=a;s.locked=i!=a;}}true}
 pub fn copy_to_object(&self,target:&mut Materials)->usize{let mut c=0;
   for s in &self.slots{if !target.slots.iter().any(|t|t.name==s.name){
     target.slots.push(s.clone());c+=1;}}
   if target.active.is_none()&&!target.slots.is_empty(){target.active=Some(0);}c}
 pub fn editable(&self)->Vec<usize>{self.slots.iter().enumerate()
   .filter(|(_,s)|!s.hidden&&!s.locked).map(|(i,_)|i).collect()}
}
pub fn used_materials(curve_materials:&[i32])->HashSet<usize>{
  curve_materials.iter().filter(|m|**m>=0).map(|m|*m as usize).collect()}
pub fn selected_materials(curve_materials:&[i32],curve_selected:&[bool])->HashSet<usize>{
  curve_materials.iter().zip(curve_selected).filter(|(m,s)|**m>=0&&**s)
    .map(|(m,_)|*m as usize).collect()}
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str}
macro_rules! op{($i:expr,$n:expr,$d:expr)=>{OperatorDef{idname:$i,name:$n,description:$d}}}
pub const OPERATORS:&[OperatorDef]=&[
 op!("GREASE_PENCIL_OT_material_reveal","Show All Materials","Unhide all hidden Grease Pencil materials"),
 op!("GREASE_PENCIL_OT_material_hide","Hide Materials","Hide active/inactive Grease Pencil material(s)"),
 op!("GREASE_PENCIL_OT_material_lock_all","Lock All Materials","Lock all Grease Pencil materials to prevent them from being accidentally modified"),
 op!("GREASE_PENCIL_OT_material_unlock_all","Unlock All Materials","Unlock all Grease Pencil materials so that they can be edited"),
 op!("GREASE_PENCIL_OT_material_lock_unused","Lock Unused Materials","Lock and hide any material not used"),
 op!("GREASE_PENCIL_OT_material_lock_unselected","Lock Unselected Materials","Lock any material not used in any selected stroke"),
 op!("GREASE_PENCIL_OT_material_copy_to_object","Copy Materials to Selected Object","Append Materials of the active Grease Pencil to other object"),
 op!("GREASE_PENCIL_OT_material_isolate","Isolate Material","Toggle whether the active material is the only one that is editable and/or visible")];
pub fn exec_actions(changed:usize)->Vec<String>{
  if changed>0{vec!["tag:depsgraph".into(),"undo:material".into()]}else{vec!["report:no change".into()]}}
#[cfg(test)] mod tests{use super::*;
 fn mats()->Materials{Materials{slots:vec![MaterialSlot::new("A"),MaterialSlot::new("B"),MaterialSlot::new("C")],active:Some(0)}}
 #[test]fn hide_invert(){let mut m=mats();assert_eq!(m.hide(true),2);assert!(!m.slots[0].hidden);
   assert_eq!(m.reveal(),2);}
 #[test]fn lock_unused(){let mut m=mats();let used=used_materials(&[0,0,-1]);
   assert_eq!(m.lock_unused(&used),2);assert!(m.slots[1].hidden&&m.slots[1].locked);}
 #[test]fn isolate_toggle(){let mut m=mats();m.isolate();assert_eq!(m.editable(),vec![0]);
   m.isolate();assert_eq!(m.editable(),vec![0,1,2]);}
 #[test]fn copy_dedupes(){let m=mats();let mut t=Materials{slots:vec![MaterialSlot::new("B")],active:Some(0)};
   assert_eq!(m.copy_to_object(&mut t),2);assert_eq!(t.slots.len(),3);}}
