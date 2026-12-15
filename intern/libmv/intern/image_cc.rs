//! C-API image implementation: buffer conversions, patch sampling, image saving.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/image.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/image.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 252;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: PNG saving replaced by PPM byte encoding; buffer conversions and planar patch sampling implemented";

#[derive(Clone,Debug,PartialEq)]
pub struct LibmvFloatImage{pub width:usize,pub height:usize,pub channels:usize,
 pub data:Vec<f32>}
impl LibmvFloatImage{
 pub fn new(width:usize,height:usize,channels:usize)->Self{
  Self{width,height,channels,data:vec![0.0;width*height*channels]}}
 pub fn get(&self,y:usize,x:usize,c:usize)->f32{self.data[(y*self.width+x)*self.channels+c]}
 pub fn set(&mut self,y:usize,x:usize,c:usize,v:f32){
  let i=(y*self.width+x)*self.channels+c;self.data[i]=v;}
 pub fn destroy(self){}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LibmvRegion{pub min:[f32;2],pub max:[f32;2]}

pub fn byte_buffer_to_float_image(buffer:&[u8],width:usize,height:usize,channels:usize)
 ->LibmvFloatImage{
 let mut img=LibmvFloatImage::new(width,height,channels);
 for (d,s) in img.data.iter_mut().zip(buffer.iter()){*d=*s as f32/255.0;}img}
pub fn float_buffer_to_float_image(buffer:&[f32],width:usize,height:usize,channels:usize)
 ->LibmvFloatImage{
 let mut img=LibmvFloatImage::new(width,height,channels);
 img.data.copy_from_slice(&buffer[..img.data.len().min(buffer.len())]);img}
pub fn float_image_to_float_buffer(image:&LibmvFloatImage)->Vec<f32>{image.data.clone()}
pub fn float_image_to_byte_buffer(image:&LibmvFloatImage)->Vec<u8>{
 image.data.iter().map(|v|(v*255.0).round().clamp(0.0,255.0) as u8).collect()}
fn bilinear(image:&LibmvFloatImage,x:f64,y:f64,c:usize)->f32{
 if x<0.0||y<0.0||x>(image.width-1) as f64||y>(image.height-1) as f64{return 0.0;}
 let x0=x.floor() as usize;let y0=y.floor() as usize;
 let x1=(x0+1).min(image.width-1);let y1=(y0+1).min(image.height-1);
 let fx=(x-x0 as f64) as f32;let fy=(y-y0 as f64) as f32;
 image.get(y0,x0,c)*(1.0-fx)*(1.0-fy)+image.get(y0,x1,c)*fx*(1.0-fy)
  +image.get(y1,x0,c)*(1.0-fx)*fy+image.get(y1,x1,c)*fx*fy}
/// Sample a planar patch: xs/ys give the four patch corners, output is
/// num_samples_y rows x num_samples_x cols (bilinear warp of the quad).
pub fn sample_planar_patch(image:&LibmvFloatImage,xs:&[f64;4],ys:&[f64;4],
 num_samples_x:usize,num_samples_y:usize)->LibmvFloatImage{
 let mut out=LibmvFloatImage::new(num_samples_x,num_samples_y,image.channels);
 for j in 0..num_samples_y{for i in 0..num_samples_x{
  let u=if num_samples_x>1{i as f64/(num_samples_x-1) as f64}else{0.0};
  let v=if num_samples_y>1{j as f64/(num_samples_y-1) as f64}else{0.0};
  let x=(1.0-u)*(1.0-v)*xs[0]+u*(1.0-v)*xs[1]+u*v*xs[2]+(1.0-u)*v*xs[3];
  let y=(1.0-u)*(1.0-v)*ys[0]+u*(1.0-v)*ys[1]+u*v*ys[2]+(1.0-u)*v*ys[3];
  for c in 0..image.channels{out.set(j,i,c,bilinear(image,x,y,c));}}}
 out}
/// Save as binary PPM (P6/P5), rows flipped vertically as in the PNG path.
pub fn save_image(image:&LibmvFloatImage)->Vec<u8>{
 let channels=image.channels.min(3).max(1);
 let magic=if channels==1{"P5"}else{"P6"};
 let mut out=format!("{}\n{} {}\n255\n",magic,image.width,image.height).into_bytes();
 for y in (0..image.height).rev(){for x in 0..image.width{
  for c in 0..channels{
   let v=image.get(y,x,c.min(image.channels-1));
   out.push((v*255.0).round().clamp(0.0,255.0) as u8);}}}
 out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn conversions_and_patch(){
  let img=byte_buffer_to_float_image(&[0,128,255,64],2,2,1);
  assert_eq!(float_image_to_byte_buffer(&img),vec![0,128,255,64]);
  let patch=sample_planar_patch(&img,&[0.0,1.0,1.0,0.0],&[0.0,0.0,1.0,1.0],2,2);
  assert_eq!(patch.data,img.data);
  let saved=save_image(&img);
  assert!(saved.starts_with(b"P5\n2 2\n255\n"));
  assert_eq!(*saved.last().unwrap(),64);}}
