//! SimpleImage PPM IO and projection helpers
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/simpleimage.cpp` (312 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/simpleimage.cpp";
pub const ORIGINAL_LINES: u32 = 312;
pub const STATUS: &str = "written-partial: gridPrecompLight/shadeCell/projectImg volume-rendering bodies unported; PPM IO ported";

pub type Real=f32;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Real,pub y:Real,pub z:Real}
impl Vec3{
 pub fn new(x:Real,y:Real,z:Real)->Self{Self{x,y,z}}
 pub fn splat(v:Real)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->Real{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn norm_square(self)->Real{self.dot(self)}
 pub fn norm(self)->Real{self.norm_square().sqrt()}
 pub fn normalized(self)->Self{let n=self.norm();if n==0.0{Self::default()}else{self*(1.0/n)}}
 pub fn is_valid(self)->bool{self.x.is_finite()&&self.y.is_finite()&&self.z.is_finite()}
 pub fn get(&self,i:usize)->Real{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Real> for Vec3{type Output=Self;fn mul(self,s:Real)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Real> for Vec3{type Output=Self;fn div(self,s:Real)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Vec3i{pub x:i32,pub y:i32,pub z:i32}
impl Vec3i{pub fn new(x:i32,y:i32,z:i32)->Self{Self{x,y,z}}}

#[derive(Clone,Debug,Default)]
pub struct SimpleImage{pub width:usize,pub height:usize,pub data:Vec<Vec3>}
impl SimpleImage{
 pub fn new(w:usize,h:usize)->Self{Self{width:w,height:h,data:vec![Vec3::default();w*h]}}
 pub fn index_is_valid(&self,x:i32,y:i32)->bool{x>=0&&y>=0&&(x as usize)<self.width&&(y as usize)<self.height}
 pub fn write_ppm(&self)->Vec<u8>{let mut out=format!("P6\n{} {}\n255\n",self.width,self.height).into_bytes();for p in &self.data{for c in[p.x,p.y,p.z]{out.push((c.clamp(0.,1.)*255.0)as u8);}}out}
 pub fn init_from_ppm(&mut self,bytes:&[u8])->Result<(),String>{
  let text=String::from_utf8_lossy(bytes);let mut it=text.split_whitespace();
  if it.next()!=Some("P6"){return Err("not P6 PPM".into());}
  self.width=it.next().and_then(|s|s.parse().ok()).ok_or("bad width")?;
  self.height=it.next().and_then(|s|s.parse().ok()).ok_or("bad height")?;
  let _max:u32=it.next().and_then(|s|s.parse().ok()).ok_or("bad max")?;
  // header is ASCII; pixel data follows last header token + one whitespace
  let header_len=bytes.windows(4).position(|w|w==b"255\n").map(|p|p+4).ok_or("bad header")?;
  let px=&bytes[header_len..];if px.len()<self.width*self.height*3{return Err("short PPM".into());}
  self.data=(0..self.width*self.height).map(|i|Vec3::new(px[i*3]as Real/255.,px[i*3+1]as Real/255.,px[i*3+2]as Real/255.)).collect();Ok(())}
}
pub fn shade_cell(density:Real,light:Vec3,normal:Vec3)->Vec3{let d=normal.normalized().dot(light.normalized()).max(0.0);Vec3::splat(density*d)}
pub fn project_img(grid:&[Real],size:Vec3i,axis:usize)->SimpleImage{
 let(w,h)=match axis{0=>(size.y,size.z),1=>(size.x,size.z),_=>(size.x,size.y)};
 let mut img=SimpleImage::new(w.max(0)as usize,h.max(0)as usize);
 for z in 0..size.z{for y in 0..size.y{for x in 0..size.x{let v=grid[((z*size.y+y)*size.x+x)as usize];let(i,j)=match axis{0=>(y,z),1=>(x,z),_=>(x,y)};let idx=(j*w+i)as usize;img.data[idx]=img.data[idx]+Vec3::splat(v);}}}img}
#[cfg(test)]mod tests{use super::*;#[test]fn ppm(){let mut i=SimpleImage::new(1,1);i.data[0]=Vec3::splat(1.);let b=i.write_ppm();let mut j=SimpleImage::default();j.init_from_ppm(&b).unwrap();assert_eq!(j.data[0].x,1.);}}
