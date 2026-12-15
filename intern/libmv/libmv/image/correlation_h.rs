//! Normalised cross-correlation between sampled image patches.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/image/correlation.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/correlation.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 73;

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

pub type FloatImage=Array3Df;
pub fn correlation(a:&FloatImage,b:&FloatImage)->f64{
 let width=a.width().min(b.width());let height=a.height().min(b.height());
 if width==0||height==0{return 0.0;}
 let (mut sx,mut sy,mut sxx,mut syy,mut sxy)=(0.0,0.0,0.0,0.0,0.0);
 for r in 0..height{for c in 0..width{
  let x=*a.at(r,c,0) as f64;let y=*b.at(r,c,0) as f64;
  sx+=x;sy+=y;sxx+=x*x;syy+=y*y;sxy+=x*y;}}
 let n=(width*height) as f64;
 let var_x=sxx-sx*sx/n;let var_y=syy-sy*sy/n;
 let covariance=sxy-sx*sy/n;
 let denom=(var_x*var_y).sqrt();
 if denom<=0.0{0.0}else{(covariance/denom).clamp(-1.0,1.0)}}
#[cfg(test)] mod tests{use super::*;
 fn img(vals:&[f32])->FloatImage{let mut i=FloatImage::new([1,vals.len(),1]);
  for (x,v) in vals.iter().enumerate(){i.set_at(0,x,0,*v);}i}
 #[test] fn correlation_values(){
  assert!((correlation(&img(&[1.0,2.0,3.0]),&img(&[2.0,4.0,6.0]))-1.0).abs()<1e-9);
  assert!((correlation(&img(&[1.0,2.0,3.0]),&img(&[3.0,2.0,1.0]))+1.0).abs()<1e-9);
  assert_eq!(correlation(&img(&[1.0,1.0]),&img(&[1.0,2.0])),0.0);}}
