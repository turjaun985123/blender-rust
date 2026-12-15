//! Spin init/redo gizmo groups: axis dials, property get/set math.
//! Original: `source/blender/editors/mesh/editmesh_extrude_spin_gizmo.cc` (1080 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_extrude_spin_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 1080;
pub const STATUS: &str = "written-partial: gizmo drawing/interaction, message-bus subscription, tool-system integration and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(
  self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn len(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.len();
  if l>1e-8{self.scale(1.0/l)}else{Self::default()}}}
/// Rodrigues rotation of point around axis through center.
pub fn rotate_around(p:Vec3,center:Vec3,axis:Vec3,angle:f32)->Vec3{
 let a=axis.normalized();let v=p.sub(center);
 let (s,c)=(angle.sin(),angle.cos());
 center.add(v.scale(c)).add(a.cross(v).scale(s))
  .add(a.scale(a.dot(v)*(1.0-c)))}
#[derive(Clone,Debug,Default)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,
 pub faces:Vec<Vec<usize>>,pub vert_select:Vec<bool>}

pub const DIAL_ANGLE_PARTIAL:f32=std::f32::consts::FRAC_PI_2;
pub const DIAL_ANGLE_PARTIAL_MARGIN:f32=0.92;
#[derive(Clone,Copy,Debug)]
pub struct GizmoGroupDef{pub idname:&'static str,pub name:&'static str,
 pub flag:&'static str,pub poll:&'static str,pub setup:&'static str,
 pub draw_prepare:&'static str,pub extra:&'static str}
pub const GIZMO_GROUPS:&[GizmoGroupDef]=&[
 GizmoGroupDef{idname:"MESH_GGT_spin",name:"Mesh Spin Init",
  flag:"TOOL_FALLBACK_KEYMAP|3D",
  poll:"ED_gizmo_poll_or_unlink_delayed_from_tool",
  setup:"gizmo_mesh_spin_init_setup",
  draw_prepare:"gizmo_mesh_spin_init_draw_prepare",
  extra:"refresh; message_subscribe; invoke_prepare; axis enum_flag prop"},
 GizmoGroupDef{idname:"MESH_GGT_spin_redo",name:"Mesh Spin Redo",
  flag:"TOOL_FALLBACK_KEYMAP|3D",poll:"gizmo_mesh_spin_redo_poll",
  setup:"gizmo_mesh_spin_redo_setup",
  draw_prepare:"gizmo_mesh_spin_redo_draw_prepare",
  extra:"modal_from_setup"},
];
pub const GIZMO_TYPES:&[&str]=&["GIZMO_GT_dial_3d","GIZMO_GT_button_2d",
 "GIZMO_GT_arrow_3d","GIZMO_GT_move_3d"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Axis{X,Y,Z}
impl Axis{
 pub fn vec(self)->Vec3{match self{Self::X=>Vec3::new(1.,0.,0.),
  Self::Y=>Vec3::new(0.,1.,0.),Self::Z=>Vec3::new(0.,0.,1.)}}
 pub fn flag(self)->u8{match self{Self::X=>1,Self::Y=>2,Self::Z=>4}}
}
#[derive(Clone,Debug)]
pub struct SpinInitData{
 pub axis_flag:u8,          // which xyz dials visible
 pub gizmo_center:Vec3,
 pub use_auto_merge:bool,
 pub hidden:[bool;3],
}
impl Default for SpinInitData{fn default()->Self{Self{axis_flag:0b111,
 gizmo_center:Vec3::default(),use_auto_merge:true,hidden:[false;3]}}}
impl SpinInitData{
 /// Refresh: dial visibility from axis flag; center from selection.
 pub fn refresh(&mut self,selection_center:Vec3){
  self.gizmo_center=selection_center;
  for (i,axis) in [Axis::X,Axis::Y,Axis::Z].iter().enumerate(){
   self.hidden[i]=self.axis_flag&axis.flag()==0;}}
 /// Axis orientation basis for a dial: tangent axes around axis_vec.
 pub fn axis_orientation(axis:Axis)->(Vec3,Vec3){
  let a=axis.vec();
  let t=if a.x.abs()<0.9{Vec3::new(1.,0.,0.)}else{Vec3::new(0.,1.,0.)};
  let u=a.cross(t).normalized();let v=a.cross(u);(u,v)}
 /// Invoke-prepare: choosing a dial sets operator axis/center.
 pub fn invoke_prepare(&self,axis:Axis)->(Vec3,Vec3){
  (self.gizmo_center,axis.vec())}
}
#[derive(Clone,Debug,PartialEq)]
pub struct SpinRedoData{
 pub center:Vec3,pub axis:Vec3,pub angle:f32,pub steps:i32,
 pub rotate_axis:Vec3,pub op_idname:Option<&'static str>,
}
impl Default for SpinRedoData{fn default()->Self{Self{
 center:Vec3::default(),axis:Vec3::new(0.,0.,1.),
 angle:std::f32::consts::FRAC_PI_2,steps:12,
 rotate_axis:Vec3::new(1.,0.,0.),op_idname:None}}}
impl SpinRedoData{
 pub fn poll(&self)->bool{self.op_idname==Some("MESH_OT_spin")}
 /// Update orient axis: perpendicular to spin axis.
 pub fn update_orient_axis(&mut self){
  let t=if self.axis.x.abs()<0.9{Vec3::new(1.,0.,0.)}
   else{Vec3::new(0.,1.,0.)};
  self.rotate_axis=self.axis.cross(t).normalized();}
 pub fn update_from_op(&mut self,center:Vec3,axis:Vec3,angle:f32,steps:i32){
  self.center=center;self.axis=axis.normalized();
  self.angle=angle;self.steps=steps;self.update_orient_axis();}
 /// Depth property (arrow along axis): get/set center offset.
 pub fn prop_depth_get(&self,gizmo_loc:Vec3)->f32{
  self.axis.dot(self.center.sub(gizmo_loc))}
 pub fn prop_depth_set(&mut self,gizmo_loc:Vec3,depth:f32){
  let cur=self.prop_depth_get(gizmo_loc);
  self.center=self.center.add(self.axis.scale(depth-cur));}
 /// Translate property: center follows gizmo.
 pub fn prop_translate_set(&mut self,loc:Vec3){self.center=loc;}
 /// Axis-angle property: rotate spin axis around rotate_axis.
 pub fn prop_axis_angle_set(&mut self,delta:f32){
  self.axis=rotate_around(self.axis.add(self.center),self.center,
   self.rotate_axis,delta).sub(self.center).normalized();
  self.update_orient_axis();}
 /// Angle property (dial): clamp partial dial display.
 pub fn prop_angle_get(&self)->f32{self.angle}
 pub fn prop_angle_set(&mut self,angle:f32){self.angle=angle;}
 pub fn dial_display_angle(&self)->f32{
  self.angle.clamp(-DIAL_ANGLE_PARTIAL*DIAL_ANGLE_PARTIAL_MARGIN,
                    DIAL_ANGLE_PARTIAL*DIAL_ANGLE_PARTIAL_MARGIN)}
 /// Exec redo: re-run spin with current values (returns props tuple).
 pub fn exec(&self)->(Vec3,Vec3,f32,i32){
  (self.center,self.axis,self.angle,self.steps)}
}
/// Draw-prepare visibility for redo gizmos.
pub fn redo_draw_prepare(data:&SpinRedoData)->bool{data.poll()}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn init_visibility(){let mut d=SpinInitData{axis_flag:0b101,
   ..Default::default()};
  d.refresh(Vec3::new(1.,2.,3.));
  assert_eq!(d.hidden,[false,true,false]);
  assert_eq!(d.invoke_prepare(Axis::Z),
   (Vec3::new(1.,2.,3.),Vec3::new(0.,0.,1.)));}
 #[test]fn redo_props(){let mut d=SpinRedoData{
   op_idname:Some("MESH_OT_spin"),..Default::default()};
  assert!(d.poll()&&redo_draw_prepare(&d));
  d.prop_depth_set(Vec3::default(),2.0);
  assert_eq!(d.center,Vec3::new(0.,0.,2.));
  d.prop_axis_angle_set(std::f32::consts::FRAC_PI_2);
  assert!(d.axis.z.abs()<1e-6);
  d.prop_angle_set(10.0);
  assert!(d.dial_display_angle()<=DIAL_ANGLE_PARTIAL);}
}
