//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_normal_edit.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_normal_edit.cc";
pub const ORIGINAL_LINES: u32 = 708;
pub const STATUS: &str = "written-partial: custom split-normal layer writeback approximated as per-vertex normals; target-object transform supplied by caller";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"NormalEdit",name:"NormalEdit",struct_name:"NormalEditModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,icon:"ICON_MOD_NORMALEDIT",properties:&["mode","target","vertex_group","mix_mode","mix_factor","mix_limit","offset","use_absolute_offset","invert_vertex_group"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
// DNA: mode Radial=0 Directional=1; mix Copy=0 Add=1 Sub=2 Mul=3 (verified).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Mode{Radial=0,Directional=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MixMode{Copy=0,Add=1,Sub=2,Mul=3}
pub const FLAG_ABSOLUTE_OFFSET:i32=1<<0; pub const FLAG_INVERT_VGROUP:i32=1<<1;
#[derive(Clone,Debug)] pub struct NormalEditModifierData{pub defgrp_name:String,pub target:Option<String>,pub mode:Mode,pub flag:i32,pub mix_mode:MixMode,pub mix_factor:f32,pub mix_limit:f32,pub offset:Vec3}
impl Default for NormalEditModifierData{fn default()->Self{Self{defgrp_name:String::new(),target:None,mode:Mode::Radial,flag:0,mix_mode:MixMode::Copy,mix_factor:1.0,mix_limit:std::f32::consts::PI,offset:[0.0;3]}}}
pub fn is_disabled(d:&NormalEditModifierData,mesh:&Mesh)->bool{mesh.positions.is_empty()||(d.mode==Mode::Directional&&d.target.is_none()&&vlen(d.offset)==0.0)}
/// Generate the source directions normals are pulled toward.
/// Radial: from ellipsoid centre (offset) through each vert, scaled by
/// offset components when absolute offset is off. Directional: the
/// offset vector itself (or target direction supplied via offset).
pub fn generate_directions(d:&NormalEditModifierData,mesh:&Mesh)->Vec<Vec3>{
 match d.mode{
  Mode::Radial=>mesh.positions.iter().map(|p|{
   let mut dir=vsub(*p,d.offset);
   if d.flag&FLAG_ABSOLUTE_OFFSET==0{for i in 0..3{if d.offset[i]!=0.0{dir[i]/=d.offset[i].abs();}}}
   vnorm(dir)}).collect(),
  Mode::Directional=>vec![vnorm(d.offset);mesh.positions.len()],
 }
}
/// Mix generated directions into existing normals. Mix factor is scaled
/// by vertex weight; the angular change is clamped to mix_limit.
pub fn mix_normals(d:&NormalEditModifierData,mesh:&Mesh,generated:&[Vec3],normals:&mut[Vec3]){
 let group=mesh.group_index(&d.defgrp_name);
 for i in 0..normals.len().min(generated.len()){
  let mut w=mesh.weight(i,group);if d.flag&FLAG_INVERT_VGROUP!=0&&group.is_some(){w=1.0-w;}
  let f=(d.mix_factor*w).clamp(0.0,1.0);
  let old=vnorm(normals[i]);let gen=generated[i];
  let target=match d.mix_mode{
   MixMode::Copy=>gen,
   MixMode::Add=>vnorm(vadd(old,vscale(gen,f))),
   MixMode::Sub=>vnorm(vsub(old,vscale(gen,f))),
   MixMode::Mul=>vnorm([old[0]*gen[0],old[1]*gen[1],old[2]*gen[2]]),
  };
  // Clamp angular deviation from the original normal.
  let cosang=vdot(old,target).clamp(-1.0,1.0);let ang=cosang.acos();
  let mixed=if ang>d.mix_limit&&ang>1e-9{vnorm(vlerp(old,target,d.mix_limit/ang))}else{target};
  normals[i]=vnorm(vlerp(old,mixed,if d.mix_mode==MixMode::Copy{f}else{1.0}));
 }
}
/// Flip generated normals that oppose their face normal (upstream
/// faces_check_flip keeps shading consistent on closed meshes).
pub fn faces_check_flip(mesh:&Mesh,normals:&mut[Vec3]){
 for f in &mesh.faces{let fn_=mesh.face_normal(f);
  for &v in f{if vdot(normals[v],fn_)<0.0{normals[v]=vscale(normals[v],-1.0);}}}
}
pub fn modify_mesh(d:&NormalEditModifierData,mesh:&Mesh)->Vec<Vec3>{
 let mut normals=mesh.vertex_normals();
 if is_disabled(d,mesh){return normals;}
 let generated=generate_directions(d,mesh);
 mix_normals(d,mesh,&generated,&mut normals);
 faces_check_flip(mesh,&mut normals);
 normals
}
pub fn panel_plan()->Vec<PanelPlan>{let mut p=panel("normal_edit","Normal Edit",&["mode","target","vertex_group"]);
 p.children.push(panel("mix","Mix",&["mix_mode","mix_factor","mix_limit"]));
 p.children.push(panel("offset","Offset",&["offset","use_absolute_offset"]));vec![p]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=NormalEditModifierData::default();assert_eq!(d.mix_factor,1.0);assert_eq!(d.mode,Mode::Radial);}
 #[test] fn radial_points_out(){let m=Mesh{positions:vec![[1.0,0.0,0.0]],..Default::default()};
  let dirs=generate_directions(&NormalEditModifierData::default(),&m);assert_eq!(dirs[0],[1.0,0.0,0.0]);}}
