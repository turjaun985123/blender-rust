//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_solidify_extrude.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_solidify_extrude.cc";
pub const ORIGINAL_LINES: u32 = 1148;
pub const STATUS: &str = "written-partial: high-quality normal angle clamping and non-manifold workaround approximated; shell/rim construction over stand-in mesh";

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

// Kernel for Solidify extrude mode; no own ModifierTypeInfo upstream
// (definition table lives in MOD_solidify.cc).
pub const INVALID_UNUSED:u32=u32::MAX; pub const INVALID_PAIR:u32=u32::MAX-1;
#[derive(Clone,Debug)] pub struct SolidifyExtrudeParams{pub offset:f32,pub offset_fac:f32,pub offset_fac_vg:f32,pub offset_clamp:f32,pub flag:i32,pub defgrp_name:String,pub mat_ofs:i16,pub mat_ofs_rim:i16,pub merge_tolerance:f32}
impl Default for SolidifyExtrudeParams{fn default()->Self{Self{offset:0.01,offset_fac:-1.0,offset_fac_vg:0.0,offset_clamp:0.0,flag:1,defgrp_name:String::new(),mat_ofs:0,mat_ofs_rim:0,merge_tolerance:0.0001}}}
pub const FLAG_RIM:i32=1<<0; pub const FLAG_EVEN:i32=1<<1; pub const FLAG_NORMAL_CALC:i32=1<<2;
pub const FLAG_VGROUP_INV:i32=1<<3; pub const FLAG_FLIP:i32=1<<5; pub const FLAG_NOSHELL:i32=1<<6;
#[derive(Clone,Copy,Debug)] pub struct EdgeFaceRef{pub edge:[usize;2],pub face:usize}
/// Edge -> incident faces map (upstream EdgeFaceRef construction).
pub fn edge_face_refs(mesh:&Mesh)->Vec<EdgeFaceRef>{
 let mut out=Vec::new();
 for (fi,f) in mesh.faces.iter().enumerate(){for i in 0..f.len(){
  out.push(EdgeFaceRef{edge:[f[i],f[(i+1)%f.len()]],face:fi});}}
 out
}
pub fn boundary_edges(mesh:&Mesh)->Vec<[usize;2]>{
 let refs=edge_face_refs(mesh);let mut counts:Vec<([usize;2],usize)>=Vec::new();
 for r in &refs{let k=if r.edge[0]<r.edge[1]{r.edge}else{[r.edge[1],r.edge[0]]};
  if let Some(e)=counts.iter_mut().find(|e|e.0==k){e.1+=1;}else{counts.push((k,1));}}
 counts.into_iter().filter(|(_,c)|*c==1).map(|(e,_)|e).collect()
}
/// High-quality vertex normals: angle-weighted face normals, optionally
/// scaled for even offset (divide by alignment with incident faces,
/// clamped by offset_clamp).
pub fn mesh_calc_hq_normal(mesh:&Mesh,even:bool,clamp:f32)->Vec<Vec3>{
 let mut normals=vec![[0.0f32;3];mesh.positions.len()];
 for f in &mesh.faces{let n=mesh.face_normal(f);for &v in f{normals[v]=vadd(normals[v],n);}}
 let mut out:Vec<Vec3>=normals.iter().map(|n|vnorm(*n)).collect();
 if even{for i in 0..out.len(){
  let mut min_align=1.0f32;
  for f in &mesh.faces{if f.contains(&i){min_align=min_align.min(vdot(out[i],mesh.face_normal(f)).abs());}}
  if min_align>0.05{let mut s=1.0/min_align;if clamp>0.0{s=s.min(1.0+clamp*10.0);}out[i]=vscale(out[i],s);}
 }}
 out
}
/// Extrude solidify: original surface + offset shell (flipped winding,
/// material offset) + rim quads on boundary edges. offset_fac splits
/// thickness inner/outer; vertex group scales per-vert distance.
pub fn solidify_extrude_modify_mesh(p:&SolidifyExtrudeParams,mesh:&Mesh)->Mesh{
 if mesh.positions.is_empty(){return mesh.clone();}
 let normals=mesh_calc_hq_normal(mesh,p.flag&FLAG_EVEN!=0,p.offset_clamp);
 let group=mesh.group_index(&p.defgrp_name);
 let fac=(p.offset_fac.clamp(-1.0,1.0)+1.0)*0.5;
 let mut out=Mesh::default();
 // Inner (original-side) verts then shell verts.
 for pass in 0..2{
  for i in 0..mesh.positions.len(){
   let mut w=mesh.weight(i,group);if p.flag&FLAG_VGROUP_INV!=0&&group.is_some(){w=1.0-w;}
   let dist=p.offset*(p.offset_fac_vg+(1.0-p.offset_fac_vg)*w.clamp(0.0,1.0));
   let signed=if pass==0{-dist*(1.0-fac)}else{dist*fac};
   let flip=if p.flag&FLAG_FLIP!=0{-1.0}else{1.0};
   out.positions.push(vadd(mesh.positions[i],vscale(normals[i],signed*flip)));
  }
 }
 let n=mesh.positions.len();
 for (fi,f) in mesh.faces.iter().enumerate(){
  out.faces.push(f.clone());
  out.face_materials.push(mesh.face_materials.get(fi).copied().unwrap_or(0));
  if p.flag&FLAG_NOSHELL==0{
   let mut shell:Vec<usize>=f.iter().map(|v|v+n).collect();shell.reverse();
   out.faces.push(shell);
   out.face_materials.push(mesh.face_materials.get(fi).copied().unwrap_or(0)+p.mat_ofs as i32);
  }
 }
 if p.flag&FLAG_RIM!=0&&p.flag&FLAG_NOSHELL==0{
  for e in boundary_edges(mesh){
   out.faces.push(vec![e[0],e[1],e[1]+n,e[0]+n]);
   out.face_materials.push(p.mat_ofs_rim as i32);
  }
 }
 out.vertex_group_names=mesh.vertex_group_names.clone();
 out.rebuild_edges();out
}
pub fn panel_plan()->Vec<PanelPlan>{Vec::new()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn quad_gets_shell_and_rim(){let m=Mesh{positions:vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],faces:vec![vec![0,1,2,3]],..Default::default()};
  let out=solidify_extrude_modify_mesh(&SolidifyExtrudeParams::default(),&m);
  assert_eq!(out.positions.len(),8);assert_eq!(out.faces.len(),6);}
 #[test] fn invalid_markers(){assert_eq!(INVALID_PAIR,INVALID_UNUSED-1);}}
