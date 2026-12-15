//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btOptimizedBvh.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btOptimizedBvh.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btOptimizedBvh declaration: quantized/unquantized nodes, traversal callbacks.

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

#[derive(Clone,Copy,Debug,Default)] pub struct BtQuantizedBvhNode{
 pub quantized_aabb_min:[u16;3],pub quantized_aabb_max:[u16;3],pub escape_index_or_triangle_index:i32}
#[derive(Clone,Copy,Debug,Default)] pub struct BtBvhNode{pub aabb_min:Vec3,pub aabb_max:Vec3,pub escape_index_or_triangle_index:i32}
#[derive(Clone,Debug)] pub struct BtOptimizedBvh{
 pub leaf_nodes:Vec<BtBvhNode>,pub contiguous_nodes:Vec<BtBvhNode>,
 pub quantized_leaf_nodes:Vec<BtQuantizedBvhNode>,pub quantized_contiguous_nodes:Vec<BtQuantizedBvhNode>,
 pub bvh_aabb_min:Vec3,pub bvh_aabb_max:Vec3,pub quantization:Vec3,pub use_quantization:bool}
impl BtOptimizedBvh{
 pub fn new(use_quantization:bool)->Self{Self{leaf_nodes:Vec::new(),contiguous_nodes:Vec::new(),quantized_leaf_nodes:Vec::new(),quantized_contiguous_nodes:Vec::new(),bvh_aabb_min:[0.0;3],bvh_aabb_max:[0.0;3],quantization:[0.0;3],use_quantization}}
 pub fn set_quantization_values(&mut self,lo:Vec3,hi:Vec3){
  self.bvh_aabb_min=lo;self.bvh_aabb_max=hi;
  for i in 0..3{self.quantization[i]=65535.0/(hi[i]-lo[i]).max(1e-9);}}
 pub fn quantize(&self,p:Vec3)->[u16;3]{
  let mut out=[0u16;3];
  for i in 0..3{out[i]=(((p[i]-self.bvh_aabb_min[i])*self.quantization[i]).clamp(0.0,65535.0)) as u16;}out}
 pub fn unquantize(&self,q:[u16;3])->Vec3{
  [self.bvh_aabb_min[0]+q[0] as f32/self.quantization[0].max(1e-9),
   self.bvh_aabb_min[1]+q[1] as f32/self.quantization[1].max(1e-9),
   self.bvh_aabb_min[2]+q[2] as f32/self.quantization[2].max(1e-9)]}
 pub fn is_quantized(&self)->bool{self.use_quantization}
 pub fn num_contiguous_nodes(&self)->usize{if self.use_quantization{self.quantized_contiguous_nodes.len()}else{self.contiguous_nodes.len()}}
}
pub trait NodeOverlapCallback{fn process_node(&mut self,sub_part:i32,triangle_index:i32);}
#[cfg(test)] mod tests{use super::*;#[test] fn quant_roundtrip(){let mut b=BtOptimizedBvh::new(true);b.set_quantization_values([0.0;3],[10.0;3]);let q=b.quantize([5.0;3]);assert!((b.unquantize(q)[0]-5.0).abs()<0.01);}}
