//! Rust port of Bullet LinearMath `btIDebugDraw.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btIDebugDraw.h";
pub const ORIGINAL_LINES: u32 = 473;
pub const STATUS: &str = "written-partial: drawCone/drawCylinder tessellation variants and default-color object-state mapping unported; trait + line decomposition implemented";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>0.0{self.scale(1.0/l)}else{Self::default()}}
}

pub mod debug_mode{
 pub const NO_DEBUG:u32=0;pub const DRAW_WIREFRAME:u32=1;
 pub const DRAW_AABB:u32=2;pub const DRAW_FEATURES_TEXT:u32=4;
 pub const DRAW_CONTACT_POINTS:u32=8;pub const NO_DEACTIVATION:u32=16;
 pub const NO_HELP_TEXT:u32=32;pub const DRAW_TEXT:u32=64;
 pub const PROFILE_TIMINGS:u32=128;pub const ENABLE_SAT_COMPARISON:u32=256;
 pub const DISABLE_BULLET_LCP:u32=512;pub const ENABLE_CCD:u32=1024;
 pub const DRAW_CONSTRAINTS:u32=2048;pub const DRAW_CONSTRAINT_LIMITS:u32=4096;
 pub const FAST_WIREFRAME:u32=8192;pub const DRAW_NORMALS:u32=16384;
 pub const DRAW_FRAMES:u32=32768;pub const MAX_DEBUG_DRAW_MODE:u32=0xffff_ffff;
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DebugColors{
 pub active_object:Vec3,pub deactivated_object:Vec3,pub wants_deactivation:Vec3,
 pub disabled_deactivation:Vec3,pub disabled_simulation:Vec3,
 pub aabb:Vec3,pub contact_point:Vec3}
impl Default for DebugColors{
 fn default()->Self{Self{
  active_object:Vec3::new(1.0,1.0,1.0),deactivated_object:Vec3::new(0.0,1.0,0.0),
  wants_deactivation:Vec3::new(0.0,1.0,1.0),disabled_deactivation:Vec3::new(1.0,0.0,0.0),
  disabled_simulation:Vec3::new(1.0,1.0,0.0),aabb:Vec3::new(1.0,0.0,0.0),
  contact_point:Vec3::new(1.0,1.0,0.0)}}}
/// btIDebugDraw interface. Only draw_line/draw_contact_point/set_mode
/// are required; the rest decompose into lines like the original defaults.
pub trait BtIDebugDraw{
 fn draw_line(&mut self,from:Vec3,to:Vec3,color:Vec3);
 fn draw_contact_point(&mut self,point:Vec3,normal:Vec3,distance:f32,life_time:i32,color:Vec3);
 fn report_error_warning(&mut self,_warning:&str){}
 fn draw_3d_text(&mut self,_location:Vec3,_text:&str){}
 fn set_debug_mode(&mut self,mode:u32);
 fn get_debug_mode(&self)->u32;
 fn draw_sphere(&mut self,center:Vec3,radius:f32,color:Vec3){
  let seg=12;
  for axis in 0..3{for i in 0..seg{
   let a0=(i as f32/seg as f32)*std::f32::consts::TAU;
   let a1=((i+1) as f32/seg as f32)*std::f32::consts::TAU;
   let pt=|a:f32|{let(c,s)=(a.cos()*radius,a.sin()*radius);
    center.add(match axis{0=>Vec3::new(c,s,0.0),1=>Vec3::new(c,0.0,s),_=>Vec3::new(0.0,c,s)})};
   self.draw_line(pt(a0),pt(a1),color);}}}
 fn draw_box(&mut self,lo:Vec3,hi:Vec3,color:Vec3){
  let c=|x:f32,y:f32,z:f32|Vec3::new(x,y,z);
  let corners=[c(lo.x,lo.y,lo.z),c(hi.x,lo.y,lo.z),c(hi.x,hi.y,lo.z),c(lo.x,hi.y,lo.z),
               c(lo.x,lo.y,hi.z),c(hi.x,lo.y,hi.z),c(hi.x,hi.y,hi.z),c(lo.x,hi.y,hi.z)];
  for (a,b) in[(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)]{
   self.draw_line(corners[a],corners[b],color);}}
 fn draw_capsule(&mut self,radius:f32,half_height:f32,axis:usize,center:Vec3,color:Vec3){
  let mut off=Vec3::default();
  match axis{0=>off.x=half_height,1=>off.y=half_height,_=>off.z=half_height}
  self.draw_sphere(center.add(off),radius,color);
  self.draw_sphere(center.sub(off),radius,color);
  for s in[-1.0f32,1.0]{let mut d=Vec3::default();
   match axis{0=>d.y=s*radius,1=>d.x=s*radius,_=>d.x=s*radius}
   self.draw_line(center.add(off).add(d),center.sub(off).add(d),color);}}
 fn draw_plane(&mut self,normal:Vec3,constant:f32,color:Vec3,size:f32){
  let n=normal.normalized();let center=n.scale(-constant);
  let helper=if n.y.abs()<0.9{Vec3::new(0.0,1.0,0.0)}else{Vec3::new(1.0,0.0,0.0)};
  let u=n.cross(helper).normalized().scale(size);
  let v=n.cross(u).normalized().scale(size);
  let corners=[center.add(u).add(v),center.sub(u).add(v),center.sub(u).sub(v),center.add(u).sub(v)];
  for i in 0..4{self.draw_line(corners[i],corners[(i+1)%4],color);}}
 fn draw_arc(&mut self,center:Vec3,normal:Vec3,axis:Vec3,radius:f32,
             min_angle:f32,max_angle:f32,color:Vec3,draw_sector:bool){
  let n=normal.normalized();let u=axis.normalized();let v=n.cross(u);
  let seg=16;let mut prev=None;
  for i in 0..=seg{let a=min_angle+(max_angle-min_angle)*(i as f32/seg as f32);
   let p=center.add(u.scale(a.cos()*radius)).add(v.scale(a.sin()*radius));
   if let Some(q)=prev{self.draw_line(q,p,color);}
   if draw_sector&&(i==0||i==seg){self.draw_line(center,p,color);}
   prev=Some(p);}}
 fn draw_transform(&mut self,origin:Vec3,basis:[Vec3;3],length:f32){
  let colors=[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)];
  for i in 0..3{self.draw_line(origin,origin.add(basis[i].scale(length)),colors[i]);}}
}
/// Recording implementation (useful for tests/headless debug capture).
#[derive(Default)]
pub struct RecordingDebugDraw{
 pub lines:Vec<(Vec3,Vec3,Vec3)>,
 pub contacts:Vec<(Vec3,Vec3,f32)>,
 pub texts:Vec<(Vec3,String)>,pub warnings:Vec<String>,mode:u32}
impl BtIDebugDraw for RecordingDebugDraw{
 fn draw_line(&mut self,from:Vec3,to:Vec3,color:Vec3){self.lines.push((from,to,color));}
 fn draw_contact_point(&mut self,p:Vec3,n:Vec3,d:f32,_life:i32,_c:Vec3){
  self.contacts.push((p,n,d));self.draw_line(p,p.add(n.scale(d.abs().max(0.1))),_c);}
 fn report_error_warning(&mut self,w:&str){self.warnings.push(w.to_owned());}
 fn draw_3d_text(&mut self,loc:Vec3,text:&str){self.texts.push((loc,text.to_owned()));}
 fn set_debug_mode(&mut self,mode:u32){self.mode=mode;}
 fn get_debug_mode(&self)->u32{self.mode}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn box_and_sphere_emit_lines(){
  let mut d=RecordingDebugDraw::default();
  d.set_debug_mode(debug_mode::DRAW_WIREFRAME|debug_mode::DRAW_AABB);
  d.draw_box(Vec3::new(-1.0,-1.0,-1.0),Vec3::new(1.0,1.0,1.0),Vec3::new(1.0,0.0,0.0));
  assert_eq!(d.lines.len(),12);
  d.draw_sphere(Vec3::default(),1.0,Vec3::default());
  assert_eq!(d.lines.len(),12+36);
  assert_ne!(d.get_debug_mode()&debug_mode::DRAW_AABB,0);}}
