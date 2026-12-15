//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_surface_cc.rs` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_surface_cc.rs";
pub const ORIGINAL_LINES: u32 = 217;
pub const STATUS: &str = "written-partial: BVH tree construction for collision queries omitted; velocity cache ported";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Surface",name:"Surface",struct_name:"SurfaceModifierData",type_id:30,kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_NO_USER_ADD,properties:&[],depends_on_time:true};
#[derive(Clone,Debug,Default)] pub struct SurfaceModifierData{pub runtime:SurfaceRuntime}
#[derive(Clone,Debug,Default)] pub struct SurfaceRuntime{pub mesh:Option<Mesh>,pub vert_positions_prev:Vec<Vec3>,pub vert_velocities:Vec<Vec3>,pub verts_num:usize,pub cfra_prev:i32,pub has_face_bvh:bool,pub has_edge_bvh:bool}
impl SurfaceModifierData{
 pub fn free_data(&mut self){self.runtime=SurfaceRuntime::default();}
 pub fn copy_data(&self)->Self{Self{runtime:SurfaceRuntime::default()}}
 pub fn blend_read(&mut self){self.runtime=SurfaceRuntime::default();}
 pub fn depends_on_time(&self)->bool{true}
 /// Cache world-space positions and per-frame velocities for the
 /// particle/fluid collision solver; positions themselves are unchanged.
 pub fn deform_verts(&mut self,mesh:&Mesh,positions:&[Vec3],object_to_world:&Mat4,cfra:i32,has_physics:bool){
  self.runtime.has_face_bvh=false;self.runtime.has_edge_bvh=false;
  if !has_physics{return;}
  let mut cached=mesh.clone();cached.positions=positions.to_vec();
  let n=positions.len();
  let init=n!=self.runtime.verts_num||self.runtime.vert_positions_prev.len()!=n||cfra!=self.runtime.cfra_prev+1;
  if init{self.runtime.vert_positions_prev=vec![[0.0;3];n];self.runtime.vert_velocities=vec![[0.0;3];n];self.runtime.verts_num=n;}
  for i in 0..n{let world=mat_point(object_to_world,positions[i]);
   cached.positions[i]=world;
   self.runtime.vert_velocities[i]=if init{[0.0;3]}else{vsub(world,self.runtime.vert_positions_prev[i])};
   self.runtime.vert_positions_prev[i]=world;}
  self.runtime.cfra_prev=cfra;
  self.runtime.has_face_bvh=!cached.faces.is_empty();
  self.runtime.has_edge_bvh=!self.runtime.has_face_bvh&&!cached.edges.is_empty();
  self.runtime.mesh=Some(cached);}}
#[cfg(test)] mod tests{use super::*;
#[test] fn velocity_second_frame(){let m=Mesh{positions:vec![[0.,0.,0.]],faces:vec![vec![0,0,0]],..Default::default()};
 let mut d=SurfaceModifierData::default();
 d.deform_verts(&m,&[[0.,0.,0.]],&IDENTITY,1,true);assert_eq!(d.runtime.vert_velocities[0],[0.,0.,0.]);
 d.deform_verts(&m,&[[1.,0.,0.]],&IDENTITY,2,true);assert_eq!(d.runtime.vert_velocities[0],[1.,0.,0.]);
 // Frame jump reinitialises.
 d.deform_verts(&m,&[[5.,0.,0.]],&IDENTITY,9,true);assert_eq!(d.runtime.vert_velocities[0],[0.,0.,0.]);}}

