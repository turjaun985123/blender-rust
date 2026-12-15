//! Image drawing: points, lines, circles and rotated ellipses with bounds checks.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/image/image_drawing.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/image_drawing.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 296;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ellipse/circle/line/point drawing implemented; remaining upstream shape helpers omitted";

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
pub fn draw_point(image:&mut FloatImage,y:i32,x:i32,color:f32){
 if y>=0&&x>=0&&(y as usize)<image.height()&&(x as usize)<image.width(){
  for c in 0..image.depth(){image.set_at(y as usize,x as usize,c,color);}}}
pub fn draw_line(image:&mut FloatImage,x0:i32,y0:i32,x1:i32,y1:i32,color:f32){
 let steps=(x1-x0).abs().max((y1-y0).abs()).max(1);
 for i in 0..=steps{let t=i as f32/steps as f32;
  draw_point(image,(y0 as f32+(y1-y0) as f32*t).round() as i32,
   (x0 as f32+(x1-x0) as f32*t).round() as i32,color);}}
pub fn draw_circle(image:&mut FloatImage,x:i32,y:i32,radius:i32,color:f32){
 let mut x1=0i32;let mut y1=radius;let mut d=1-radius;
 while x1<=y1{
  for (dx,dy) in [(x1,y1),(y1,x1),(-x1,y1),(-y1,x1),(x1,-y1),(y1,-x1),(-x1,-y1),(-y1,-x1)]{
   draw_point(image,y+dy,x+dx,color);}
  x1+=1;if d<0{d+=2*x1+1;}else{y1-=1;d+=2*(x1-y1)+1;}}}
pub fn draw_ellipse(image:&mut FloatImage,xc:i32,yc:i32,radius_a:i32,radius_b:i32,
 color:f32,angle:f64){
 let (cos_a,sin_a)=(angle.cos(),angle.sin());
 let extent=radius_a.max(radius_b);
 for dy in -extent..=extent{for dx in -extent..=extent{
  let rx=cos_a*dx as f64+sin_a*dy as f64;
  let ry=-sin_a*dx as f64+cos_a*dy as f64;
  let v=(rx/radius_a.max(1) as f64).powi(2)+(ry/radius_b.max(1) as f64).powi(2);
  if (v-1.0).abs()<0.15{draw_point(image,yc+dy,xc+dx,color);}}}}
pub fn draw_rectangle(image:&mut FloatImage,x0:i32,y0:i32,x1:i32,y1:i32,color:f32){
 draw_line(image,x0,y0,x1,y0,color);draw_line(image,x1,y0,x1,y1,color);
 draw_line(image,x1,y1,x0,y1,color);draw_line(image,x0,y1,x0,y0,color);}
#[cfg(test)] mod tests{use super::*;
 #[test] fn drawing_marks_pixels(){let mut img=FloatImage::new([21,21,1]);
  draw_circle(&mut img,10,10,5,1.0);assert_eq!(*img.at(10,15,0),1.0);
  draw_line(&mut img,0,0,20,20,2.0);assert_eq!(*img.at(10,10,0),2.0);
  draw_ellipse(&mut img,10,10,8,4,3.0,0.0);assert_eq!(*img.at(10,18,0),3.0);
  draw_point(&mut img,-5,-5,9.0);}}
