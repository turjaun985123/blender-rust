//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_screw.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_screw.cc";
pub const ORIGINAL_LINES: u32 = 1159;
pub const STATUS: &str = "written-partial: exact edge-loop stitching/flip heuristics approximated by profile revolution with merge-distance welding";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Screw",name:"Screw",struct_name:"ScrewModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,icon:"ICON_MOD_SCREW",properties:&["axis","object","steps","render_steps","iterations","screw_offset","angle","merge_threshold","use_smooth_shade","use_merge_vertices","use_normal_calculate","use_normal_flip","use_stretch_uvs"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
pub const SV_UNUSED:u32=u32::MAX; pub const SV_INVALID:u32=u32::MAX-1;
pub fn sv_is_valid(v:u32)->bool{v<SV_INVALID}
pub const FLAG_SMOOTH_SHADING:i32=1<<0; pub const FLAG_MERGE:i32=1<<1; pub const FLAG_NORMAL_CALC:i32=1<<2; pub const FLAG_NORMAL_FLIP:i32=1<<3;
#[derive(Clone,Debug)] pub struct ScrewModifierData{pub ob_axis:Option<String>,pub steps:u32,pub render_steps:u32,pub iter:u32,pub screw_ofs:f32,pub angle:f32,pub merge_dist:f32,pub flag:i32,pub axis:i8}
impl Default for ScrewModifierData{fn default()->Self{Self{ob_axis:None,steps:16,render_steps:16,iter:1,screw_ofs:0.0,angle:std::f32::consts::TAU,merge_dist:0.01,flag:FLAG_SMOOTH_SHADING,axis:2}}}
fn rotate(p:Vec3,axis:usize,angle:f32)->Vec3{
 let (s,c)=(angle.sin(),angle.cos());let mut out=p;
 let (a,b)=match axis{0=>(1,2),1=>(2,0),_=>(0,1)};
 out[a]=p[a]*c-p[b]*s;out[b]=p[a]*s+p[b]*c;out
}
/// Revolve the profile (verts + edges) around the axis: `steps` copies
/// per iteration, each rotated by angle/steps and translated by
/// screw_ofs/steps along the axis, stitched with quads along profile
/// edges. Closed full turns weld the seam when merge is enabled or the
/// angle is a full turn; verts on the axis collapse via merge distance.
pub fn modify_mesh(d:&ScrewModifierData,mesh:&Mesh,use_render_params:bool)->Mesh{
 let steps=(if use_render_params{d.render_steps}else{d.steps}).max(1) as usize;
 let axis=d.axis.clamp(0,2) as usize;
 let total_steps=steps*(d.iter.max(1) as usize);
 let full_turn=(d.angle.abs()-std::f32::consts::TAU).abs()<1e-5&&d.screw_ofs==0.0;
 let rings=if full_turn{total_steps}else{total_steps+1};
 let mut out=Mesh::default();
 for ring in 0..rings{
  let t=ring as f32/steps as f32;
  let ang=d.angle*t/(d.iter.max(1) as f32);
  for p in &mesh.positions{
   let mut q=rotate(*p,axis,ang);q[axis]+=d.screw_ofs*t;
   out.positions.push(q);
  }
 }
 let n=mesh.positions.len();
 let ring_count=if full_turn{total_steps}else{total_steps};
 for ring in 0..ring_count{
  let next=if full_turn{(ring+1)%rings}else{ring+1};
  for e in &mesh.edges{
   let (a,b)=(ring*n+e[0],ring*n+e[1]);
   let (a2,b2)=(next*n+e[0],next*n+e[1]);
   if a==b||a2==b2{continue;}
   out.faces.push(vec![a,b,b2,a2]);
  }
  // Original faces only on the first ring when not a closed revolution
  // of a surface profile; upstream keeps them as caps in that case.
  if ring==0&&!full_turn{for f in &mesh.faces{out.faces.push(f.clone());}}
 }
 if d.flag&FLAG_MERGE!=0{merge_close(&mut out,d.merge_dist);}
 out.rebuild_edges();out
}
/// Weld verts closer than `dist` (axis doubles removal).
pub fn merge_close(mesh:&mut Mesh,dist:f32){
 if dist<=0.0{return;}
 let mut remap:Vec<usize>=(0..mesh.positions.len()).collect();
 for i in 0..mesh.positions.len(){for j in 0..i{
  if vlen(vsub(mesh.positions[i],mesh.positions[j]))<=dist{remap[i]=remap[j];break;}
 }}
 for f in &mut mesh.faces{for v in f.iter_mut(){*v=remap[*v];}f.dedup();}
 mesh.faces.retain(|f|f.len()>=3);
}
pub fn panel_plan()->Vec<PanelPlan>{let mut p=panel("screw","Screw",&["axis","object","angle","steps","render_steps","iterations","screw_offset","use_merge_vertices","merge_threshold","use_smooth_shade"]);
 p.children.push(panel("normals","Normals",&["use_normal_calculate","use_normal_flip"]));vec![p]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=ScrewModifierData::default();assert_eq!(d.steps,16);assert_eq!(d.axis,2);assert!(sv_is_valid(0)&&!sv_is_valid(SV_INVALID));}
 #[test] fn revolve_profile(){let m=Mesh{positions:vec![[1.0,0.0,0.0],[1.0,0.0,1.0]],edges:vec![[0,1]],..Default::default()};
  let mut d=ScrewModifierData::default();d.steps=4;
  let out=modify_mesh(&d,&m,false);assert_eq!(out.faces.len(),4);}}
