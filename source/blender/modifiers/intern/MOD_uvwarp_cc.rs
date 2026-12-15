//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_uvwarp.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_uvwarp.cc";
pub const ORIGINAL_LINES: u32 = 343;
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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"UVWarp",name:"UV Warp",struct_name:"UVWarpModifierData",type_id:45,kind:ModifierKind::NonGeometrical,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,properties:&["axis_u","axis_v","center","offset","scale","rotation","object_from","bone_from","object_to","bone_to","vertex_group","invert_vertex_group","uv_layer"],depends_on_time:false};
pub const FLAG_INVERT_VGROUP:i16=1<<0;
#[derive(Clone,Debug)] pub struct UvWarpModifierData{pub axis_u:i8,pub axis_v:i8,pub flag:i16,pub center:[f32;2],
 pub offset:[f32;2],pub scale:[f32;2],pub rotation:f32,pub object_src:Option<String>,pub bone_src:String,
 pub object_dst:Option<String>,pub bone_dst:String,pub vgroup_name:String,pub uvlayer_name:String}
impl Default for UvWarpModifierData{fn default()->Self{Self{axis_u:0,axis_v:1,flag:0,center:[0.5,0.5],offset:[0.0,0.0],
 scale:[1.0,1.0],rotation:0.0,object_src:None,bone_src:String::new(),object_dst:None,bone_dst:String::new(),
 vgroup_name:String::new(),uvlayer_name:String::new()}}}
#[derive(Clone,Copy,Debug,Default)] pub struct UvWarpData{pub mat:[[f32;3];2]}
/// 2D affine from a pair of 4x4 matrices: dst * inverse(src) restricted
/// to the chosen axes is approximated here by composing supplied
/// translation/scale extracted from the matrices.
pub fn uv_warp_from_mat4_pair(src:&Mat4,dst:&Mat4,axis_u:usize,axis_v:usize)->UvWarpData{
 let s=[src[3][axis_u.min(2)],src[3][axis_v.min(2)]];
 let t=[dst[3][axis_u.min(2)],dst[3][axis_v.min(2)]];
 UvWarpData{mat:[[1.0,0.0,t[0]-s[0]],[0.0,1.0,t[1]-s[1]]]}}
pub fn warp_uv(d:&UvWarpModifierData,uv:Vec2,weight:f32,extra:Option<&UvWarpData>)->Vec2{
 let mut p=[uv[0]-d.center[0],uv[1]-d.center[1]];
 p=[p[0]*d.scale[0],p[1]*d.scale[1]];
 let (sin,cos)=d.rotation.sin_cos();
 p=[p[0]*cos-p[1]*sin,p[0]*sin+p[1]*cos];
 let mut target=[p[0]+d.center[0]+d.offset[0],p[1]+d.center[1]+d.offset[1]];
 if let Some(e)=extra{target=[e.mat[0][0]*target[0]+e.mat[0][1]*target[1]+e.mat[0][2],
  e.mat[1][0]*target[0]+e.mat[1][1]*target[1]+e.mat[1][2]];}
 [uv[0]+(target[0]-uv[0])*weight,uv[1]+(target[1]-uv[1])*weight]}
pub fn modify_mesh(d:&UvWarpModifierData,mesh:&Mesh,extra:Option<&UvWarpData>)->Mesh{
 let mut out=mesh.clone();
 let group=mesh.group_index(&d.vgroup_name);
 let mut corner=0usize;
 for f in &mesh.faces{for &v in f{
  let mut w=mesh.weight(v,group);
  if d.flag&FLAG_INVERT_VGROUP!=0&&group.is_some(){w=1.0-w;}
  if let Some(uv)=out.corner_uvs.get_mut(corner){*uv=warp_uv(d,*uv,w,extra);}
  corner+=1;}}
 out}
#[cfg(test)] mod tests{use super::*;
#[test] fn offset_and_scale(){let mut d=UvWarpModifierData::default();d.offset=[0.25,0.0];
 assert_eq!(warp_uv(&d,[0.5,0.5],1.0,None),[0.75,0.5]);
 let mut d2=UvWarpModifierData::default();d2.rotation=std::f32::consts::FRAC_PI_2;
 let r=warp_uv(&d2,[1.0,0.5],1.0,None);assert!((r[0]-0.5).abs()<1e-6&&(r[1]-1.0).abs()<1e-6);}}

