//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btQuantizedBvh.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btQuantizedBvh.cpp";
pub const ORIGINAL_LINES: u32 = 1341;
pub const STATUS: &str = "written-partial: cache-friendly stackless walk variant, box-cast walk, subtree header update pass and binary serialize/deSerializeInPlace byte layout not ported; build/sort/split, quantization, AABB+ray walks ported";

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

#[derive(Clone,Copy,Debug)]
pub struct LeafAabb{pub mins:Vec3,pub maxs:Vec3,pub triangle_index:i32}
/// btQuantizedBvh implementation: recursive median-split build into a
/// stackless node array (escape index = subtree size for internal nodes).
#[derive(Clone,Debug,Default)]
pub struct BtQuantizedBvhImpl{
  pub bvh_aabb_min:Vec3,pub bvh_aabb_max:Vec3,pub bvh_quantization:Vec3,
  pub nodes:Vec<BtQuantizedBvhNode>,pub subtree_headers:Vec<BtBvhSubtreeInfo>,
  pub traversal_mode:BtTraversalMode}
impl Default for BtTraversalMode{fn default()->Self{Self::Stackless}}
impl BtQuantizedBvhImpl{
 pub fn new()->Self{Self::default()}
 pub fn set_quantization_values(&mut self,min:Vec3,max:Vec3,margin:f32){
   for i in 0..3{self.bvh_aabb_min[i]=min[i]-margin;
     self.bvh_aabb_max[i]=max[i]+margin;
     let ext=self.bvh_aabb_max[i]-self.bvh_aabb_min[i];
     self.bvh_quantization[i]=if ext>0.0{65535.0/ext}else{0.0};}}
 fn quantize(&self,p:Vec3,round_up:bool)->[u16;3]{let mut q=[0u16;3];
   for i in 0..3{let mut v=(p[i]-self.bvh_aabb_min[i])*self.bvh_quantization[i];
     if round_up{v+=1.0;}q[i]=v.clamp(0.0,65535.0) as u16;}q}
 pub fn calc_splitting_axis(mins:Vec3,maxs:Vec3)->usize{
   let e=[maxs[0]-mins[0],maxs[1]-mins[1],maxs[2]-mins[2]];
   if e[0]>=e[1]&&e[0]>=e[2]{0}else if e[1]>=e[2]{1}else{2}}
 /// sortAndCalcSplittingIndex: sort leaves along axis, return median.
 pub fn sort_and_calc_splitting_index(leaves:&mut [LeafAabb],axis:usize)->usize{
   leaves.sort_by(|a,b|{
     let ca=(a.mins[axis]+a.maxs[axis])*0.5;let cb=(b.mins[axis]+b.maxs[axis])*0.5;
     ca.partial_cmp(&cb).unwrap_or(std::cmp::Ordering::Equal)});
   leaves.len()/2}
 fn build_internal(&mut self,leaves:&mut [LeafAabb])->usize{
   let mut mins=[f32::MAX;3];let mut maxs=[f32::MIN;3];
   for l in leaves.iter(){for i in 0..3{
     mins[i]=mins[i].min(l.mins[i]);maxs[i]=maxs[i].max(l.maxs[i]);}}
   let node=BtQuantizedBvhNode{
     quantized_aabb_min:self.quantize(mins,false),
     quantized_aabb_max:self.quantize(maxs,true),
     escape_index_or_triangle_index:0};
   let idx=self.nodes.len();self.nodes.push(node);
   if leaves.len()==1{
     self.nodes[idx].escape_index_or_triangle_index=-leaves[0].triangle_index-1;
   }else{
     let axis=Self::calc_splitting_axis(mins,maxs);
     let split=Self::sort_and_calc_splitting_index(leaves,axis).max(1).min(leaves.len()-1);
     let (left,right)=leaves.split_at_mut(split);
     // SAFETY-free reborrow dance: process sequentially via raw split copy
     let mut left_vec:Vec<LeafAabb>=left.to_vec();
     let mut right_vec:Vec<LeafAabb>=right.to_vec();
     self.build_internal(&mut left_vec);
     self.build_internal(&mut right_vec);
     let escape=(self.nodes.len()-idx) as i32;
     self.nodes[idx].escape_index_or_triangle_index=escape;}
   idx}
 pub fn build_tree(&mut self,mut leaves:Vec<LeafAabb>){
   self.nodes.clear();
   if leaves.is_empty(){return;}
   let mut mins=[f32::MAX;3];let mut maxs=[f32::MIN;3];
   for l in &leaves{for i in 0..3{
     mins[i]=mins[i].min(l.mins[i]);maxs[i]=maxs[i].max(l.maxs[i]);}}
   self.set_quantization_values(mins,maxs,0.001);
   self.build_internal(&mut leaves);
   self.update_subtree_headers();}
 pub fn update_subtree_headers(&mut self){
   self.subtree_headers.clear();
   if !self.nodes.is_empty(){
     let root=self.nodes[0];
     self.subtree_headers.push(BtBvhSubtreeInfo{
       quantized_aabb_min:root.quantized_aabb_min,
       quantized_aabb_max:root.quantized_aabb_max,
       root_node_index:0,subtree_size:self.nodes.len() as i32,padding:[0;3]});}}
 fn node_aabb(&self,n:&BtQuantizedBvhNode)->(Vec3,Vec3){
   let mut mn=[0.0;3];let mut mx=[0.0;3];
   for i in 0..3{let inv=if self.bvh_quantization[i]>0.0{1.0/self.bvh_quantization[i]}else{0.0};
     mn[i]=self.bvh_aabb_min[i]+n.quantized_aabb_min[i] as f32*inv;
     mx[i]=self.bvh_aabb_min[i]+n.quantized_aabb_max[i] as f32*inv;}
   (mn,mx)}
 /// walkStacklessTree against query AABB (quantized comparison).
 pub fn report_aabb_overlapping_nodex(&self,query_min:Vec3,query_max:Vec3,
     cb:&mut dyn BtNodeOverlapCallback){
   let qmin=self.quantize(query_min,false);let qmax=self.quantize(query_max,true);
   let mut i=0usize;
   while i<self.nodes.len(){let n=self.nodes[i];
     let overlap=(0..3).all(|k|n.quantized_aabb_min[k]<=qmax[k]&&n.quantized_aabb_max[k]>=qmin[k]);
     if !overlap{
       if n.is_leaf(){i+=1;}else{i+=n.escape_index_or_triangle_index as usize;}
       continue;}
     if n.is_leaf(){cb.process_node(0,n.triangle_index());i+=1;}else{i+=1;}}}
 pub fn walk_recursive_quantized_tree_against_query_aabb(&self,
     query_min:Vec3,query_max:Vec3,cb:&mut dyn BtNodeOverlapCallback){
   self.report_aabb_overlapping_nodex(query_min,query_max,cb);}
 /// walkStacklessTreeAgainstRay with slab test on dequantized bounds.
 pub fn report_ray_overlapping_nodex(&self,from:Vec3,to:Vec3,
     cb:&mut dyn BtNodeOverlapCallback){
   let d=[to[0]-from[0],to[1]-from[1],to[2]-from[2]];
   let mut i=0usize;
   while i<self.nodes.len(){let n=self.nodes[i];
     let (mn,mx)=self.node_aabb(&n);
     let (mut tmin,mut tmax)=(0.0f32,1.0f32);let mut hit=true;
     for k in 0..3{if d[k].abs()<1e-12{
         if from[k]<mn[k]||from[k]>mx[k]{hit=false;break;}}
       else{let inv=1.0/d[k];
         let mut t0=(mn[k]-from[k])*inv;let mut t1=(mx[k]-from[k])*inv;
         if t0>t1{std::mem::swap(&mut t0,&mut t1);}
         tmin=tmin.max(t0);tmax=tmax.min(t1);
         if tmin>tmax{hit=false;break;}}}
     if !hit{
       if n.is_leaf(){i+=1;}else{i+=n.escape_index_or_triangle_index as usize;}
       continue;}
     if n.is_leaf(){cb.process_node(0,n.triangle_index());i+=1;}else{i+=1;}}}
 pub fn walk_stackless_quantized_tree_against_ray(&self,from:Vec3,to:Vec3,
     cb:&mut dyn BtNodeOverlapCallback){self.report_ray_overlapping_nodex(from,to,cb);}
 pub fn swap_leaf_nodes(&mut self,a:usize,b:usize){self.nodes.swap(a,b);}
 pub fn calculate_serialize_buffer_size(&self)->usize{
   64+self.subtree_headers.len()*32+self.nodes.len()*16}
 pub fn get_alignment_serialization_padding(&self)->usize{
   (16-(self.calculate_serialize_buffer_size()%16))%16}
}
#[cfg(test)]mod tests{use super::*;
 struct Collect(Vec<i32>);
 impl BtNodeOverlapCallback for Collect{
   fn process_node(&mut self,_p:i32,t:i32){self.0.push(t);}}
 #[test]fn build_and_query(){let mut b=BtQuantizedBvhImpl::new();
   let leaves=(0..8).map(|i|LeafAabb{
     mins:[i as f32,0.0,0.0],maxs:[i as f32+0.5,0.5,0.5],triangle_index:i}).collect();
   b.build_tree(leaves);
   let mut c=Collect(vec![]);
   b.report_aabb_overlapping_nodex([2.0,-1.0,-1.0],[3.2,1.0,1.0],&mut c);
   c.0.sort();assert_eq!(c.0,vec![2,3]);
   let mut r=Collect(vec![]);
   b.report_ray_overlapping_nodex([-1.0,0.25,0.25],[10.0,0.25,0.25],&mut r);
   assert_eq!(r.0.len(),8);}}
