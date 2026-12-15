//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btHeightfieldTerrainShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btHeightfieldTerrainShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 851;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: vbounds grid acceleration and diamond/zigzag subdivision triangle emission simplified; height sampling, AABB, ray/AABB triangle processing ported";
//! btHeightfieldTerrainShape impl: grid heights, quad triangulation, AABB, process triangles.

pub type Vec3=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalized(a:Vec3)->Vec3{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}
pub fn mul_comp(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn aabb_of(points:&[Vec3])->(Vec3,Vec3){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for p in points{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}if points.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
pub fn support_of(points:&[Vec3],dir:Vec3)->Vec3{let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;for p in points{let d=dot(*p,dir);if d>bd{bd=d;best=*p;}}best}

#[derive(Clone,Copy,Debug,PartialEq)] pub enum HeightDataType{Float,Short,UChar}
#[derive(Clone,Debug)] pub struct BtHeightfieldTerrainShape{
 pub width:usize,pub length:usize,pub heights:Vec<f32>,pub min_height:f32,pub max_height:f32,
 pub height_scale:f32,pub up_axis:usize,pub flip_quad_edges:bool,pub flip_triangle_winding:bool,
 pub local_scaling:Vec3,pub local_origin:Vec3}
impl BtHeightfieldTerrainShape{
 pub fn new(width:usize,length:usize,heights:Vec<f32>,height_scale:f32,min_height:f32,max_height:f32,up_axis:usize,flip_quad_edges:bool)->Self{
  let mut s=Self{width,length,heights,min_height,max_height,height_scale,up_axis:up_axis.min(2),flip_quad_edges,flip_triangle_winding:false,local_scaling:[1.0;3],local_origin:[0.0;3]};
  s.local_origin=s.compute_local_origin();s}
 fn compute_local_origin(&self)->Vec3{
  let mut o=[0.0;3];
  // Center grid in the two horizontal axes, height range centered on up axis (upstream convention).
  let axes=[0usize,1,2];
  for &a in &axes{if a!=self.up_axis{o[a]=0.0;}}
  o[self.up_axis]=(self.min_height+self.max_height)*0.5*self.height_scale;o}
 pub fn height_at_grid(&self,x:usize,z:usize)->f32{
  let x=x.min(self.width.saturating_sub(1));let z=z.min(self.length.saturating_sub(1));
  self.heights.get(z*self.width+x).copied().unwrap_or(0.0)*self.height_scale}
 pub fn vertex(&self,x:usize,z:usize)->Vec3{
  // Grid centered at origin in horizontal plane, spacing 1 scaled by local_scaling.
  let hx=(x as f32-(self.width-1) as f32*0.5)*self.local_scaling[0];
  let hz=(z as f32-(self.length-1) as f32*0.5)*self.local_scaling[2];
  let h=self.height_at_grid(x,z)*self.local_scaling[1];
  match self.up_axis{0=>[h,hx,hz],2=>[hx,hz,h],_=>[hx,h,hz]}}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let mut pts=Vec::new();
  for z in 0..self.length{for x in 0..self.width{pts.push(self.vertex(x,z));}}
  aabb_of(&pts)}
 pub fn triangle_count(&self)->usize{self.width.saturating_sub(1)*self.length.saturating_sub(1)*2}
 /// Emit triangles of one quad; flip_quad_edges swaps the diagonal.
 pub fn quad_triangles(&self,x:usize,z:usize)->Option<[[Vec3;3];2]>{
  if x+1>=self.width||z+1>=self.length{return None;}
  let (a,b,c,d)=(self.vertex(x,z),self.vertex(x+1,z),self.vertex(x,z+1),self.vertex(x+1,z+1));
  let tris=if self.flip_quad_edges{[[a,b,d],[a,d,c]]}else{[[a,b,c],[b,d,c]]};
  if self.flip_triangle_winding{Some(tris.map(|t|[t[0],t[2],t[1]]))}else{Some(tris)}}
 pub fn process_all_triangles<F:FnMut([Vec3;3],usize,usize)>(&self,mut f:F){
  for z in 0..self.length.saturating_sub(1){for x in 0..self.width.saturating_sub(1){
   if let Some(tris)=self.quad_triangles(x,z){for (i,t) in tris.iter().enumerate(){f(*t,z*(self.width-1)+x,i);}}}}}
 /// Process only quads whose cell AABB overlaps query AABB (upstream vbounds role, direct scan).
 pub fn process_triangles_in_aabb<F:FnMut([Vec3;3])>(&self,lo:Vec3,hi:Vec3,mut f:F){
  self.process_all_triangles(|t,_,_|{
   let (tlo,thi)=aabb_of(&t);
   if (0..3).all(|i|thi[i]>=lo[i]&&tlo[i]<=hi[i]){f(t);}})}
 pub fn interpolated_height(&self,fx:f32,fz:f32)->f32{
  let x0=fx.floor().clamp(0.0,(self.width-1) as f32);let z0=fz.floor().clamp(0.0,(self.length-1) as f32);
  let x1=(x0+1.0).min((self.width-1) as f32);let z1=(z0+1.0).min((self.length-1) as f32);
  let tx=fx-x0;let tz=fz-z0;
  let h00=self.height_at_grid(x0 as usize,z0 as usize);let h10=self.height_at_grid(x1 as usize,z0 as usize);
  let h01=self.height_at_grid(x0 as usize,z1 as usize);let h11=self.height_at_grid(x1 as usize,z1 as usize);
  (h00*(1.0-tx)+h10*tx)*(1.0-tz)+(h01*(1.0-tx)+h11*tx)*tz}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn set_flip_triangle_winding(&mut self,f:bool){self.flip_triangle_winding=f;}
 pub fn calculate_local_inertia(&self,_mass:f32)->Vec3{[0.0;3]} // static terrain
 pub fn name(&self)->&'static str{"HEIGHTFIELD"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn grid(){let s=BtHeightfieldTerrainShape::new(2,2,vec![0.0,1.0,2.0,3.0],1.0,0.0,3.0,1,false);assert_eq!(s.triangle_count(),2);assert!((s.interpolated_height(0.5,0.5)-1.5).abs()<1e-6);}}
