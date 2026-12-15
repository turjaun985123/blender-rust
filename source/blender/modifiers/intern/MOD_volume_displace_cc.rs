//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_volume_displace.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_volume_displace.cc";
pub const ORIGINAL_LINES: u32 = 349;
pub const STATUS: &str = "written-partial: OpenVDB grid storage/iteration substituted with dense voxel grid";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Volume Displace",name:"Volume Displace",struct_name:"VolumeDisplaceModifierData",type_id:59,kind:ModifierKind::NonGeometrical,flags:0,properties:&["texture","texture_map_object","texture_map_mode","strength","texture_mid_level","texture_sample_radius"],depends_on_time:true};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TextureMapMode{Local=0,Global=1,Object=2}
#[derive(Clone,Debug)] pub struct VolumeDisplaceModifierData{pub texture:Option<String>,pub texture_map_object:Option<String>,
 pub texture_map_mode:TextureMapMode,pub strength:f32,pub texture_mid_level:[f32;3],pub texture_sample_radius:f32}
impl Default for VolumeDisplaceModifierData{fn default()->Self{Self{texture:None,texture_map_object:None,
 texture_map_mode:TextureMapMode::Local,strength:0.0,texture_mid_level:[0.0;3],texture_sample_radius:0.0}}}
#[derive(Clone,Debug,Default)] pub struct VoxelGrid{pub dims:[usize;3],pub voxel_size:f32,pub origin:Vec3,pub values:Vec<f32>}
impl VoxelGrid{pub fn index(&self,x:usize,y:usize,z:usize)->usize{(z*self.dims[1]+y)*self.dims[0]+x}
 pub fn sample(&self,p:Vec3)->f32{
  let c=[((p[0]-self.origin[0])/self.voxel_size).round() as i32,
         ((p[1]-self.origin[1])/self.voxel_size).round() as i32,
         ((p[2]-self.origin[2])/self.voxel_size).round() as i32];
  if c.iter().enumerate().any(|(i,&v)|v<0||v as usize>=self.dims[i]){return 0.0;}
  self.values.get(self.index(c[0] as usize,c[1] as usize,c[2] as usize)).copied().unwrap_or(0.0)}}
pub fn get_max_voxel_side_length(grid:&VoxelGrid)->f32{grid.voxel_size}
/// Displace density sampling positions by (texture-mid)*strength and
/// resample; texture supplied as a callback over mapped coordinates.
pub fn displace_volume<F:Fn(Vec3)->[f32;3]>(d:&VolumeDisplaceModifierData,grid:&VoxelGrid,texture:F,map:Option<&Mat4>)->VoxelGrid{
 let mut out=grid.clone();
 if d.strength==0.0||d.texture.is_none(){return out;}
 for z in 0..grid.dims[2]{for y in 0..grid.dims[1]{for x in 0..grid.dims[0]{
  let p=[grid.origin[0]+x as f32*grid.voxel_size,grid.origin[1]+y as f32*grid.voxel_size,grid.origin[2]+z as f32*grid.voxel_size];
  let mapped=match (d.texture_map_mode,map){(TextureMapMode::Local,_)|(_,None)=>p,(_,Some(m))=>mat_point(m,p)};
  let tex=texture(mapped);
  let offset=[(tex[0]-d.texture_mid_level[0])*d.strength,(tex[1]-d.texture_mid_level[1])*d.strength,(tex[2]-d.texture_mid_level[2])*d.strength];
  let idx=grid.index(x,y,z);
  out.values[idx]=grid.sample(vsub(p,offset));}}}
 out}
#[cfg(test)] mod tests{use super::*;
#[test] fn zero_strength_identity(){let g=VoxelGrid{dims:[2,1,1],voxel_size:1.0,origin:[0.;3],values:vec![1.0,0.0]};
 let d=VolumeDisplaceModifierData::default();
 assert_eq!(displace_volume(&d,&g,|_| [1.,0.,0.],None).values,vec![1.0,0.0]);}
#[test] fn shift_moves_density(){let g=VoxelGrid{dims:[3,1,1],voxel_size:1.0,origin:[0.;3],values:vec![1.0,0.0,0.0]};
 let mut d=VolumeDisplaceModifierData::default();d.texture=Some("t".into());d.strength=1.0;
 let o=displace_volume(&d,&g,|_| [1.,0.,0.],None);assert_eq!(o.values,vec![0.0,1.0,0.0]);}}

