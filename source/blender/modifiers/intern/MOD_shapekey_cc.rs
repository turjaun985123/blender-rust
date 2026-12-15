//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_shapekey.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_shapekey.cc";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: key-block storage/driver evaluation live in the object layer; blend math over stand-in key sets only";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"ShapeKey",name:"ShapeKey",struct_name:"ShapeKeyModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE,icon:"ICON_DOT",properties:&[],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:false};
#[derive(Clone,Debug,Default)] pub struct KeyBlock{pub name:String,pub positions:Vec<Vec3>,pub value:f32,pub slider_min:f32,pub slider_max:f32,pub relative_key:Option<usize>,pub vertex_group:String}
#[derive(Clone,Debug,Default)] pub struct ShapeKeySet{pub basis:Vec<Vec3>,pub blocks:Vec<KeyBlock>,pub use_relative:bool}
/// Clamp a key value to its slider range (upstream clamps on RNA set).
pub fn clamped_value(b:&KeyBlock)->f32{b.value.clamp(b.slider_min.min(b.slider_max),b.slider_max.max(b.slider_min))}
/// Relative mode: basis + sum(value * (key - its relative reference)).
/// Absolute mode: interpolation along the block sequence by `eval_time`
/// is approximated by the same weighted sum (named omission above).
pub fn deform_verts(set:&ShapeKeySet,mesh:&Mesh,positions:&mut[Vec3]){
 for (i,p) in positions.iter_mut().enumerate(){
  let base=set.basis.get(i).copied().unwrap_or(*p); let mut out=base;
  for b in &set.blocks{
   let v=clamped_value(b); if v==0.0{continue;}
   let g=mesh.group_index(&b.vertex_group); let w=mesh.weight(i,g);
   let Some(kp)=b.positions.get(i) else{continue};
   let reference=match b.relative_key{Some(r)=>set.blocks.get(r).and_then(|rb|rb.positions.get(i)).copied().unwrap_or(base),None=>base};
   out=vadd(out,vscale(vsub(*kp,reference),v*w));
  }
  *p=out;
 }
}
/// Edit-mode variant: same blend, but only verts flagged selected move
/// away from basis (upstream EM path keeps unselected at basis).
pub fn deform_verts_em(set:&ShapeKeySet,mesh:&Mesh,positions:&mut[Vec3],selected:&[bool]){
 let orig:Vec<Vec3>=positions.to_vec(); deform_verts(set,mesh,positions);
 for i in 0..positions.len(){if !selected.get(i).copied().unwrap_or(false){positions[i]=set.basis.get(i).copied().unwrap_or(orig[i]);}}
}
/// Per-vertex matrices are identity for shape keys (pure translation of
/// cos); provided to mirror the definition table's deform_matrices slot.
pub fn deform_matrices(count:usize)->Vec<Mat4>{vec![IDENTITY;count]}
pub fn panel_plan()->Vec<PanelPlan>{Vec::new()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn blend_half(){let set=ShapeKeySet{basis:vec![[0.0;3]],blocks:vec![KeyBlock{name:"k".into(),positions:vec![[2.0,0.0,0.0]],value:0.5,slider_min:0.0,slider_max:1.0,relative_key:None,vertex_group:String::new()}],use_relative:true};
  let m=Mesh::default();let mut p=vec![[0.0;3]];deform_verts(&set,&m,&mut p);assert_eq!(p[0],[1.0,0.0,0.0]);}}
