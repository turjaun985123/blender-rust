//! Array conversions: scaled float<->byte, channel split, printing.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/image/array_nd.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/array_nd.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 107;

/// Conversion status of this file.
pub const STATUS: &str = "written";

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

pub fn float_array_to_scaled_byte_array(input:&Array3Df,automatic_range:bool)->Array3Du{
 let (mut lo,mut hi)=(f32::INFINITY,f32::NEG_INFINITY);
 if automatic_range{for v in input.data(){lo=lo.min(*v);hi=hi.max(*v);}}
 else{lo=0.0;hi=1.0;}
 let range=if hi>lo{hi-lo}else{1.0};
 let mut out=Array3Du::new(input.shape());
 for (d,s) in out.data_mut().iter_mut().zip(input.data().iter()){
  *d=(((s-lo)/range).clamp(0.0,1.0)*255.0).round() as u8;}
 out}
pub fn byte_array_to_scaled_float_array(input:&Array3Du)->Array3Df{
 let mut out=Array3Df::new(input.shape());
 for (d,s) in out.data_mut().iter_mut().zip(input.data().iter()){
  *d=*s as f32/255.0;}
 out}
pub fn split_channels(input:&Array3Df)->Vec<Array3Df>{
 (0..input.depth()).map(|c|{
  let mut out=Array3Df::new([input.height(),input.width(),1]);
  for y in 0..input.height(){for x in 0..input.width(){
   out.set_at(y,x,0,*input.at(y,x,c));}}out}).collect()}
pub fn print_array(array:&Array3Df)->String{
 let mut s=String::new();
 for y in 0..array.height(){for x in 0..array.width(){
  s.push_str(&format!("{} ",array.at(y,x,0)));}s.push('\n');}s}
#[cfg(test)] mod tests{use super::*;
 #[test] fn scaling_round_trip(){let mut a=Array3Df::new([1,3,1]);
  a.set_at(0,0,0,0.0);a.set_at(0,1,0,0.5);a.set_at(0,2,0,1.0);
  let b=float_array_to_scaled_byte_array(&a,false);
  assert_eq!(b.data(),&[0,128,255]);
  let back=byte_array_to_scaled_float_array(&b);
  assert!((back.at(0,1,0)-0.5).abs()<0.01);
  let auto=float_array_to_scaled_byte_array(&a,true);
  assert_eq!(auto.data(),&[0,128,255]);}
 #[test] fn split(){let mut a=Array3Df::new([2,2,3]);a.set_at(1,1,2,7.0);
  let parts=split_channels(&a);assert_eq!(parts.len(),3);
  assert_eq!(*parts[2].at(1,1,0),7.0);assert!(print_array(&a).contains('0'));}}
