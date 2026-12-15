//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_tiles.bsl.hh";
pub const ORIGINAL_LINES: u32 = 229;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "compute tile passes: flatten per-pixel CoC into foreground/background tile min/max, then dilate tiles by gather radius so neighbouring tiles know incoming blur";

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
 binding(0,"image_read","in_tiles_fg_img","UFLOAT_11_11_10"),
 binding(1,"image_read","in_tiles_bg_img","UFLOAT_11_11_10"),
 binding(2,"image_write","out_tiles_fg_img","UFLOAT_11_11_10"),
 binding(3,"image_write","out_tiles_bg_img","UFLOAT_11_11_10"),
 binding(0,"sampler2d","coc_tx","float")];
#[derive(Clone,Copy,Debug,Default)]
pub struct Tiles{pub fg_min:f32,pub fg_max:f32,pub bg_min:f32,pub bg_max:f32}
#[derive(Clone,Copy,Debug,Default)]
pub struct TilesWrite{pub fg:Vec3,pub bg:Vec3}
impl Tiles{
 pub fn flatten(cocs:&[f32])->Self{
  let mut t=Tiles::default();
  for &c in cocs{
   if c<0.0{t.fg_min=t.fg_min.min(c);t.fg_max=t.fg_max.max(-c);}
   else{if t.bg_min==0.0||c<t.bg_min{t.bg_min=c;}t.bg_max=t.bg_max.max(c);}}
  t}
 pub fn merge(&mut self,other:&Tiles){
  self.fg_min=self.fg_min.min(other.fg_min);self.fg_max=self.fg_max.max(other.fg_max);
  if other.bg_min>0.0&&(self.bg_min==0.0||other.bg_min<self.bg_min){self.bg_min=other.bg_min;}
  self.bg_max=self.bg_max.max(other.bg_max);}
 pub fn write(&self)->TilesWrite{TilesWrite{
  fg:[self.fg_min,self.fg_max,0.0],bg:[self.bg_min,self.bg_max,0.0]}}
 pub fn max_abs_coc(&self)->f32{self.fg_max.max(self.bg_max)}
}
/// Dilation radius in tiles for a CoC, with the blurring-radius error
/// factor and tile-to-fullres scale from the shader constants.
pub fn dilate_radius_tiles(coc:f32,ring_count:f32,tile_size:f32)->i32{
 let error=1.0+1.0/(ring_count+0.5);
 let fullres_factor=tile_size*2.0;
 ((coc.abs()*error)/fullres_factor).ceil() as i32}
/// Dilate a tile grid: each output tile merges inputs within its radius.
pub fn dilate(grid:&[Tiles],width:usize,height:usize,ring_count:f32,tile_size:f32)->Vec<Tiles>{
 let mut out=vec![Tiles::default();width*height];
 for y in 0..height{for x in 0..width{
  let mut acc=Tiles::default();
  for sy in 0..height{for sx in 0..width{
   let src=&grid[sy*width+sx];
   let r=dilate_radius_tiles(src.max_abs_coc(),ring_count,tile_size);
   if (x as i32-sx as i32).abs()<=r&&(y as i32-sy as i32).abs()<=r{acc.merge(src);}}}
  out[y*width+x]=acc;}}
 out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn flatten_layers(){let t=Tiles::flatten(&[-8.0,-2.0,3.0,12.0]);
  assert_eq!(t.fg_max,8.0);assert_eq!(t.bg_max,12.0);assert_eq!(t.bg_min,3.0);}
 #[test] fn dilate_spreads(){let mut g=vec![Tiles::default();9];
  g[4]=Tiles::flatten(&[64.0]);
  let out=dilate(&g,3,3,4.0,8.0);assert!(out[0].bg_max>=64.0);}}
