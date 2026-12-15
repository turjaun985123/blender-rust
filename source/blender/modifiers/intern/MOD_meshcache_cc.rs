//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_meshcache.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_meshcache.cc";
pub const ORIGINAL_LINES: u32 = 411;
pub const STATUS: &str = "written-partial: shape-key Integrate relative deform approximated by overwrite blend";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Vec4=[f32;4]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn safe_div(a:f32,b:f32)->f32{if b==0.0{0.0}else{a/b}}
pub fn safe_rcp(a:f32)->f32{if a==0.0{0.0}else{1.0/a}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
 pub fn neighbours(&self)->Vec<Vec<usize>>{let mut n=vec![Vec::new();self.positions.len()];for e in &self.edges{if e[0]<n.len()&&e[1]<n.len(){if !n[e[0]].contains(&e[1]){n[e[0]].push(e[1]);}if !n[e[1]].contains(&e[0]){n[e[1]].push(e[0]);}}}n}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}
pub fn panel_kids(id:&'static str,label:&'static str,props:&[&'static str],kids:Vec<PanelPlan>)->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:kids}}

pub const TYPE_MDD:i8=1; pub const TYPE_PC2:i8=2;
pub const TIME_FRAME:i8=0; pub const TIME_SECONDS:i8=1; pub const TIME_FACTOR:i8=2;
pub const INTERP_NONE:i8=0; pub const INTERP_LINEAR:i8=1;
pub const FRAME_SNAP_EPS:f32=0.0001;
/// Frame index pair + blend factor for a fractional frame.
pub fn calc_range(frame:f32,interp:i8,frame_tot:i32)->([i32;2],f32){
 if frame_tot<=0{return([0,0],1.0);}
 if interp==INTERP_NONE{
  let i=(frame.round() as i32).clamp(0,frame_tot-1);return([i,i],1.0);}
 let tframe=frame.floor();let range=frame-tframe;
 let mut idx=[tframe as i32,tframe as i32];let mut factor=1.0f32;
 if range>FRAME_SNAP_EPS{idx[1]+=1;factor=range;}
 if idx[0]>=frame_tot||idx[1]>=frame_tot{idx=[frame_tot-1,frame_tot-1];factor=1.0;}
 else if idx[0]<0||idx[1]<0{idx=[0,0];factor=1.0;}
 (idx,factor)}
pub fn blend_frame(dst:&mut[Vec3],src:&[Vec3],factor:f32){
 for (d,s) in dst.iter_mut().zip(src.iter()){
  if factor>=1.0{*d=*s;}else{*d=vlerp(*d,*s,factor);}}}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"MeshCache",name:"MeshCache",struct_name:"MeshCacheModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_MESHDEFORM",properties:&["cache_format","filepath","factor","deform_mode","interpolation","vertex_group","invert_vertex_group"],depends_on_time:true,has_deform:true,has_modify_mesh:false,has_panel:true};
pub const FLAG_INVERT_VERTEX_GROUP:i8=1<<0;
pub const PLAY_CFEA:i8=0; pub const PLAY_EVAL:i8=1;
pub const DEFORM_OVERWRITE:i8=0; pub const DEFORM_INTEGRATE:i8=1;
pub const FLIP_X:i8=1<<0; pub const FLIP_Y:i8=1<<1; pub const FLIP_Z:i8=1<<2;
#[derive(Clone,Debug)] pub struct MeshCacheModifierData{pub flag:i8,pub cache_type:i8,pub time_mode:i8,pub play_mode:i8,
 pub forward_axis:i8,pub up_axis:i8,pub flip_axis:i8,pub interp:i8,pub factor:f32,pub deform_mode:i8,
 pub defgrp_name:String,pub frame_start:f32,pub frame_scale:f32,pub eval_frame:f32,pub eval_time:f32,pub eval_factor:f32,pub filepath:String}
impl Default for MeshCacheModifierData{fn default()->Self{Self{flag:0,cache_type:TYPE_MDD,time_mode:TIME_FRAME,play_mode:PLAY_CFEA,
 forward_axis:1,up_axis:2,flip_axis:0,interp:INTERP_LINEAR,factor:1.0,deform_mode:DEFORM_OVERWRITE,
 defgrp_name:String::new(),frame_start:0.0,frame_scale:1.0,eval_frame:0.0,eval_time:0.0,eval_factor:0.0,filepath:String::new()}}}
pub fn depends_on_time(d:&MeshCacheModifierData)->bool{d.play_mode==PLAY_CFEA}
pub fn is_disabled(d:&MeshCacheModifierData)->bool{d.factor<=0.0||d.filepath.is_empty()}
/// Cache time from scene time (CFEA) or the eval properties.
pub fn cache_time(d:&MeshCacheModifierData,scene_ctime:f32,fps:f32)->f32{
 if d.play_mode==PLAY_CFEA{
  let time=match d.time_mode{TIME_FRAME=>scene_ctime,_=>scene_ctime/fps};
  d.frame_scale*time-d.frame_start}
 else{match d.time_mode{TIME_FRAME=>d.eval_frame,TIME_SECONDS=>d.eval_time,_=>d.eval_factor}}}
/// Axis conversion: cache forward/up axes (0=X,1=Y,2=Z, sign via flip)
/// remapped onto Blender forward=Y, up=Z; third axis keeps handedness.
pub fn axis_convert(d:&MeshCacheModifierData,p:Vec3)->Vec3{
 let fwd=(d.forward_axis.clamp(0,2)) as usize;
 let up=(d.up_axis.clamp(0,2)) as usize;
 let side=3-fwd-up.min(2).saturating_sub(if up==fwd{1}else{0});
 let side=if side==fwd||side==up{(0..3).find(|&i|i!=fwd&&i!=up).unwrap_or(0)}else{side};
 let mut out=[p[side],p[fwd],p[up]];
 if d.flip_axis&FLIP_X!=0{out[0]=-out[0];}
 if d.flip_axis&FLIP_Y!=0{out[1]=-out[1];}
 if d.flip_axis&FLIP_Z!=0{out[2]=-out[2];}
 out}
/// Blend cache positions (already read for the current time) into the
/// deform positions with factor / vertex-group weighting.
pub fn deform_verts(d:&MeshCacheModifierData,mesh:&Mesh,cache:&[Vec3],positions:&mut[Vec3]){
 if cache.len()!=positions.len(){return;}
 let group=mesh.group_index(&d.defgrp_name);
 for i in 0..positions.len(){
  let converted=axis_convert(d,cache[i]);
  let fac=match group{
   Some(g)=>{let w=mesh.weight(i,Some(g));
    if d.flag&FLAG_INVERT_VERTEX_GROUP!=0{d.factor*(1.0-w)}else{d.factor*w}}
   None=>d.factor};
  positions[i]=vlerp(positions[i],converted,fac);}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("mesh_cache","MeshCache",
 &["cache_format","filepath","factor","deform_mode","interpolation","vertex_group","invert_vertex_group"],
 vec![panel("time_remapping","Time Remapping",&["time_mode","play_mode","frame_start","frame_scale","eval_frame","eval_time","eval_factor"]),
  panel("axis_mapping","Axis Mapping",&["forward_axis","up_axis","flip_axis"])])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=MeshCacheModifierData::default();
  assert_eq!(d.cache_type,TYPE_MDD);assert_eq!(d.forward_axis,1);assert_eq!(d.up_axis,2);assert!(is_disabled(&d));}
 #[test] fn time_modes(){let mut d=MeshCacheModifierData::default();
  assert_eq!(cache_time(&d,10.0,24.0),10.0);
  d.time_mode=TIME_SECONDS;assert_eq!(cache_time(&d,48.0,24.0),2.0);}
 #[test] fn identity_axes(){let d=MeshCacheModifierData::default();
  assert_eq!(axis_convert(&d,[1.0,2.0,3.0]),[1.0,2.0,3.0]);}}
