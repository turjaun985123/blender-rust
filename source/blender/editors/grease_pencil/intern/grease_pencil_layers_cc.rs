//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_layers.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_layers.cc";
pub const ORIGINAL_LINES: u32 = 1252;
pub const STATUS: &str = "written-partial: RNA/UI list, bone-parent matrix evaluation and depsgraph tagging recorded as actions; layer tree operations implemented over stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum LayerMoveDirection{Up=-1,Down=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MergeMode{Down,Group,All}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DuplicateCopyMode{All,Active}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ColorTag{None,Color1,Color2,Color3,Color4,Color5,Color6,Color7,Color8}
#[derive(Clone,Debug,PartialEq)] pub struct Layer{pub name:String,pub group:Option<usize>,
  pub hidden:bool,pub locked:bool,pub selected:bool,pub opacity:f32,
  pub frames:Vec<i32>,pub masks:Vec<String>,pub parent:Option<String>,pub use_lights:bool}
impl Layer{pub fn new(name:&str)->Self{Self{name:name.into(),group:None,hidden:false,locked:false,
  selected:false,opacity:1.0,frames:vec![1],masks:vec![],parent:None,use_lights:false}}}
#[derive(Clone,Debug,PartialEq)] pub struct LayerGroup{pub name:String,pub parent:Option<usize>,
  pub hidden:bool,pub locked:bool,pub color:ColorTag,pub expanded:bool}
#[derive(Clone,Debug,Default)] pub struct GreasePencil{pub layers:Vec<Layer>,pub groups:Vec<LayerGroup>,
  pub active_layer:Option<usize>,pub active_group:Option<usize>}
impl GreasePencil{
 fn unique_layer_name(&self,base:&str)->String{if !self.layers.iter().any(|l|l.name==base){return base.into();}
   for i in 1..1000{let n=format!("{base}.{i:03}");if !self.layers.iter().any(|l|l.name==n){return n;}}base.into()}
 pub fn layer_add(&mut self,name:&str,group:Option<usize>)->usize{
   let name=self.unique_layer_name(name);let mut l=Layer::new(&name);l.group=group;
   let idx=match self.active_layer{Some(a)=>a+1,None=>self.layers.len()};
   self.layers.insert(idx,l);self.active_layer=Some(idx);idx}
 pub fn layer_group_add(&mut self,name:&str)->usize{
   self.groups.push(LayerGroup{name:name.into(),parent:self.active_group,hidden:false,
     locked:false,color:ColorTag::None,expanded:true});
   self.active_group=Some(self.groups.len()-1);self.groups.len()-1}
 pub fn layer_remove(&mut self)->bool{let Some(a)=self.active_layer else{return false};
   if a>=self.layers.len(){return false;}self.layers.remove(a);
   self.active_layer=if self.layers.is_empty(){None}else{Some(a.min(self.layers.len()-1))};true}
 pub fn layer_group_remove(&mut self,remove_layers:bool)->bool{
   let Some(g)=self.active_group else{return false};if g>=self.groups.len(){return false;}
   if remove_layers{self.layers.retain(|l|l.group!=Some(g));}
   else{for l in &mut self.layers{if l.group==Some(g){l.group=self.groups[g].parent;}}}
   self.groups.remove(g);
   for l in &mut self.layers{if let Some(x)=l.group{if x>g{l.group=Some(x-1);}}}
   for gr in &mut self.groups{if let Some(x)=gr.parent{if x>g{gr.parent=Some(x-1);}}}
   self.active_group=None;true}
 pub fn layer_move(&mut self,dir:LayerMoveDirection)->bool{
   let Some(a)=self.active_layer else{return false};
   let b=match dir{LayerMoveDirection::Up=>a.checked_sub(1),LayerMoveDirection::Down=>
     if a+1<self.layers.len(){Some(a+1)}else{None}};
   let Some(b)=b else{return false};
   // Moving across a group boundary adopts the neighbour group first.
   if self.layers[a].group!=self.layers[b].group{self.layers[a].group=self.layers[b].group;return true;}
   self.layers.swap(a,b);self.active_layer=Some(b);true}
 pub fn layer_active_set(&mut self,index:usize)->bool{
   if index<self.layers.len(){self.active_layer=Some(index);
     self.active_group=self.layers[index].group;true}else{false}}
 pub fn layer_hide(&mut self,unselected:bool)->usize{let mut c=0;
   for l in &mut self.layers{if l.selected!=unselected&&!l.hidden{l.hidden=true;c+=1;}}c}
 pub fn layer_reveal(&mut self)->usize{let mut c=0;
   for l in &mut self.layers{if l.hidden{l.hidden=false;c+=1;}}
   for g in &mut self.groups{g.hidden=false;}c}
 pub fn layer_isolate(&mut self)->bool{let Some(a)=self.active_layer else{return false};
   let already=self.layers.iter().enumerate().all(|(i,l)|l.hidden==(i!=a));
   for (i,l) in self.layers.iter_mut().enumerate(){l.hidden=if already{false}else{i!=a};
     l.locked=if already{l.locked}else{i!=a};}true}
 pub fn layer_lock_all(&mut self,lock:bool){for l in &mut self.layers{l.locked=lock;}}
 pub fn layer_duplicate(&mut self,mode:DuplicateCopyMode,scene:i32)->Option<usize>{
   let a=self.active_layer?;let mut copy=self.layers[a].clone();
   copy.name=self.unique_layer_name(&format!("{} copy",copy.name));
   if mode==DuplicateCopyMode::Active{copy.frames.retain(|f|*f<=scene);
     if let Some(last)=copy.frames.last().copied(){copy.frames=vec![last];}}
   self.layers.insert(a+1,copy);self.active_layer=Some(a+1);Some(a+1)}
 pub fn layer_merge(&mut self,mode:MergeMode)->Option<usize>{
   let a=self.active_layer?;
   let sources:Vec<usize>=match mode{
     MergeMode::Down=>if a+1<self.layers.len(){vec![a,a+1]}else{return None;},
     MergeMode::Group=>{let g=self.layers[a].group;
       self.layers.iter().enumerate().filter(|(_,l)|l.group==g).map(|(i,_)|i).collect()},
     MergeMode::All=>(0..self.layers.len()).collect()};
   if sources.len()<2{return None;}
   let mut frames:Vec<i32>=sources.iter().flat_map(|&i|self.layers[i].frames.clone()).collect();
   frames.sort_unstable();frames.dedup();
   let target=sources[0];self.layers[target].frames=frames;
   for &i in sources.iter().skip(1).rev(){self.layers.remove(i);}
   self.active_layer=Some(target);Some(target)}
 pub fn mask_add(&mut self,mask_layer:&str)->bool{let Some(a)=self.active_layer else{return false};
   if mask_layer==self.layers[a].name||self.layers[a].masks.iter().any(|m|m==mask_layer){return false;}
   self.layers[a].masks.push(mask_layer.into());true}
 pub fn mask_remove(&mut self,index:usize)->bool{let Some(a)=self.active_layer else{return false};
   if index<self.layers[a].masks.len(){self.layers[a].masks.remove(index);true}else{false}}
 pub fn mask_reorder(&mut self,index:usize,dir:LayerMoveDirection)->bool{
   let Some(a)=self.active_layer else{return false};let masks=&mut self.layers[a].masks;
   let b=match dir{LayerMoveDirection::Up=>index.checked_sub(1),
     LayerMoveDirection::Down=>if index+1<masks.len(){Some(index+1)}else{None}};
   let Some(b)=b else{return false};masks.swap(index,b);true}
 pub fn group_color_tag(&mut self,tag:ColorTag)->bool{
   let Some(g)=self.active_group else{return false};
   if g<self.groups.len(){self.groups[g].color=tag;true}else{false}}
 pub fn duplicate_to_object(&self,target:&mut GreasePencil,mode:DuplicateCopyMode,scene:i32)->bool{
   let Some(a)=self.active_layer else{return false};let mut copy=self.layers[a].clone();
   if mode==DuplicateCopyMode::Active{copy.frames.retain(|f|*f<=scene);}
   copy.name=target.unique_layer_name(&copy.name);copy.group=None;
   target.layers.push(copy);target.active_layer=Some(target.layers.len()-1);true}
 pub fn visible_layers(&self)->Vec<usize>{self.layers.iter().enumerate()
   .filter(|(_,l)|!l.hidden&&l.group.map_or(true,|g|!self.groups.get(g).is_some_and(|gr|gr.hidden)))
   .map(|(i,_)|i).collect()}
}
pub fn layer_parent_set(layer:&mut Layer,parent:&str)->bool{
  if parent.is_empty(){return false;}layer.parent=Some(parent.into());true}
pub fn layer_parent_clear(layer:&mut Layer,_keep_transform:bool){layer.parent=None;}
pub fn select_layer_channel(gp:&mut GreasePencil,index:Option<usize>){
  for (i,l) in gp.layers.iter_mut().enumerate(){l.selected=Some(i)==index;}}
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str}
macro_rules! op{($i:expr,$n:expr,$d:expr)=>{OperatorDef{idname:$i,name:$n,description:$d}}}
pub const OPERATORS:&[OperatorDef]=&[
 op!("GREASE_PENCIL_OT_layer_add","Add New Layer","Add a new Grease Pencil layer in the active object"),
 op!("GREASE_PENCIL_OT_layer_remove","Remove Layer","Remove the active Grease Pencil layer"),
 op!("GREASE_PENCIL_OT_layer_move","Reorder Layer","Move the active Grease Pencil layer or Group"),
 op!("GREASE_PENCIL_OT_layer_active","Set Active Layer","Set the active Grease Pencil layer"),
 op!("GREASE_PENCIL_OT_layer_group_add","Add New Layer Group","Add a new Grease Pencil layer group in the active object"),
 op!("GREASE_PENCIL_OT_layer_group_remove","Remove Layer Group","Remove Grease Pencil layer group in the active object"),
 op!("GREASE_PENCIL_OT_layer_hide","Hide Layer(s)","Hide selected/unselected Grease Pencil layers"),
 op!("GREASE_PENCIL_OT_layer_reveal","Show All Layers","Show all Grease Pencil layers"),
 op!("GREASE_PENCIL_OT_layer_isolate","Isolate Layers","Make only active layer visible/editable"),
 op!("GREASE_PENCIL_OT_layer_lock_all","Lock All Layers","Lock all Grease Pencil layers to prevent them from being accidentally modified"),
 op!("GREASE_PENCIL_OT_layer_duplicate","Duplicate Layer","Make a copy of the active Grease Pencil layer"),
 op!("GREASE_PENCIL_OT_layer_merge","Merge","Combine layers based on the mode into one layer"),
 op!("GREASE_PENCIL_OT_layer_mask_add","Add New Mask Layer","Add new layer as masking"),
 op!("GREASE_PENCIL_OT_layer_mask_remove","Remove Mask Layer","Remove Layer Mask"),
 op!("GREASE_PENCIL_OT_layer_mask_reorder","Reorder Grease Pencil Layer Mask","Reorder the active Grease Pencil mask layer up/down in the list"),
 op!("GREASE_PENCIL_OT_layer_group_color_tag","Grease Pencil Group Color Tag","Change layer group icon"),
 op!("GREASE_PENCIL_OT_layer_duplicate_object","Duplicate Layer to New Object","Make a copy of the active Grease Pencil layer to selected object")];
#[cfg(test)] mod tests{use super::*;
 #[test]fn add_move_remove(){let mut gp=GreasePencil::default();gp.layer_add("A",None);gp.layer_add("B",None);
   assert_eq!(gp.layers[1].name,"B");assert!(gp.layer_move(LayerMoveDirection::Up));
   assert_eq!(gp.layers[0].name,"B");assert!(gp.layer_remove());assert_eq!(gp.layers.len(),1);}
 #[test]fn unique_names(){let mut gp=GreasePencil::default();gp.layer_add("A",None);gp.layer_add("A",None);
   assert_eq!(gp.layers[1].name,"A.001");}
 #[test]fn isolate_toggles(){let mut gp=GreasePencil::default();gp.layer_add("A",None);gp.layer_add("B",None);
   gp.layer_isolate();assert!(gp.layers[0].hidden&&!gp.layers[1].hidden);
   gp.layer_isolate();assert!(!gp.layers[0].hidden);}
 #[test]fn merge_all_frames(){let mut gp=GreasePencil::default();gp.layer_add("A",None);gp.layer_add("B",None);
   gp.layers[0].frames=vec![1,10];gp.layers[1].frames=vec![5,10];gp.active_layer=Some(0);
   gp.layer_merge(MergeMode::All);assert_eq!(gp.layers.len(),1);assert_eq!(gp.layers[0].frames,vec![1,5,10]);}
 #[test]fn group_remove_keeps_layers(){let mut gp=GreasePencil::default();let g=gp.layer_group_add("G");
   gp.layer_add("A",Some(g));gp.active_group=Some(g);assert!(gp.layer_group_remove(false));
   assert_eq!(gp.layers.len(),1);assert_eq!(gp.layers[0].group,None);}}
