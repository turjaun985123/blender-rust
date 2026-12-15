//! Mesh to volume grids. Upstream uses OpenVDB (level-set / fog conversion
//! with narrow-band SDF). Named approximation: dense grid over the mesh bounds
//! expanded by the band width; signed distance by closest-triangle distance
//! with sign from the closest triangle normal (exact for closed meshes near
//! the surface, approximate in deep interior/exterior corners); density grid
//! is the fog conversion `clamp(0.5 - sdf/(2*band)) * density`.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_to_volume.cc";
pub const ORIGINAL_LINES:u32=230;
pub const STATUS:&str="written-partial: OpenVDB narrow-band level-set kernel substituted with dense-grid closest-triangle SDF approximation";

#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<[f32;3]>,pub edges:Vec<[i32;2]>,pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,pub corner_edges:Vec<i32>,pub uvs:Vec<[f32;2]>}
impl Mesh{
 pub fn verts_num(&self)->usize{self.positions.len()}
 pub fn edges_num(&self)->usize{self.edges.len()}
 pub fn faces_num(&self)->usize{self.face_offsets.len().saturating_sub(1)}
 pub fn corners_num(&self)->usize{self.corner_verts.len()}
 pub fn face_range(&self,f:usize)->std::ops::Range<usize>{self.face_offsets[f] as usize..self.face_offsets[f+1] as usize}
 pub fn face_verts(&self,f:usize)->Vec<i32>{self.face_range(f).map(|c|self.corner_verts[c]).collect()}
 /// Build corner_edges by matching each corner pair to an edge (undirected).
 pub fn rebuild_corner_edges(&mut self){
  use std::collections::HashMap;
  let mut m:HashMap<(i32,i32),i32>=HashMap::new();
  for (i,e) in self.edges.iter().enumerate(){m.insert((e[0].min(e[1]),e[0].max(e[1])),i as i32);}
  self.corner_edges=Vec::with_capacity(self.corner_verts.len());
  for f in 0..self.faces_num(){let r=self.face_range(f);let n=r.len();
   for k in 0..n{let a=self.corner_verts[r.start+k];let b=self.corner_verts[r.start+(k+1)%n];
    self.corner_edges.push(*m.get(&(a.min(b),a.max(b))).unwrap_or(&-1));}}
 }
 pub fn bounds(&self)->Option<([f32;3],[f32;3])>{
  if self.positions.is_empty(){return None;}
  let(mut lo,mut hi)=(self.positions[0],self.positions[0]);
  for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}
  Some((lo,hi))}
}
pub fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:[f32;3],s:f32)->[f32;3]{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:[f32;3],b:[f32;3])->[f32;3]{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:[f32;3])->f32{dot(a,a).sqrt()}
pub fn normalize(a:[f32;3])->[f32;3]{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResolutionMode{VoxelSize,VoxelAmount}
#[derive(Clone,Copy,Debug)]
pub struct MeshToVolumeResolution{pub mode:ResolutionMode,pub voxel_size:f32,pub voxel_amount:f32}
/// Voxel size from resolution settings; amount mode divides the largest
/// bounds extent (transformed) by the requested voxel amount.
pub fn volume_compute_voxel_size(bounds:([f32;3],[f32;3]),res:MeshToVolumeResolution,
    exterior_band_width:f32)->f32{
 let _=exterior_band_width;
 match res.mode{
  ResolutionMode::VoxelSize=>res.voxel_size.max(1e-6),
  ResolutionMode::VoxelAmount=>{
   let ext=[bounds.1[0]-bounds.0[0],bounds.1[1]-bounds.0[1],bounds.1[2]-bounds.0[2]];
   let max_ext=ext[0].max(ext[1]).max(ext[2]).max(1e-6);
   (max_ext/res.voxel_amount.max(1.0)).max(1e-6)}}}
#[derive(Clone,Debug)]
pub struct DenseGrid{pub origin:[f32;3],pub voxel_size:f32,pub dims:[usize;3],pub values:Vec<f32>}
impl DenseGrid{
 pub fn index(&self,x:usize,y:usize,z:usize)->usize{(z*self.dims[1]+y)*self.dims[0]+x}
 pub fn sample(&self,p:[f32;3])->f32{
  let c=[((p[0]-self.origin[0])/self.voxel_size).round() as i64,
         ((p[1]-self.origin[1])/self.voxel_size).round() as i64,
         ((p[2]-self.origin[2])/self.voxel_size).round() as i64];
  if c.iter().zip(&self.dims).any(|(&i,&d)|i<0||i as usize>=d){return f32::INFINITY;}
  self.values[self.index(c[0] as usize,c[1] as usize,c[2] as usize)]}
 pub fn active_count(&self,threshold:f32)->usize{self.values.iter().filter(|v|**v<threshold).count()}
}
fn closest_point_triangle(p:[f32;3],a:[f32;3],b:[f32;3],c:[f32;3])->[f32;3]{
 // Ericson, Real-Time Collision Detection, closest point on triangle.
 let (ab,ac,ap)=(sub(b,a),sub(c,a),sub(p,a));
 let (d1,d2)=(dot(ab,ap),dot(ac,ap));
 if d1<=0.0&&d2<=0.0{return a;}
 let bp=sub(p,b);let(d3,d4)=(dot(ab,bp),dot(ac,bp));
 if d3>=0.0&&d4<=d3{return b;}
 let vc=d1*d4-d3*d2;
 if vc<=0.0&&d1>=0.0&&d3<=0.0{return add(a,scale(ab,d1/(d1-d3)));}
 let cp=sub(p,c);let(d5,d6)=(dot(ab,cp),dot(ac,cp));
 if d6>=0.0&&d5<=d6{return c;}
 let vb=d5*d2-d1*d6;
 if vb<=0.0&&d2>=0.0&&d6<=0.0{return add(a,scale(ac,d2/(d2-d6)));}
 let va=d3*d6-d5*d4;
 if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{
  return add(b,scale(sub(c,b),(d4-d3)/((d4-d3)+(d5-d6))));}
 let denom=1.0/(va+vb+vc);
 add(a,add(scale(ab,vb*denom),scale(ac,vc*denom)))}
pub fn triangulate(m:&Mesh)->Vec<[i32;3]>{let mut tris=Vec::new();
 for f in 0..m.faces_num(){let vs=m.face_verts(f);
  for k in 1..vs.len().saturating_sub(1){tris.push([vs[0],vs[k],vs[k+1]]);}}tris}
/// Signed distance: negative inside (behind closest triangle normal).
pub fn signed_distance(m:&Mesh,tris:&[[i32;3]],p:[f32;3])->f32{
 let mut best=f32::INFINITY;let mut sign=1.0f32;
 for t in tris{let(a,b,c)=(m.positions[t[0] as usize],m.positions[t[1] as usize],m.positions[t[2] as usize]);
  let q=closest_point_triangle(p,a,b,c);let d=length(sub(p,q));
  if d<best{best=d;let n=cross(sub(b,a),sub(c,a));
   sign=if dot(sub(p,q),n)>=0.0{1.0}else{-1.0};}}
 sign*best}
fn grid_over(m:&Mesh,voxel_size:f32,band:f32,fill:impl Fn(f32)->f32)->DenseGrid{
 let (lo,hi)=m.bounds().unwrap_or(([0.0;3],[0.0;3]));
 let pad=band+voxel_size;
 let origin=[lo[0]-pad,lo[1]-pad,lo[2]-pad];
 let dims=[0,1,2].map(|i|(((hi[i]+pad-origin[i])/voxel_size).ceil() as usize).max(1));
 let tris=triangulate(m);
 let mut values=vec![0.0f32;dims[0]*dims[1]*dims[2]];
 for z in 0..dims[2]{for y in 0..dims[1]{for x in 0..dims[0]{
  let p=[origin[0]+x as f32*voxel_size,origin[1]+y as f32*voxel_size,origin[2]+z as f32*voxel_size];
  let sdf=signed_distance(m,&tris,p);
  values[(z*dims[1]+y)*dims[0]+x]=fill(sdf);}}}
 DenseGrid{origin,voxel_size,dims,values}}
/// SDF grid clamped to +/- half_band_width (OpenVDB background = +band).
pub fn mesh_to_sdf_grid(m:&Mesh,voxel_size:f32,half_band_width:f32)->DenseGrid{
 grid_over(m,voxel_size,half_band_width,|sdf|sdf.clamp(-half_band_width,half_band_width))}
/// Fog density: full inside, fading across the interior band.
pub fn mesh_to_density_grid(m:&Mesh,voxel_size:f32,interior_band_width:f32,density:f32)->DenseGrid{
 let band=interior_band_width.max(voxel_size);
 grid_over(m,voxel_size,band,|sdf|{
  if sdf<=-band{density}else if sdf>=0.0{0.0}else{density*(1.0+sdf/band)}})}
pub fn fog_volume_grid_add_from_mesh(m:&Mesh,voxel_size:f32,interior_band_width:f32,density:f32)->DenseGrid{
 mesh_to_density_grid(m,voxel_size,interior_band_width,density)}
#[cfg(test)]mod tests{use super::*;
 fn cube()->Mesh{let mut m=Mesh::default();
  m.positions=vec![[-1.0,-1.0,-1.0],[1.0,-1.0,-1.0],[1.0,1.0,-1.0],[-1.0,1.0,-1.0],
   [-1.0,-1.0,1.0],[1.0,-1.0,1.0],[1.0,1.0,1.0],[-1.0,1.0,1.0]];
  m.face_offsets=vec![0,4,8,12,16,20,24];
  m.corner_verts=vec![0,3,2,1, 4,5,6,7, 0,1,5,4, 2,3,7,6, 1,2,6,5, 3,0,4,7];
  m.edges=vec![];m.rebuild_corner_edges();m}
 #[test]fn sdf_and_density(){let m=cube();let tris=triangulate(&m);
  assert!((signed_distance(&m,&tris,[0.0;3])+1.0).abs()<1e-5);
  assert!((signed_distance(&m,&tris,[3.0,0.0,0.0])-2.0).abs()<1e-5);
  let sdf=mesh_to_sdf_grid(&m,0.5,0.5);
  assert!(sdf.sample([0.0;3])<0.0);assert!(sdf.sample([10.0;3])>0.0);
  let dens=mesh_to_density_grid(&m,0.5,0.5,2.0);
  assert!((dens.sample([0.0;3])-2.0).abs()<1e-5);
  let vs=volume_compute_voxel_size(([-1.0;3],[1.0;3]),
   MeshToVolumeResolution{mode:ResolutionMode::VoxelAmount,voxel_size:0.1,voxel_amount:20.0},0.1);
  assert!((vs-0.1).abs()<1e-6);}}
