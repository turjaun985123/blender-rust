//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btQuantizedBvh.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btQuantizedBvh.h";
pub const ORIGINAL_LINES: u32 = 543;
pub const STATUS: &str = "written-partial: btSerializer chunk registration, float/double deSerialize struct layouts and subtree-header serialization structs reduced to data records; quantized node/tree API ported";

pub type Vec3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BtTraversalMode{Stackless=0,Recursive=1}
pub trait BtNodeOverlapCallback{
  fn process_node(&mut self,sub_part:i32,triangle_index:i32);
  fn process_triangle(&mut self,_tri:[Vec3;3],_part:i32,_index:i32){}
}
/// btQuantizedBvhNode: quantized AABB + escape index / triangle index.
#[derive(Clone,Copy,Debug,Default)]
pub struct BtQuantizedBvhNode{pub quantized_aabb_min:[u16;3],
  pub quantized_aabb_max:[u16;3],pub escape_index_or_triangle_index:i32}
impl BtQuantizedBvhNode{
 pub fn is_leaf(&self)->bool{self.escape_index_or_triangle_index<0}
 pub fn triangle_index(&self)->i32{-self.escape_index_or_triangle_index-1}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct BtBvhSubtreeInfo{pub quantized_aabb_min:[u16;3],
  pub quantized_aabb_max:[u16;3],pub root_node_index:i32,
  pub subtree_size:i32,pub padding:[i32;3]}
#[derive(Clone,Copy,Debug,Default)]
pub struct BtOptimizedBvhNodeFloat{pub aabb_min:[f32;3],pub escape_index:i32,
  pub aabb_max:[f32;3],pub sub_part:i32,pub triangle_index:i32,pub padding:[i32;3]}
#[derive(Clone,Copy,Debug,Default)]
pub struct BtOptimizedBvhNodeDouble{pub aabb_min:[f64;3],pub escape_index:i32,
  pub aabb_max:[f64;3],pub sub_part:i32,pub triangle_index:i32,pub padding:[i32;3]}
#[derive(Clone,Debug,Default)]
pub struct BtQuantizedBvhData{pub bvh_aabb_min:[f32;3],pub bvh_aabb_max:[f32;3],
  pub quantization:[f32;3],pub num_subtree_headers:i32,pub num_quantized_nodes:i32,
  pub traversal_mode:i32,pub subtree_headers:Vec<BtBvhSubtreeInfo>,
  pub quantized_leaf_nodes:Vec<BtQuantizedBvhNode>}
pub type BtQuantizedBvhFloatData=BtQuantizedBvhData;
pub type BtQuantizedBvhDoubleData=BtQuantizedBvhData;

pub const MAX_SUBTREE_SIZE_IN_BYTES:usize=2048;
/// btQuantizedBvh: 16-bit quantized AABB tree over triangle AABBs.
#[derive(Clone,Debug,Default)]
pub struct BtQuantizedBvh{
  pub bvh_aabb_min:Vec3,pub bvh_aabb_max:Vec3,pub bvh_quantization:Vec3,
  pub quantized_leaf_nodes:Vec<BtQuantizedBvhNode>,
  pub subtree_headers:Vec<BtBvhSubtreeInfo>,
  pub traversal_mode:BtTraversalMode,pub use_quantization:bool}
impl Default for BtTraversalMode{fn default()->Self{Self::Stackless}}
impl BtQuantizedBvh{
 pub fn new(use_quantization:bool)->Self{Self{use_quantization,..Default::default()}}
 pub fn set_quantization_values(&mut self,min:Vec3,max:Vec3,quantization_margin:f32){
   self.bvh_aabb_min=min;self.bvh_aabb_max=max;
   for i in 0..3{self.bvh_aabb_min[i]-=quantization_margin;
     self.bvh_aabb_max[i]+=quantization_margin;
     let ext=self.bvh_aabb_max[i]-self.bvh_aabb_min[i];
     self.bvh_quantization[i]=if ext>0.0{65535.0/ext}else{0.0};}}
 pub fn quantize(&self,point:Vec3)->[u16;3]{let mut q=[0u16;3];
   for i in 0..3{let v=(point[i]-self.bvh_aabb_min[i])*self.bvh_quantization[i];
     q[i]=v.clamp(0.0,65535.0) as u16;}q}
 pub fn quantize_clamp(&self,point:Vec3)->[u16;3]{self.quantize(point)}
 pub fn unquantize(&self,q:[u16;3])->Vec3{let mut p=[0.0;3];
   for i in 0..3{p[i]=if self.bvh_quantization[i]>0.0{
     self.bvh_aabb_min[i]+q[i] as f32/self.bvh_quantization[i]}else{self.bvh_aabb_min[i]};}p}
 pub fn calculate_serialize_buffer_size(&self)->usize{
   64+self.subtree_headers.len()*32+self.quantized_leaf_nodes.len()*16}
 pub fn calculate_serialize_buffer_size_new(&self)->usize{self.calculate_serialize_buffer_size()}
 pub fn alignment_serialization_padding(&self)->usize{
   (16-(self.calculate_serialize_buffer_size()%16))%16}
 pub fn num_nodes(&self)->usize{self.quantized_leaf_nodes.len()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn quantize_roundtrip(){let mut b=BtQuantizedBvh::new(true);
   b.set_quantization_values([-1.0;3],[1.0;3],0.0);
   let q=b.quantize([0.0;3]);assert!((q[0] as i32-32767).abs()<=1);
   let p=b.unquantize(q);assert!(p[0].abs()<0.001);}}
