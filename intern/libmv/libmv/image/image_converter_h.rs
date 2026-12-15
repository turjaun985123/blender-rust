//! RGB-to-grey conversion and pixel indexing helpers.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/image/image_converter.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/image_converter.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 82;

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

pub fn rgb_to_grey_value(r:u8,g:u8,b:u8)->u8{
 ((r as u32*2126+g as u32*7152+b as u32*722)/10000) as u8}
pub fn rgb2gray(input:&Array3Du)->Array3Du{
 let mut out=Array3Du::new([input.height(),input.width(),1]);
 for y in 0..input.height(){for x in 0..input.width(){
  let (r,g,b)=if input.depth()>=3{(*input.at(y,x,0),*input.at(y,x,1),*input.at(y,x,2))}
   else{let v=*input.at(y,x,0);(v,v,v)};
  out.set_at(y,x,0,rgb_to_grey_value(r,g,b));}}out}
pub fn pixel_index(width:usize,depth:usize,y:usize,x:usize,d:usize)->usize{
 (y*width+x)*depth+d}
pub fn grey_to_rgb(input:&Array3Du)->Array3Du{
 let mut out=Array3Du::new([input.height(),input.width(),3]);
 for y in 0..input.height(){for x in 0..input.width(){
  let v=*input.at(y,x,0);
  for c in 0..3{out.set_at(y,x,c,v);}}}out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn grey_weights(){assert_eq!(rgb_to_grey_value(255,255,255),255);
  assert_eq!(rgb_to_grey_value(0,0,0),0);
  assert!(rgb_to_grey_value(0,255,0)>rgb_to_grey_value(255,0,0));
  let mut img=Array3Du::new([1,1,3]);img.set_at(0,0,1,255);
  assert_eq!(*rgb2gray(&img).at(0,0,0),182);
  assert_eq!(pixel_index(10,3,2,3,1),70);}}
