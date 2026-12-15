//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_frames.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_frames.cc";
pub const ORIGINAL_LINES: u32 = 1044;
pub const STATUS: &str = "written-partial: RNA operator registration, depsgraph/undo tagging and dope-sheet UI recorded as actions; attribute-level drawing equality reduced to content hash";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum FrameType{Keyframe,Breakdown,MovingHold,Extreme,Jitter,Generated}
#[derive(Clone,Debug,PartialEq)] pub struct Frame{pub number:i32,pub drawing:Option<u64>,pub content_hash:u64,pub selected:bool,pub kind:FrameType}
impl Frame{pub fn new(number:i32,drawing:Option<u64>,hash:u64)->Self{Self{number,drawing,content_hash:hash,selected:false,kind:FrameType::Keyframe}}
 pub fn is_blank(&self)->bool{self.drawing.is_none()||self.content_hash==0}}
#[derive(Clone,Debug,Default)] pub struct Layer{pub name:String,pub frames:Vec<Frame>,pub locked:bool,pub hidden:bool}
#[derive(Clone,Debug,PartialEq)] pub enum Action{TagDepsgraph,UndoPush(String),Report(String)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SelectMode{Replace,Add,Subtract,Invert}
impl Layer{
 pub fn sort_frames(&mut self){self.frames.sort_by_key(|f|f.number);self.frames.dedup_by(|a,b|a.number==b.number);}
 pub fn frame_at(&self,n:i32)->Option<&Frame>{self.frames.iter().find(|f|f.number==n)}
 pub fn active_frame(&self,scene:i32)->Option<&Frame>{self.frames.iter().filter(|f|f.number<=scene).max_by_key(|f|f.number)}
 pub fn insert_blank(&mut self,scene:i32)->bool{if self.locked||self.frame_at(scene).is_some(){return false;}
   let pos=self.frames.partition_point(|f|f.number<scene);self.frames.insert(pos,Frame::new(scene,None,0));true}
 pub fn ensure_active_keyframe(&mut self,scene:i32,next_drawing:u64)->bool{
   if self.active_frame(scene).is_some(){return false;} if self.locked{return false;}
   let pos=self.frames.partition_point(|f|f.number<scene);
   self.frames.insert(pos,Frame::new(scene,Some(next_drawing),next_drawing));true}
 pub fn set_selected_frames_type(&mut self,kind:FrameType)->usize{let mut c=0;
   for f in &mut self.frames{if f.selected{f.kind=kind;c+=1;}}c}
 pub fn has_any_selected(&self)->bool{self.frames.iter().any(|f|f.selected)}
 pub fn select_all(&mut self,mode:SelectMode){for f in &mut self.frames{
   f.selected=match mode{SelectMode::Replace|SelectMode::Add=>true,SelectMode::Subtract=>false,SelectMode::Invert=>!f.selected};}}
 pub fn select_at(&mut self,number:i32,mode:SelectMode)->bool{let mut hit=false;
   for f in &mut self.frames{let m=f.number==number;hit|=m;
     f.selected=match mode{SelectMode::Replace=>m,SelectMode::Add=>f.selected||m,
       SelectMode::Subtract=>f.selected&&!m,SelectMode::Invert=>f.selected^m};}hit}
 pub fn select_range(&mut self,lo:i32,hi:i32,mode:SelectMode)->usize{let (lo,hi)=(lo.min(hi),lo.max(hi));let mut c=0;
   for f in &mut self.frames{if (lo..=hi).contains(&f.number){c+=1;
     f.selected=match mode{SelectMode::Subtract=>false,SelectMode::Invert=>!f.selected,_=>true};}}c}
 /// Remove keyframes identical (drawing + content) to previous kept frame.
 pub fn clean_duplicates(&mut self)->usize{self.sort_frames();let before=self.frames.len();
   let mut kept:Vec<Frame>=Vec::new();
   for f in self.frames.drain(..){let dup=kept.last().is_some_and(|p:&Frame|
     p.drawing==f.drawing&&p.content_hash==f.content_hash&&f.kind==FrameType::Keyframe);
     if !dup{kept.push(f);}}
   self.frames=kept;before-self.frames.len()}
 pub fn delete_selected(&mut self)->usize{let b=self.frames.len();self.frames.retain(|f|!f.selected);b-self.frames.len()}
 pub fn delete_active(&mut self,scene:i32)->bool{let Some(n)=self.active_frame(scene).map(|f|f.number)else{return false};
   self.frames.retain(|f|f.number!=n);true}
 pub fn delete_breakdowns(&mut self,selected_only:bool)->usize{let b=self.frames.len();
   self.frames.retain(|f|f.kind!=FrameType::Breakdown||(selected_only&&!f.selected));b-self.frames.len()}
}
pub fn calculate_offset(selected:&[i32],existing:&[i32])->i32{
  // Smallest positive shift landing all copies on free frame numbers.
  if selected.is_empty(){return 0;}
  for off in 1..=100_000{if selected.iter().all(|n|!existing.contains(&(n+off))){return off;}}0}
pub fn duplicate_selected(layer:&mut Layer)->usize{
  let sel:Vec<Frame>=layer.frames.iter().filter(|f|f.selected).cloned().collect();
  if sel.is_empty()||layer.locked{return 0;}
  let nums:Vec<i32>=sel.iter().map(|f|f.number).collect();
  let existing:Vec<i32>=layer.frames.iter().map(|f|f.number).collect();
  let off=calculate_offset(&nums,&existing);let count=sel.len();
  for f in &mut layer.frames{f.selected=false;}
  for mut f in sel{f.number+=off;f.selected=true;layer.frames.push(f);}
  layer.sort_frames();count}
pub fn snapped_frame_number(n:i32,targets:&[i32],threshold:i32)->i32{
  targets.iter().copied().filter(|t|(t-n).abs()<=threshold)
    .min_by_key(|t|(t-n).abs()).unwrap_or(n)}
pub fn mirrored_frame_number(n:i32,axis:i32)->i32{2*axis-n}
pub fn snap_selected(layer:&mut Layer,targets:&[i32],threshold:i32)->bool{
  let mut changed=false;let occupied:Vec<i32>=layer.frames.iter().filter(|f|!f.selected).map(|f|f.number).collect();
  for f in &mut layer.frames{if f.selected{let s=snapped_frame_number(f.number,targets,threshold);
    if s!=f.number&&!occupied.contains(&s){f.number=s;changed=true;}}}
  layer.sort_frames();changed}
pub fn mirror_selected(layer:&mut Layer,axis:i32)->bool{
  let occupied:Vec<i32>=layer.frames.iter().filter(|f|!f.selected).map(|f|f.number).collect();
  let mirrored:Vec<i32>=layer.frames.iter().filter(|f|f.selected).map(|f|mirrored_frame_number(f.number,axis)).collect();
  if mirrored.iter().any(|n|occupied.contains(n)){return false;}
  for f in &mut layer.frames{if f.selected{f.number=mirrored_frame_number(f.number,axis);}}
  layer.sort_frames();true}
#[derive(Clone,Debug,Default)] pub struct KeyframeClipboard{pub entries:Vec<(String,Frame)>}
impl KeyframeClipboard{
 pub fn copy(&mut self,layer:&Layer)->usize{self.entries=layer.frames.iter().filter(|f|f.selected)
   .map(|f|(layer.name.clone(),f.clone())).collect();self.entries.len()}
 pub fn free(&mut self){self.entries.clear();}
 /// Paste relative to `scene`, shifting so earliest copied frame lands there.
 pub fn paste(&self,layer:&mut Layer,scene:i32)->usize{
   let Some(first)=self.entries.iter().map(|(_,f)|f.number).min()else{return 0};
   if layer.locked{return 0;} let shift=scene-first;let mut c=0;
   for (_,f) in &self.entries{let n=f.number+shift;
     if layer.frame_at(n).is_none(){let mut nf=f.clone();nf.number=n;nf.selected=true;layer.frames.push(nf);c+=1;}}
   layer.sort_frames();c}}
pub fn curves_equal(a:&[f32],b:&[f32],eps:f32)->bool{a.len()==b.len()&&a.iter().zip(b).all(|(x,y)|(x-y).abs()<=eps)}
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str,pub undo:bool}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"GREASE_PENCIL_OT_insert_blank_frame",name:"Insert Blank Frame",description:"Insert a blank frame on the current scene frame",undo:true},
 OperatorDef{idname:"GREASE_PENCIL_OT_frame_clean_duplicate",name:"Delete Duplicate Frames",description:"Remove any keyframe that is a duplicate of the previous one",undo:true},
 OperatorDef{idname:"GREASE_PENCIL_OT_frame_duplicate",name:"Duplicate Active Frame(s)",description:"Make a copy of the active Grease Pencil frame(s)",undo:true},
 OperatorDef{idname:"GREASE_PENCIL_OT_active_frame_delete",name:"Delete Active Frame(s)",description:"Delete the active Grease Pencil frame(s)",undo:true},
 OperatorDef{idname:"GREASE_PENCIL_OT_delete_breakdown",name:"Delete Breakdown Frames",description:"Remove breakdown frames generated by interpolating between two Grease Pencil frames",undo:true}];
pub fn exec_actions(changed:bool,op:&str)->Vec<Action>{if changed{vec![Action::TagDepsgraph,Action::UndoPush(op.into())]}else{vec![Action::Report("No frames changed".into())]}}
#[cfg(test)] mod tests{use super::*;
 #[test]fn blank_and_active(){let mut l=Layer::default();assert!(l.insert_blank(10));assert!(!l.insert_blank(10));
   assert_eq!(l.active_frame(12).unwrap().number,10);assert!(l.active_frame(9).is_none());}
 #[test]fn clean_dup(){let mut l=Layer{frames:vec![Frame::new(1,Some(1),7),Frame::new(5,Some(1),7),Frame::new(9,Some(2),8)],..Default::default()};
   assert_eq!(l.clean_duplicates(),1);assert_eq!(l.frames.len(),2);}
 #[test]fn duplicate_offset(){let mut l=Layer{frames:vec![Frame::new(1,Some(1),1),Frame::new(2,Some(2),2)],..Default::default()};
   l.frames[0].selected=true;assert_eq!(duplicate_selected(&mut l),1);
   assert!(l.frames.iter().any(|f|f.number==3&&f.selected));}
 #[test]fn mirror_collision(){let mut l=Layer{frames:vec![Frame::new(1,Some(1),1),Frame::new(9,Some(2),2)],..Default::default()};
   l.frames[0].selected=true;assert!(!mirror_selected(&mut l,5));}}
