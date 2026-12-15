//! Convolution interface: Gaussian kernel, separable blur, derivatives, box/Laplace filters.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/image/convolve.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/convolve.h";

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

pub type FloatImage=Array3Df;
pub fn gaussian_inverse_positive(truncation:f64,sigma:f64)->f64{
 // Solve exp(-x^2/(2 sigma^2)) = truncation for x > 0.
 sigma*(-2.0*truncation.ln()).sqrt()}
pub fn compute_gaussian_kernel(sigma:f64)->(Vec<f64>,Vec<f64>){
 if sigma<=0.0{return (vec![1.0],vec![0.0]);}
 let truncation_factor=0.004f64;
 let precise_half=gaussian_inverse_positive(truncation_factor,sigma);
 let width=(2.0*precise_half).round() as i32;
 let half=(width/2).max(1);
 let mut kernel=Vec::new();let mut derivative=Vec::new();let mut sum=0.0;
 for i in -half..=half{let x=i as f64;
  let g=(-x*x/(2.0*sigma*sigma)).exp();kernel.push(g);sum+=g;
  derivative.push(-x/(sigma*sigma)*g);}
 for v in &mut kernel{*v/=sum;}
 let dsum:f64=derivative.iter().map(|v|v.abs()).sum();
 if dsum>0.0{for v in &mut derivative{*v/=dsum;}}
 (kernel,derivative)}
fn convolve_axis(input:&FloatImage,kernel:&[f64],vertical:bool,plane:i32)->FloatImage{
 let mut out=FloatImage::new(input.shape());
 let half=kernel.len() as i32/2;
 for y in 0..input.height(){for x in 0..input.width(){
  for c in 0..input.depth(){
   if plane>=0&&c as i32!=plane{out.set_at(y,x,c,*input.at(y,x,c));continue;}
   let mut acc=0.0f64;
   for (ki,k) in kernel.iter().enumerate(){
    let off=ki as i32-half;
    let (sy,sx)=if vertical{
      ((y as i32+off).clamp(0,input.height() as i32-1) as usize,x)}
     else{(y,(x as i32+off).clamp(0,input.width() as i32-1) as usize)};
    acc+=k*(*input.at(sy,sx,c) as f64);}
   out.set_at(y,x,c,acc as f32);}}}
 out}
pub fn convolve_horizontal(input:&FloatImage,kernel:&[f64],plane:i32)->FloatImage{
 convolve_axis(input,kernel,false,plane)}
pub fn convolve_vertical(input:&FloatImage,kernel:&[f64],plane:i32)->FloatImage{
 convolve_axis(input,kernel,true,plane)}
pub fn convolve_gaussian(input:&FloatImage,sigma:f64)->FloatImage{
 let (kernel,_)=compute_gaussian_kernel(sigma);
 convolve_vertical(&convolve_horizontal(input,&kernel,-1),&kernel,-1)}

pub fn image_derivatives(input:&FloatImage,sigma:f64)->(FloatImage,FloatImage){
 let (kernel,derivative)=compute_gaussian_kernel(sigma);
 let dx=convolve_vertical(&convolve_horizontal(input,&derivative,-1),&kernel,-1);
 let dy=convolve_horizontal(&convolve_vertical(input,&derivative,-1),&kernel,-1);
 (dx,dy)}
pub fn blurred_image_and_derivatives(input:&FloatImage,sigma:f64)
 ->(FloatImage,FloatImage,FloatImage){
 let blurred=convolve_gaussian(input,sigma);
 let (dx,dy)=image_derivatives(input,sigma);(blurred,dx,dy)}
pub fn box_kernel(window:usize)->Vec<f64>{
 if window==0{vec![1.0]}else{vec![1.0/window as f64;window]}}
pub fn box_filter(input:&FloatImage,box_width:usize)->FloatImage{
 let k=box_kernel(box_width);
 convolve_vertical(&convolve_horizontal(input,&k,-1),&k,-1)}
pub fn laplace_filter(src:&mut [u8],width:usize,height:usize,strength:i32){
 let orig=src.to_vec();
 for y in 0..height{for x in 0..width{
  let i=y*width+x;let c=orig[i] as i32;
  let l=orig[y*width+x.saturating_sub(1)] as i32;
  let r=orig[y*width+(x+1).min(width-1)] as i32;
  let u=orig[y.saturating_sub(1)*width+x] as i32;
  let d=orig[(y+1).min(height-1)*width+x] as i32;
  let lap=4*c-l-r-u-d;
  src[i]=(c+strength*lap/16).clamp(0,255) as u8;}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn kernel_normalised(){let (k,d)=compute_gaussian_kernel(1.0);
  assert!((k.iter().sum::<f64>()-1.0).abs()<1e-9);
  assert!(d.iter().sum::<f64>().abs()<1e-9);}
 #[test] fn blur_preserves_constant(){let img=FloatImage::filled([5,5,1],3.0);
  let out=convolve_gaussian(&img,1.0);
  assert!((*out.at(2,2,0)-3.0).abs()<1e-5);
  let boxed=box_filter(&img,3);assert!((*boxed.at(2,2,0)-3.0).abs()<1e-5);}}
