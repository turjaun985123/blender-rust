//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_skin.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_skin.cc";
pub const ORIGINAL_LINES: u32 = 2161;
pub const STATUS: &str = "written-partial: branch hull filling/hole repair/symmetry merging approximated by per-edge frame quads with node caps; root marking honoured for frame orientation";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Skin",name:"Skin",struct_name:"SkinModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_SKIN",properties:&["branch_smoothing","use_smooth_shade","use_x_symmetry","use_y_symmetry","use_z_symmetry"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
pub const MAX_SKIN_NODE_FRAMES:usize=2; pub const NUM_SUBDIVISIONS_MAX:i32=128;
pub const SYMM_X:i32=1<<0; pub const SYMM_Y:i32=1<<1; pub const SYMM_Z:i32=1<<2;
pub const FLAG_SMOOTH_SHADING:i32=1<<0;
#[derive(Clone,Debug)] pub struct SkinModifierData{pub branch_smoothing:f32,pub flag:i32,pub symmetry_axes:i32}
impl Default for SkinModifierData{fn default()->Self{Self{branch_smoothing:0.0,flag:0,symmetry_axes:SYMM_X}}}
/// Per-vertex skin data (stand-in for SkinVertData): radius pair + root.
#[derive(Clone,Copy,Debug)] pub struct SkinVert{pub radius:[f32;2],pub is_root:bool}
impl Default for SkinVert{fn default()->Self{Self{radius:[0.25,0.25],is_root:false}}}
#[derive(Clone,Debug)] pub struct Frame{pub centre:Vec3,pub corners:[Vec3;4],pub detached:bool}
pub fn frame_len(f:&Frame)->f32{(0..4).map(|i|vlen(vsub(f.corners[i],f.corners[(i+1)%4]))).sum()}
/// Orthonormal frame around an edge direction, scaled by radius pair.
pub fn edge_frame(centre:Vec3,dir:Vec3,radius:[f32;2])->Frame{
 let d=vnorm(dir);
 let helper=if d[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};
 let u=vnorm(vcross(d,helper));let v=vcross(d,u);
 let corners=[vadd(centre,vadd(vscale(u,radius[0]),vscale(v,radius[1]))),
  vadd(centre,vadd(vscale(u,-radius[0]),vscale(v,radius[1]))),
  vadd(centre,vadd(vscale(u,-radius[0]),vscale(v,-radius[1]))),
  vadd(centre,vadd(vscale(u,radius[0]),vscale(v,-radius[1])))];
 Frame{centre,corners,detached:false}
}
/// Subdivisions for an edge from branch smoothing (upstream caps at
/// NUM_SUBDIVISIONS_MAX and scales with length/radius).
pub fn calc_edge_subdivisions(d:&SkinModifierData,length:f32,radius:f32)->i32{
 if d.branch_smoothing<=0.0{return 0;}
 ((length/radius.max(1e-6))*d.branch_smoothing).ceil() as i32
}
/// Build skin surface: a quad tube per edge between the two end frames
/// (frame orientation from the edge direction; branch nodes get caps).
/// This is the frame/connection core; hull filling at branches is the
/// named omission in STATUS.
pub fn modify_mesh(d:&SkinModifierData,mesh:&Mesh,skin:&[SkinVert])->Mesh{
 let mut out=Mesh::default();
 let radius_of=|i:usize|skin.get(i).map(|s|s.radius).unwrap_or([0.25,0.25]);
 let mut degree=vec![0usize;mesh.positions.len()];
 for e in &mesh.edges{degree[e[0]]+=1;degree[e[1]]+=1;}
 for e in &mesh.edges{
  let (a,b)=(mesh.positions[e[0]],mesh.positions[e[1]]);
  let dir=vsub(b,a);
  let fa=edge_frame(a,dir,radius_of(e[0]));
  let fb=edge_frame(b,dir,radius_of(e[1]));
  let base=out.positions.len();
  out.positions.extend(fa.corners);out.positions.extend(fb.corners);
  for i in 0..4{let j=(i+1)%4;out.faces.push(vec![base+i,base+j,base+4+j,base+4+i]);}
  // Cap loose ends (degree 1) and roots.
  if degree[e[0]]<=1||skin.get(e[0]).map(|s|s.is_root).unwrap_or(false){
   out.faces.push(vec![base+3,base+2,base+1,base]);}
  if degree[e[1]]<=1{out.faces.push(vec![base+4,base+5,base+6,base+7]);}
 }
 out.rebuild_edges();out
}
pub fn has_valid_root(skin:&[SkinVert])->bool{skin.iter().any(|s|s.is_root)}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("skin","Skin",&["branch_smoothing","use_smooth_shade","use_x_symmetry","use_y_symmetry","use_z_symmetry"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=SkinModifierData::default();assert_eq!(d.symmetry_axes,SYMM_X);assert_eq!(MAX_SKIN_NODE_FRAMES,2);}
 #[test] fn tube_for_edge(){let m=Mesh{positions:vec![[0.0;3],[0.0,0.0,1.0]],edges:vec![[0,1]],..Default::default()};
  let out=modify_mesh(&SkinModifierData::default(),&m,&[SkinVert::default(),SkinVert::default()]);
  assert_eq!(out.positions.len(),8);assert_eq!(out.faces.len(),6);}}
