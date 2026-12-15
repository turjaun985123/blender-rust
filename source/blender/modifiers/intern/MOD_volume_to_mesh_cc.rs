//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_volume_to_mesh.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_volume_to_mesh.cc";
pub const ORIGINAL_LINES: u32 = 227;
pub const STATUS: &str = "written-partial: OpenVDB meshing/adaptivity substituted with marching tetrahedra on a dense grid";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Volume to Mesh",name:"Volume to Mesh",struct_name:"VolumeToMeshModifierData",type_id:60,kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH,properties:&["object","threshold","adaptivity","use_smooth_shade","resolution_mode","voxel_size","voxel_amount","grid_name"],depends_on_time:false};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ResolutionMode{Grid=0,VoxelAmount=1,VoxelSize=2}
pub const FLAG_USE_SMOOTH_SHADE:u32=1<<0;
#[derive(Clone,Debug)] pub struct VolumeToMeshModifierData{pub object:Option<String>,pub threshold:f32,pub adaptivity:f32,
 pub flag:u32,pub resolution_mode:ResolutionMode,pub voxel_size:f32,pub voxel_amount:i32,pub grid_name:String}
impl Default for VolumeToMeshModifierData{fn default()->Self{Self{object:None,threshold:0.0,adaptivity:0.0,flag:0,
 resolution_mode:ResolutionMode::Grid,voxel_size:0.0,voxel_amount:0,grid_name:String::new()}}}
#[derive(Clone,Debug,Default)] pub struct VoxelGrid{pub dims:[usize;3],pub voxel_size:f32,pub origin:Vec3,pub values:Vec<f32>}
impl VoxelGrid{fn at(&self,x:usize,y:usize,z:usize)->f32{self.values.get((z*self.dims[1]+y)*self.dims[0]+x).copied().unwrap_or(0.0)}
 fn point(&self,x:usize,y:usize,z:usize)->Vec3{[self.origin[0]+x as f32*self.voxel_size,self.origin[1]+y as f32*self.voxel_size,self.origin[2]+z as f32*self.voxel_size]}}
pub fn create_empty_mesh()->Mesh{Mesh::default()}
fn interp(a:Vec3,va:f32,b:Vec3,vb:f32,threshold:f32)->Vec3{
 let t=if (vb-va).abs()>1e-12{((threshold-va)/(vb-va)).clamp(0.0,1.0)}else{0.5};vlerp(a,b,t)}
/// Marching tetrahedra over each voxel (6 tets), threshold iso-surface.
pub fn modify_mesh(d:&VolumeToMeshModifierData,grid:Option<&VoxelGrid>)->Mesh{
 let grid=match grid{Some(g) if g.dims.iter().all(|&n|n>=2)=>g,_=>return create_empty_mesh()};
 let mut out=Mesh::default();
 let corners:[[usize;3];8]=[[0,0,0],[1,0,0],[1,1,0],[0,1,0],[0,0,1],[1,0,1],[1,1,1],[0,1,1]];
 let tets:[[usize;4];6]=[[0,1,2,6],[0,2,3,6],[0,3,7,6],[0,7,4,6],[0,4,5,6],[0,5,1,6]];
 for z in 0..grid.dims[2]-1{for y in 0..grid.dims[1]-1{for x in 0..grid.dims[0]-1{
  let pts:Vec<Vec3>=corners.iter().map(|c|grid.point(x+c[0],y+c[1],z+c[2])).collect();
  let vals:Vec<f32>=corners.iter().map(|c|grid.at(x+c[0],y+c[1],z+c[2])).collect();
  for tet in tets{
   let inside:Vec<usize>=tet.iter().copied().filter(|&i|vals[i]>=d.threshold).collect();
   let outside:Vec<usize>=tet.iter().copied().filter(|&i|vals[i]<d.threshold).collect();
   if inside.is_empty()||outside.is_empty(){continue;}
   let mut poly:Vec<Vec3>=Vec::new();
   for &i in &inside{for &o in &outside{poly.push(interp(pts[i],vals[i],pts[o],vals[o],d.threshold));}}
   // Fan the intersection polygon (3 or 4 points) around its centroid order.
   if poly.len()>=3{
    let base=out.positions.len();
    for p in &poly{out.positions.push(*p);}
    for t in 1..poly.len()-1{out.faces.push(vec![base,base+t,base+t+1]);}}
  }}}}
 if d.flag&FLAG_USE_SMOOTH_SHADE!=0{out.corner_normals=out.vertex_normals();}
 out.rebuild_edges();out}
#[cfg(test)] mod tests{use super::*;
#[test] fn empty_without_grid(){assert!(modify_mesh(&VolumeToMeshModifierData::default(),None).faces.is_empty());}
#[test] fn iso_surface_exists(){let mut values=vec![0.0f32;27];values[13]=1.0;
 let g=VoxelGrid{dims:[3,3,3],voxel_size:1.0,origin:[0.;3],values};
 let mut d=VolumeToMeshModifierData::default();d.threshold=0.5;
 assert!(!modify_mesh(&d,Some(&g)).faces.is_empty());}}

