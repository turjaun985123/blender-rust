//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_lineart.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_lineart.cc";
pub const ORIGINAL_LINES: u32 = 569;
pub const STATUS: &str = "written-partial: line-art engine, job threading and depsgraph evaluation recorded as actions; modifier-limit and bake-target logic implemented";

#[derive(Clone,Debug,PartialEq)] pub struct LineartModifier{pub name:String,pub disabled:bool,
  pub target_layer:String,pub target_material:String,pub source_type:i32,pub source_object:String,
  pub collection:String,pub use_intersections:bool,pub use_material_boundaries:bool,
  pub level_start:i32,pub level_end:i32,pub crease_threshold:f32,pub chain_image_threshold:f32,
  pub angle_splitting_threshold:f32,pub shadow_selection:i32,pub shadow_selection_threshold:f32}
impl Default for LineartModifier{fn default()->Self{Self{name:"Line Art".into(),disabled:false,
  target_layer:String::new(),target_material:String::new(),source_type:0,source_object:String::new(),
  collection:String::new(),use_intersections:true,use_material_boundaries:false,level_start:0,
  level_end:2,crease_threshold:0.0,chain_image_threshold:0.01,angle_splitting_threshold:0.0,
  shadow_selection:0,shadow_selection_threshold:0.0}}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct LineartLimitInfo{pub level_start:i32,pub level_end:i32,
  pub crease_min:f32,pub crease_max:f32,pub chain_min:f32,pub chain_max:f32}
pub fn get_modifier_limits(mods:&[LineartModifier])->LineartLimitInfo{
  let mut info=LineartLimitInfo{level_start:i32::MAX,level_end:i32::MIN,
    crease_min:f32::MAX,crease_max:f32::MIN,chain_min:f32::MAX,chain_max:f32::MIN};
  for m in mods.iter().filter(|m|!m.disabled){
    info.level_start=info.level_start.min(m.level_start);info.level_end=info.level_end.max(m.level_end);
    info.crease_min=info.crease_min.min(m.crease_threshold);info.crease_max=info.crease_max.max(m.crease_threshold);
    info.chain_min=info.chain_min.min(m.chain_image_threshold);info.chain_max=info.chain_max.max(m.chain_image_threshold);}
  if info.level_start==i32::MAX{return LineartLimitInfo::default();}info}
pub fn set_modifier_limits(m:&mut LineartModifier,info:&LineartLimitInfo){
  m.level_start=info.level_start;m.level_end=info.level_end.max(info.level_start);
  m.crease_threshold=m.crease_threshold.clamp(info.crease_min,info.crease_max.max(info.crease_min));
  m.chain_image_threshold=m.chain_image_threshold.clamp(info.chain_min,info.chain_max.max(info.chain_min));}
pub fn first_lineart_modifier(mods:&[LineartModifier])->Option<&LineartModifier>{mods.first()}
pub fn modifier_is_disabled(m:&LineartModifier)->bool{m.disabled}
/// Guard: temporarily disable modifiers during bake, restore afterwards.
#[derive(Clone,Debug)] pub struct ModifierGuard{pub saved:Vec<bool>}
impl ModifierGuard{pub fn engage(mods:&mut [LineartModifier])->Self{
    let saved=mods.iter().map(|m|m.disabled).collect();
    for m in mods{m.disabled=true;}Self{saved}}
  pub fn restore(&self,mods:&mut [LineartModifier]){
    for (m,s) in mods.iter_mut().zip(&self.saved){m.disabled=*s;}}}
#[derive(Clone,Debug,Default)] pub struct LayerStrokes{pub layer:String,pub material:String,pub strokes:usize}
pub fn clear_strokes(layers:&mut [LayerStrokes],only_layer:Option<&str>)->usize{let mut c=0;
  for l in layers{if only_layer.map_or(true,|n|n==l.layer){c+=l.strokes;l.strokes=0;}}c}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BakeState{Idle,Running,Done,Cancelled,Failed}
#[derive(Clone,Debug)] pub struct LineartBakeJob{pub state:BakeState,pub progress:f32,
  pub targets:Vec<String>,pub current:usize,pub bake_all:bool,pub clear_first:bool,
  pub actions:Vec<String>}
impl LineartBakeJob{pub fn new(targets:Vec<String>,bake_all:bool,clear_first:bool)->Self{
   Self{state:BakeState::Idle,progress:0.0,targets,current:0,bake_all,clear_first,actions:vec![]}}
  pub fn start(&mut self){if self.targets.is_empty(){self.state=BakeState::Failed;
      self.actions.push("report:no line art target".into());return;}
    self.state=BakeState::Running;self.actions.push("job:start".into());
    if self.clear_first{self.actions.push("clear:target strokes".into());}}
  /// Bake one target; `produced` strokes come from the (external) line-art engine.
  pub fn bake_next(&mut self,produced:usize)->Option<(String,usize)>{
    if self.state!=BakeState::Running||self.current>=self.targets.len(){return None;}
    let target=self.targets[self.current].clone();self.current+=1;
    self.progress=self.current as f32/self.targets.len().max(1) as f32;
    self.actions.push(format!("bake:{target}:{produced}"));
    if self.current>=self.targets.len(){self.state=BakeState::Done;self.actions.push("tag:depsgraph".into());}
    Some((target,produced))}
  pub fn cancel(&mut self){if self.state==BakeState::Running{self.state=BakeState::Cancelled;
    self.actions.push("job:cancel".into());}}
  pub fn end(&mut self){self.actions.push("undo:Bake Line Art".into());}}
pub fn bake_targets(objects:&[(String,bool)],bake_all:bool,active:&str)->Vec<String>{
  if bake_all{objects.iter().filter(|(_,has)|*has).map(|(n,_)|n.clone()).collect()}
  else if objects.iter().any(|(n,has)|n==active&&*has){vec![active.into()]}else{Vec::new()}}
pub fn bake_description(bake_all:bool)->&'static str{
  if bake_all{"Bake Line Art for all Grease Pencil objects"}else{"Bake Line Art for current Grease Pencil object"}}
pub fn clear_description()->&'static str{"Clear all strokes in current Grease Pencil object"}
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"OBJECT_OT_lineart_bake_strokes",name:"Bake Line Art",description:"Bake Line Art for current Grease Pencil object"},
 OperatorDef{idname:"OBJECT_OT_lineart_clear",name:"Clear Baked Line Art",description:"Clear all strokes in current Grease Pencil object"}];
#[cfg(test)] mod tests{use super::*;
 #[test]fn limits(){let mut a=LineartModifier::default();a.level_start=1;a.level_end=3;a.crease_threshold=0.5;
   let mut b=LineartModifier::default();b.disabled=true;b.level_end=9;
   let info=get_modifier_limits(&[a,b]);assert_eq!((info.level_start,info.level_end),(1,3));}
 #[test]fn guard_restores(){let mut mods=vec![LineartModifier::default()];
   let g=ModifierGuard::engage(&mut mods);assert!(mods[0].disabled);g.restore(&mut mods);assert!(!mods[0].disabled);}
 #[test]fn job_flow(){let mut j=LineartBakeJob::new(vec!["A".into(),"B".into()],true,true);j.start();
   assert_eq!(j.bake_next(10).unwrap().1,10);j.bake_next(5);
   assert_eq!(j.state,BakeState::Done);assert_eq!(j.progress,1.0);}
 #[test]fn clear_only_layer(){let mut l=vec![LayerStrokes{layer:"A".into(),material:String::new(),strokes:3},
   LayerStrokes{layer:"B".into(),material:String::new(),strokes:2}];
   assert_eq!(clear_strokes(&mut l,Some("A")),3);assert_eq!(l[1].strokes,2);}}
