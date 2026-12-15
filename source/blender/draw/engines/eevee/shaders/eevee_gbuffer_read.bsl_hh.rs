//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_gbuffer_read.bsl.hh";
pub const ORIGINAL_LINES: u32 = 225;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "gbuffer reader: header/closure/normal texture arrays, layer fetch, surface normal, object id, thickness and additional data decoding over stand-in texels";

pub type Vec2=[f32;2]; pub type Vec3=[f32;3]; pub type Vec4=[f32;4];
pub type IVec2=[i32;2]; pub type UVec2=[u32;2]; pub type UVec3=[u32;3];
pub fn saturate(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn dot3(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn len3(a:Vec3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Vec3)->Vec3{let l=len3(a);if l>1e-8{scale3(a,1.0/l)}else{[0.0,0.0,1.0]}}
pub fn clamp3(a:Vec3,lo:f32,hi:f32)->Vec3{[a[0].clamp(lo,hi),a[1].clamp(lo,hi),a[2].clamp(lo,hi)]}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Binding{pub slot:u32,pub kind:&'static str,pub name:&'static str,pub format:&'static str}
pub const fn binding(slot:u32,kind:&'static str,name:&'static str,format:&'static str)->Binding{Binding{slot,kind,name,format}}

pub const BINDINGS:&[Binding]=&[
 binding(0,"usampler2d_array","gbuf_header_tx","uint"),
 binding(1,"sampler2d_array","gbuf_closure_tx","float"),
 binding(2,"sampler2d_array","gbuf_normal_tx","float")];
#[derive(Clone,Copy,Debug,Default)]
pub struct Header{pub closure_count:u32,pub has_transmission:bool,pub use_object_id:bool}
#[derive(Clone,Copy,Debug)]
pub struct ClosureLayer{pub data:Vec4,pub normal:Vec3,pub bin_index:u32}
#[derive(Clone,Debug,Default)]
pub struct Layers{pub header:Header,pub layers:Vec<ClosureLayer>,pub thickness:f32}
impl Layers{
 pub fn surface_n(&self)->Vec3{
  self.layers.first().map(|l|l.normal).unwrap_or([0.0,0.0,1.0])}
 pub fn has_any_closure(&self)->bool{!self.layers.is_empty()}
 pub fn has_no_closure(&self)->bool{self.layers.is_empty()}
}
/// Stand-in texture storage: closures[row][layer], normals likewise.
#[derive(Clone,Debug,Default)]
pub struct Reader{
 pub headers:Vec<Header>,pub closures:Vec<Vec<Vec4>>,pub normals:Vec<Vec<Vec2>>,
 pub additional:Vec<Vec4>,pub width:usize,
}
impl Reader{
 fn index(&self,texel:IVec2)->Option<usize>{
  if texel[0]<0||texel[1]<0||texel[0] as usize>=self.width{return None;}
  let i=texel[1] as usize*self.width+texel[0] as usize;
  if i<self.headers.len(){Some(i)}else{None}}
 pub fn fetch_header(&self,texel:IVec2)->Header{
  self.index(texel).map(|i|self.headers[i]).unwrap_or_default()}
 pub fn fetch_data(&self,texel:IVec2,layer:u8)->Vec4{
  self.index(texel).and_then(|i|self.closures.get(i))
   .and_then(|c|c.get(layer as usize)).copied().unwrap_or([0.0;4])}
 pub fn fetch_normal(&self,texel:IVec2,layer:u8)->Vec4{
  let p=self.index(texel).and_then(|i|self.normals.get(i))
   .and_then(|c|c.get(layer as usize)).copied().unwrap_or([0.5,0.5]);
  [p[0],p[1],0.0,0.0]}
 pub fn fetch_additional_data(&self,texel:IVec2)->Vec4{
  self.index(texel).and_then(|i|self.additional.get(i)).copied().unwrap_or([0.0;4])}
 pub fn fetch_object_id(&self,texel:IVec2)->u32{
  self.fetch_additional_data(texel)[0].max(0.0) as u32}
 pub fn read_object_id(&self,texel:IVec2)->u32{
  if self.fetch_header(texel).use_object_id{self.fetch_object_id(texel)}else{0}}
 pub fn read_normal(&self,texel:IVec2)->Vec3{
  let p=self.fetch_normal(texel,0);unpack_normal([p[0],p[1]])}
 pub fn read_thickness(&self,texel:IVec2)->f32{self.fetch_additional_data(texel)[1]}
 pub fn read_layers(&self,texel:IVec2)->Layers{
  let header=self.fetch_header(texel);
  let mut layers=Vec::new();
  for layer in 0..header.closure_count.min(3){
   let p=self.fetch_normal(texel,layer as u8);
   layers.push(ClosureLayer{data:self.fetch_data(texel,layer as u8),
    normal:unpack_normal([p[0],p[1]]),bin_index:layer});}
  Layers{header,layers,thickness:self.read_thickness(texel)}}
}
pub fn unpack_normal(packed:Vec2)->Vec3{
 let p=[packed[0]*2.0-1.0,packed[1]*2.0-1.0];
 let z=1.0-p[0].abs()-p[1].abs();
 let (mut x,mut y)=(p[0],p[1]);
 if z<0.0{let (ox,oy)=(x,y);x=(1.0-oy.abs())*ox.signum();y=(1.0-ox.abs())*oy.signum();}
 norm3([x,y,z])}
#[cfg(test)] mod tests{use super::*;
 #[test] fn reads_layers(){let mut r=Reader::default();r.width=1;
  r.headers=vec![Header{closure_count:2,has_transmission:false,use_object_id:true}];
  r.closures=vec![vec![[1.0,0.0,0.0,1.0],[0.0,1.0,0.0,1.0]]];
  r.normals=vec![vec![[0.5,0.5],[0.5,0.5]]];
  r.additional=vec![[42.0,0.25,0.0,0.0]];
  let l=r.read_layers([0,0]);assert_eq!(l.layers.len(),2);
  assert_eq!(r.read_object_id([0,0]),42);assert!(l.has_any_closure());}
 #[test] fn outside_empty(){let r=Reader::default();
  assert!(r.read_layers([5,5]).has_no_closure());}}
