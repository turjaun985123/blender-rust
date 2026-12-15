// Bevel operator: properties, modal value kinds, offset conversion, profile sampling.
// Original: `source/blender/editors/mesh/editmesh_bevel.cc` (1238 lines). Stand-in types model editor data;
// no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_bevel.cc";
pub const ORIGINAL_LINES: u32 = 1238;
pub const STATUS: &str = "written-partial: BMesh bevel operator execution, modal/numinput handling, custom profile widget and RNA registration";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OffsetType{Offset,Width,Depth,Percent,Absolute}
pub const OFFSET_TYPE_ITEMS:&[(&str,&str,&str)]=&[
 ("OFFSET","Offset","Amount is offset of new edges from original"),
 ("WIDTH","Width","Amount is width of new face"),
 ("DEPTH","Depth","Amount is perpendicular distance from original edge to bevel face"),
 ("PERCENT","Percent","Amount is percent of adjacent edge length"),
 ("ABSOLUTE","Absolute","Amount is absolute distance along adjacent edge")];
pub const PROFILE_TYPE_ITEMS:&[(&str,&str,&str)]=&[
 ("SUPERELLIPSE","Superellipse","The profile can be a concave or convex curve"),
 ("CUSTOM","Custom","The profile can be any arbitrary path between its endpoints")];
pub const FACE_STRENGTH_ITEMS:&[(&str,&str,&str)]=&[
 ("NONE","None","Do not set face strength"),
 ("NEW","New","Set face strength on new faces only"),
 ("AFFECTED","Affected","Set face strength on new and modified faces only"),
 ("ALL","All","Set face strength on all faces")];
pub const MITER_OUTER_ITEMS:&[(&str,&str,&str)]=&[
 ("SHARP","Sharp","Outside of miter is sharp"),
 ("PATCH","Patch","Outside of miter is squared-off patch"),
 ("ARC","Arc","Outside of miter is arc")];
pub const MITER_INNER_ITEMS:&[(&str,&str,&str)]=&[
 ("SHARP","Sharp","Inside of miter is sharp"),
 ("ARC","Arc","Inside of miter is arc")];
pub const VMESH_ITEMS:&[(&str,&str,&str)]=&[
 ("ADJ","Grid Fill","Default patterned fill"),
 ("CUTOFF","Cutoff","Cut off the profile at intersections")];
pub const AFFECT_ITEMS:&[(&str,&str,&str)]=&[
 ("VERTICES","Vertices","Affect only vertices"),
 ("EDGES","Edges","Affect only edges")];
pub const PROFILE_HARD_MIN:f32=0.0;
pub const SEGMENTS_HARD_MAX:i32=1000;
/// Modal value kinds: offset, offset_pct, profile, segments.
pub const NUM_VALUE_KINDS:usize=4;
pub const VALUE_RNA_NAME:[&str;4]=["offset","offset_pct","profile","segments"];
pub const VALUE_SNAP_INCREMENTS:[f32;4]=[0.1,5.0,0.0,0.0];
pub const VALUE_PRECISION_FACTORS:[f32;4]=[0.1,0.2,0.0,0.0];
pub const VALUE_CLAMP_MIN:[f32;4]=[0.0,0.0,PROFILE_HARD_MIN,1.0];
pub const VALUE_CLAMP_MAX:[f32;4]=[1e6,100.0,1.0,SEGMENTS_HARD_MAX as f32];
pub const VALUE_START:[f32;4]=[0.0,0.0,0.5,1.0];
pub const VALUE_SCALE_PER_INCH:[f32;4]=[0.0,100.0,1.0,4.0];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ModalAction{Cancel,Confirm,SegmentsUp,SegmentsDown,
 OffsetTypeChange,ProfileTypeChange,MiterOuterChange,MiterInnerChange,
 VmeshChange,AffectChange,ClampOverlapToggle,LoopSlideToggle,
 MarkSeamToggle,MarkSharpToggle,HardenNormalsToggle}
#[derive(Clone,Debug,PartialEq)]
pub struct BevelProps{
 pub offset_type:OffsetType,pub offset:f32,pub offset_pct:f32,
 pub profile_type:&'static str,pub segments:i32,pub profile:f32,
 pub affect:&'static str,pub clamp_overlap:bool,pub loop_slide:bool,
 pub mark_seam:bool,pub mark_sharp:bool,pub material:i32,
 pub harden_normals:bool,pub face_strength_mode:&'static str,
 pub miter_outer:&'static str,pub miter_inner:&'static str,
 pub spread:f32,pub vmesh_method:&'static str,pub release_confirm:bool,
}
impl Default for BevelProps{fn default()->Self{Self{
 offset_type:OffsetType::Offset,offset:0.0,offset_pct:0.0,
 profile_type:"SUPERELLIPSE",segments:1,profile:0.5,affect:"EDGES",
 clamp_overlap:false,loop_slide:true,mark_seam:false,mark_sharp:false,
 material:-1,harden_normals:false,face_strength_mode:"NONE",
 miter_outer:"SHARP",miter_inner:"SHARP",spread:0.1,
 vmesh_method:"ADJ",release_confirm:false}}}
impl BevelProps{
 pub fn clamped(mut self)->Self{
  self.offset=self.offset.clamp(0.0,1e6);
  self.offset_pct=self.offset_pct.clamp(0.0,100.0);
  self.segments=self.segments.clamp(1,SEGMENTS_HARD_MAX);
  self.profile=self.profile.clamp(PROFILE_HARD_MIN,1.0);
  self.material=self.material.max(-1);
  self.spread=self.spread.clamp(0.0,1e6);self}
 /// get_bevel_offset: percent mode reads offset_pct.
 pub fn bevel_offset(&self)->f32{
  if self.offset_type==OffsetType::Percent{self.offset_pct}else{self.offset}}
}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub flags:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{idname:"MESH_OT_bevel",
 name:"Bevel",
 description:"Cut into selected items at an angle to create bevel or chamfer",
 flags:"REGISTER|UNDO|GRAB_CURSOR_XY|BLOCKING",
 props:"offset_type/offset/offset_pct/profile_type/segments/profile/affect/clamp_overlap/loop_slide/mark_seam/mark_sharp/material/harden_normals/face_strength_mode/miter_outer/miter_inner/spread/vmesh_method/release_confirm(hidden)"};
/// Convert amount between offset types for a symmetric edge with
/// adjacent face angle `angle` (radians between faces) and adjacent
/// edge length `edge_len`.
pub fn convert_amount(amount:f32,from:OffsetType,to:OffsetType,
 angle:f32,edge_len:f32)->f32{
 // Normalise to offset (distance from original edge along face).
 let half=(angle/2.0).max(1e-6);
 let offset=match from{
  OffsetType::Offset|OffsetType::Absolute=>amount,
  OffsetType::Width=>amount/(2.0*half.sin()),
  OffsetType::Depth=>amount/half.tan().max(1e-6),
  OffsetType::Percent=>amount/100.0*edge_len,
 };
 match to{
  OffsetType::Offset|OffsetType::Absolute=>offset,
  OffsetType::Width=>offset*2.0*half.sin(),
  OffsetType::Depth=>offset*half.tan(),
  OffsetType::Percent=>if edge_len>0.0{offset/edge_len*100.0}else{0.0},
 }}
/// Superellipse profile point: profile 0.5 = circular arc, <0.5 concave,
/// >0.5 convex/square. Returns (x,y) in unit square from (1,0) to (0,1).
pub fn profile_point(profile:f32,u:f32)->(f32,f32){
 let p=profile.clamp(0.0,1.0);
 // Exponent: p=0.5 -> 2 (circle); p->1 -> large (square); p->0 -> 0.5.
 let e=if p<0.5{0.5+3.0*p}else{2.0+8.0*(p-0.5)};
 let theta=u*std::f32::consts::FRAC_PI_2;
 (theta.cos().powf(2.0/e),theta.sin().powf(2.0/e))}
pub fn profile_samples(profile:f32,segments:i32)->Vec<(f32,f32)>{
 let n=segments.clamp(1,SEGMENTS_HARD_MAX) as usize;
 (0..=n).map(|i|profile_point(profile,i as f32/n as f32)).collect()}
#[derive(Clone,Debug,Default)]
pub struct BevelData{
 pub initial_length:[f32;NUM_VALUE_KINDS],
 pub scale:[f32;NUM_VALUE_KINDS],
 pub shift_value:[f32;NUM_VALUE_KINDS],
 pub value_mode:usize,pub is_modal:bool,pub canceled:bool,
}
impl BevelData{
 pub fn new(props:&BevelProps,is_modal:bool)->Self{
  let mut d=Self{is_modal,..Default::default()};
  d.initial_length=[props.offset,props.offset_pct,props.profile,
   props.segments as f32];
  d}
 /// Mouse set value: delta scaled, snapped when requested, clamped.
 pub fn mouse_set_value(&mut self,props:&mut BevelProps,delta:f32,
  precise:bool,snap:bool){
  let kind=self.value_mode.min(3);
  let mut v=self.initial_length[kind]+delta*self.scale[kind]
   *if precise{VALUE_PRECISION_FACTORS[kind].max(0.01)}else{1.0};
  if snap&&VALUE_SNAP_INCREMENTS[kind]>0.0{
   let s=VALUE_SNAP_INCREMENTS[kind];v=(v/s).round()*s;}
  v=v.clamp(VALUE_CLAMP_MIN[kind],VALUE_CLAMP_MAX[kind]);
  match kind{0=>{props.offset=v}1=>{props.offset_pct=v}
   2=>{props.profile=v}_=>{props.segments=v.round() as i32}}}
 pub fn apply_modal(&mut self,props:&mut BevelProps,action:ModalAction)->bool{
  match action{
   ModalAction::Cancel=>{self.canceled=true;false}
   ModalAction::Confirm=>false,
   ModalAction::SegmentsUp=>{props.segments=
     (props.segments+1).min(SEGMENTS_HARD_MAX);true}
   ModalAction::SegmentsDown=>{props.segments=
     (props.segments-1).max(1);true}
   ModalAction::ClampOverlapToggle=>{props.clamp_overlap=!props.clamp_overlap;true}
   ModalAction::LoopSlideToggle=>{props.loop_slide=!props.loop_slide;true}
   ModalAction::MarkSeamToggle=>{props.mark_seam=!props.mark_seam;true}
   ModalAction::MarkSharpToggle=>{props.mark_sharp=!props.mark_sharp;true}
   ModalAction::HardenNormalsToggle=>{
    props.harden_normals=!props.harden_normals;true}
   _=>true,
  }}
}
/// Status text summary (edbm_bevel_update_status_text, condensed).
pub fn status_text(props:&BevelProps)->String{
 format!("Bevel: offset {:.4} segments {} profile {:.3} affect {}",
  props.bevel_offset(),props.segments,props.profile,props.affect)}
/// UI visibility: offset vs offset_pct by type; spread only for arc miters.
pub fn ui_visible(props:&BevelProps)->Vec<&'static str>{
 let mut v=vec!["offset_type"];
 v.push(if props.offset_type==OffsetType::Percent{"offset_pct"}else{"offset"});
 v.extend(["segments","profile","affect","clamp_overlap","loop_slide",
  "mark_seam","mark_sharp","material","harden_normals",
  "face_strength_mode","miter_outer","miter_inner","vmesh_method"]);
 if props.miter_outer=="ARC"||props.miter_inner=="ARC"{v.push("spread");}
 v}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn defaults_and_clamp(){let p=BevelProps{segments:0,profile:2.0,
   ..Default::default()}.clamped();
  assert_eq!(p.segments,1);assert_eq!(p.profile,1.0);
  assert!(p.loop_slide);}
 #[test]fn profile_arc(){let (x,y)=profile_point(0.5,0.5);
  assert!((x*x+y*y-1.0).abs()<1e-5);
  assert_eq!(profile_samples(0.5,4).len(),5);}
 #[test]fn amount_roundtrip(){
  let w=convert_amount(0.2,OffsetType::Offset,OffsetType::Width,
   std::f32::consts::FRAC_PI_2,1.0);
  let back=convert_amount(w,OffsetType::Width,OffsetType::Offset,
   std::f32::consts::FRAC_PI_2,1.0);
  assert!((back-0.2).abs()<1e-6);}
 #[test]fn modal_segments(){let mut p=BevelProps::default();
  let mut d=BevelData::new(&p,true);
  d.apply_modal(&mut p,ModalAction::SegmentsUp);assert_eq!(p.segments,2);}
}
