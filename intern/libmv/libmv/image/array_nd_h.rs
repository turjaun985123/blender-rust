//! ArrayND: N-dimensional array with shape/strides, resize, fill, memory size.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/image/array_nd.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/array_nd.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 471;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Eigen-aligned storage and Tuple index type replaced by const-generic shape/strides; resize/copy/fill/access semantics implemented";

#[derive(Clone,Debug,PartialEq)]
pub struct ArrayNd<T,const N:usize>{shape:[usize;N],strides:[usize;N],data:Vec<T>}
pub type Array3D<T>=ArrayNd<T,3>;
pub type Array3Df=Array3D<f32>; pub type Array3Du=Array3D<u8>;
pub type Array3Di=Array3D<i32>; pub type Array3Ds=Array3D<i16>;
impl<T:Clone+Default,const N:usize> ArrayNd<T,N>{
 pub fn new(shape:[usize;N])->Self{let mut s=Self{shape,strides:[0;N],data:Vec::new()};
  s.compute_strides();s.data=vec![T::default();s.size()];s}
 pub fn filled(shape:[usize;N],value:T)->Self{
  let mut s=Self::new(shape);s.fill(value);s}
 fn compute_strides(&mut self){let mut acc=1usize;
  for i in (0..N).rev(){self.strides[i]=acc;acc*=self.shape[i].max(1);}}
 pub fn shape(&self)->[usize;N]{self.shape}
 pub fn strides(&self)->[usize;N]{self.strides}
 pub fn size(&self)->usize{self.shape.iter().product()}
 pub fn data(&self)->&[T]{&self.data}
 pub fn data_mut(&mut self)->&mut [T]{&mut self.data}
 pub fn offset(&self,index:[usize;N])->usize{
  (0..N).map(|i|index[i]*self.strides[i]).sum()}
 pub fn contains(&self,index:[usize;N])->bool{
  (0..N).all(|i|index[i]<self.shape[i])}
 pub fn get(&self,index:[usize;N])->&T{&self.data[self.offset(index)]}
 pub fn set(&mut self,index:[usize;N],value:T){
  let o=self.offset(index);self.data[o]=value;}
 pub fn resize(&mut self,new_shape:[usize;N]){
  self.shape=new_shape;self.compute_strides();
  self.data.resize(self.size(),T::default());}
 pub fn fill(&mut self,value:T){for v in &mut self.data{*v=value.clone();}}
 pub fn memory_size_in_bytes(&self)->usize{
  self.data.len()*std::mem::size_of::<T>()+std::mem::size_of::<Self>()}
}
impl<T:Clone+Default> Array3D<T>{
 pub fn height(&self)->usize{self.shape[0]}
 pub fn width(&self)->usize{self.shape[1]}
 pub fn depth(&self)->usize{self.shape[2]}
 pub fn resize3(&mut self,h:usize,w:usize,d:usize){self.resize([h,w,d]);}
 pub fn at(&self,y:usize,x:usize,c:usize)->&T{self.get([y,x,c])}
 pub fn set_at(&mut self,y:usize,x:usize,c:usize,v:T){self.set([y,x,c],v);}
}

impl<T:Clone+Default,const N:usize> ArrayNd<T,N>{
 pub fn copy_from<D:Clone+Default+Into<T>>(&mut self,other:&ArrayNd<D,N>){
  self.resize(other.shape());
  for (dst,src) in self.data.iter_mut().zip(other.data().iter()){
   *dst=src.clone().into();}}
 pub fn resize_like<D:Clone+Default>(&mut self,other:&ArrayNd<D,N>){
  self.resize(other.shape());}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn shape_strides_access(){let mut a=Array3Df::new([2,3,4]);
  assert_eq!(a.size(),24);assert_eq!(a.strides(),[12,4,1]);
  a.set_at(1,2,3,9.0);assert_eq!(*a.at(1,2,3),9.0);
  assert_eq!((a.height(),a.width(),a.depth()),(2,3,4));
  a.fill(1.5);assert!(a.data().iter().all(|v|*v==1.5));
  a.resize3(1,1,1);assert_eq!(a.size(),1);}
 #[test] fn copy_converting(){let b=Array3Du::filled([1,2,1],200);
  let mut a=Array3Df::new([9,9,9]);a.copy_from(&b);
  assert_eq!(a.shape(),[1,2,1]);assert_eq!(*a.at(0,1,0),200.0);}}
