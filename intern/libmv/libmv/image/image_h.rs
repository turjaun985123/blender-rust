//! Image wrapper over byte/float/int/short arrays; DataType NONE=0 BYTE=1 FLOAT=2 INT=3 SHORT=4.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/image/image.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/image.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;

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

pub type ByteImage=Array3Du;pub type FloatImage=Array3Df;
pub type IntImage=Array3Di;pub type ShortImage=Array3Ds;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DataType{None=0,Byte=1,Float=2,Int=3,Short=4}
#[derive(Clone,Debug,PartialEq)]
pub enum Image{None,Byte(ByteImage),Float(FloatImage),Int(IntImage),Short(ShortImage)}
impl Image{
 pub fn data_type(&self)->DataType{match self{Image::None=>DataType::None,
  Image::Byte(_)=>DataType::Byte,Image::Float(_)=>DataType::Float,
  Image::Int(_)=>DataType::Int,Image::Short(_)=>DataType::Short}}
 pub fn memory_size_in_bytes(&self)->usize{
  let inner=match self{Image::None=>0,
   Image::Byte(a)=>a.memory_size_in_bytes(),Image::Float(a)=>a.memory_size_in_bytes(),
   Image::Int(a)=>a.memory_size_in_bytes(),Image::Short(a)=>a.memory_size_in_bytes()};
  inner+std::mem::size_of::<Self>()}
 pub fn as_array3du(&self)->Option<&ByteImage>{
  if let Image::Byte(a)=self{Some(a)}else{None}}
 pub fn as_array3df(&self)->Option<&FloatImage>{
  if let Image::Float(a)=self{Some(a)}else{None}}
 pub fn dimensions(&self)->Option<(usize,usize,usize)>{
  match self{Image::None=>None,
   Image::Byte(a)=>Some((a.height(),a.width(),a.depth())),
   Image::Float(a)=>Some((a.height(),a.width(),a.depth())),
   Image::Int(a)=>Some((a.height(),a.width(),a.depth())),
   Image::Short(a)=>Some((a.height(),a.width(),a.depth()))}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn typed_access(){let img=Image::Float(FloatImage::new([2,3,1]));
  assert_eq!(img.data_type(),DataType::Float);
  assert!(img.as_array3df().is_some());assert!(img.as_array3du().is_none());
  assert_eq!(img.dimensions(),Some((2,3,1)));
  assert!(img.memory_size_in_bytes()>0);
  assert_eq!(Image::None.data_type(),DataType::None);}}
