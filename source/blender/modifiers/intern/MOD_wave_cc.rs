//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_wave.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_wave.cc";
pub const ORIGINAL_LINES: u32 = 439;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a); if l>1e-12{vscale(a,1.0/l)}else{[0.0,0.0,0.0]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{let w=m[0][3]*p[0]+m[1][3]*p[1]+m[2][3]*p[2]+m[3][3];let q=[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]];if w.abs()>1e-12{vscale(q,1.0/w)}else{q}}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn set_weight(&mut self,vert:usize,group:u32,w:f32){if self.deform.len()<=vert{self.deform.resize(vert+1,Vec::new());}let d=&mut self.deform[vert];if let Some(e)=d.iter_mut().find(|(i,_)|*i==group){e.1=w;}else{d.push((group,w));}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0,0.0,0.0];}let mut n=[0.0f32;3];for i in 0..f.len(){let a=self.positions[f[i]];let b=self.positions[f[(i+1)%f.len()]];n=vadd(n,vcross(a,b));}vnorm(n)}
 pub fn face_area(&self,f:&[usize])->f32{if f.len()<3{return 0.0;}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}0.5*vlen(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=vscale(self.face_normal(f),self.face_area(f));for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{OnlyDeform,Constructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_NO_USER_ADD:u32=1<<8;
pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub type_id:i32,pub kind:ModifierKind,pub flags:u32,pub properties:&'static[&'static str],pub depends_on_time:bool}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Wave",name:"Wave",struct_name:"WaveModifierData",type_id:7,kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE,properties:&["use_x","use_y","use_cyclic","use_normal","start_position_x","start_position_y","start_position_object","falloff_radius","height","width","narrowness","speed","damping_time","lifetime","time_offset","vertex_group","invert_vertex_group","texture"],depends_on_time:true};
pub const FLAG_INVERT_VGROUP:i16=1<<0;pub const FLAG_X:i16=1<<1;pub const FLAG_Y:i16=1<<2;pub const FLAG_CYCL:i16=1<<3;
pub const FLAG_NORM:i16=1<<4;pub const FLAG_NORM_X:i16=1<<5;pub const FLAG_NORM_Y:i16=1<<6;pub const FLAG_NORM_Z:i16=1<<7;
#[derive(Clone,Debug)] pub struct WaveModifierData{pub texture:Option<String>,pub objectcenter:Option<String>,pub defgrp_name:String,
 pub flag:i16,pub startx:f32,pub starty:f32,pub height:f32,pub width:f32,pub narrow:f32,pub speed:f32,pub damp:f32,
 pub falloff:f32,pub timeoffs:f32,pub lifetime:f32}
impl Default for WaveModifierData{fn default()->Self{Self{texture:None,objectcenter:None,defgrp_name:String::new(),
 flag:FLAG_X|FLAG_Y|FLAG_CYCL|FLAG_NORM_X|FLAG_NORM_Y|FLAG_NORM_Z,startx:0.0,starty:0.0,height:0.5,width:1.5,
 narrow:1.5,speed:0.25,damp:10.0,falloff:0.0,timeoffs:0.0,lifetime:0.0}}}
pub fn life_factor(d:&WaveModifierData,ctime:f32)->f32{
 let damp=if d.damp==0.0{10.0}else{d.damp};
 if d.lifetime==0.0{return d.height;}
 let x=ctime-d.timeoffs;
 if x>d.lifetime{let lf=x-d.lifetime;
  if lf>damp{0.0}else{d.height*(1.0-(lf/damp).sqrt())}}
 else{d.height}}
/// Gaussian wave ring/line travelling with time, damped after lifetime.
pub fn deform_verts<F:Fn(usize,Vec3)->f32>(d:&WaveModifierData,mesh:&Mesh,positions:&mut[Vec3],ctime:f32,texture_factor:F){
 let lifefac=life_factor(d,ctime);if lifefac==0.0{return;}
 let axis=d.flag&(FLAG_X|FLAG_Y);
 let normals=if d.flag&FLAG_NORM!=0{mesh.vertex_normals()}else{Vec::new()};
 let group=mesh.group_index(&d.defgrp_name);
 let minfac=(-(d.width*d.narrow).powi(2)).exp();
 for (i,co) in positions.iter_mut().enumerate(){
  let x=co[0]-d.startx;let y=co[1]-d.starty;
  let mut def_weight=1.0f32;
  if group.is_some(){def_weight=mesh.weight(i,group);
   if d.flag&FLAG_INVERT_VGROUP!=0{def_weight=1.0-def_weight;}
   if def_weight==0.0{continue;}}
  let mut amplit=match axis{a if a==FLAG_X|FLAG_Y=>(x*x+y*y).sqrt(),FLAG_X=>x,FLAG_Y=>y,_=>0.0};
  amplit-=(ctime-d.timeoffs)*d.speed;
  if d.flag&FLAG_CYCL!=0&&d.width!=0.0{
   amplit=(amplit-d.width).rem_euclid(2.0*d.width)+d.width;
   if amplit>d.width{amplit-=2.0*d.width;}}
  let mut falloff_fac=1.0f32;
  if d.falloff!=0.0{
   let dist=match axis{a if a==FLAG_X|FLAG_Y=>(x*x+y*y).sqrt(),FLAG_X=>x.abs(),FLAG_Y=>y.abs(),_=>0.0};
   falloff_fac=(1.0-dist/d.falloff).clamp(0.0,1.0);}
  if falloff_fac!=0.0&&amplit>-d.width&&amplit<d.width{
   let a=amplit*d.narrow;
   let mut amp=(-a*a).exp()-minfac;
   amp*=texture_factor(i,*co);
   amp*=def_weight*falloff_fac;
   if !normals.is_empty(){
    if d.flag&FLAG_NORM_X!=0{co[0]+=lifefac*amp*normals[i][0];}
    if d.flag&FLAG_NORM_Y!=0{co[1]+=lifefac*amp*normals[i][1];}
    if d.flag&FLAG_NORM_Z!=0{co[2]+=lifefac*amp*normals[i][2];}}
   else{co[2]+=lifefac*amp;}}}}
#[cfg(test)] mod tests{use super::*;
#[test] fn centre_rises(){let m=Mesh{positions:vec![[0.,0.,0.]],..Default::default()};
 let d=WaveModifierData::default();let mut pos=vec![[0.,0.,0.]];
 deform_verts(&d,&m,&mut pos,0.0,|_,_|1.0);assert!(pos[0][2]>0.4);}
#[test] fn lifetime_damps_out(){let mut d=WaveModifierData::default();d.lifetime=1.0;d.damp=1.0;
 assert_eq!(life_factor(&d,5.0),0.0);}}

