//! Light passes: BsdfEval accumulation, clamping, combined/emission/direct writes.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/light_passes.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/light_passes.h";
pub const ORIGINAL_LINES: u32 = 700;
pub const STATUS: &str = "written-partial: integrator-state pass offsets, shadow-catcher split bookkeeping, light-group routing";
pub type V2=[f32;2]; pub type V3=[f32;3]; pub type V4=[f32;4];
pub fn v3_add(a:V3,b:V3)->V3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:V3,b:V3)->V3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:V3,s:f32)->V3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:V3,b:V3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:V3,b:V3)->V3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:V3)->f32{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:V3)->V3{let l=v3_len(a);if l>0.0{v3_scale(a,1.0/l)}else{[0.0;3]}}
pub fn v3_lerp(a:V3,b:V3,t:f32)->V3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x<lo{lo}else if x>hi{hi}else{x}}
pub fn average3(a:V3)->f32{(a[0]+a[1]+a[2])/3.0}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct BsdfEval{pub diffuse:V3,pub glossy:V3,pub transmission:V3,pub volume:V3}
impl BsdfEval{
  pub fn zero()->Self{Self::default()}
  pub fn from_value(v:V3)->Self{Self{diffuse:v,..Default::default()}}
  pub fn init(&mut self,d:V3,g:V3,t:V3,vol:V3){self.diffuse=d;self.glossy=g;self.transmission=t;self.volume=vol;}
  pub fn accum(&mut self,o:&BsdfEval){self.diffuse=v3_add(self.diffuse,o.diffuse);self.glossy=v3_add(self.glossy,o.glossy);
    self.transmission=v3_add(self.transmission,o.transmission);self.volume=v3_add(self.volume,o.volume);}
  pub fn accum_value(&mut self,v:V3){self.diffuse=v3_add(self.diffuse,v);}
  pub fn is_zero(&self)->bool{self.sum()==[0.0;3]}
  pub fn mul_scalar(&mut self,s:f32){self.diffuse=v3_scale(self.diffuse,s);self.glossy=v3_scale(self.glossy,s);
    self.transmission=v3_scale(self.transmission,s);self.volume=v3_scale(self.volume,s);}
  pub fn mul_spectrum(&mut self,s:V3){let m=|a:V3|[a[0]*s[0],a[1]*s[1],a[2]*s[2]];
    self.diffuse=m(self.diffuse);self.glossy=m(self.glossy);self.transmission=m(self.transmission);self.volume=m(self.volume);}
  pub fn sum(&self)->V3{v3_add(v3_add(self.diffuse,self.glossy),v3_add(self.transmission,self.volume))}
  fn weight(part:V3,total:V3)->V3{let mut w=[0.0;3];for i in 0..3{w[i]=if total[i]!=0.0{part[i]/total[i]}else{0.0};}w}
  pub fn diffuse_weight(&self)->V3{Self::weight(self.diffuse,self.sum())}
  pub fn glossy_weight(&self)->V3{Self::weight(v3_add(self.glossy,self.transmission),self.sum())}}
/// Clamp a light sample: direct/indirect limits, 0 disables that clamp.
pub fn clamp_light(value:V3,clamp_direct:f32,clamp_indirect:f32,is_direct:bool)->V3{
  let limit=if is_direct{clamp_direct}else{clamp_indirect};
  if limit<=0.0{return value;}
  let m=value[0].max(value[1]).max(value[2]);
  if m>limit{v3_scale(value,limit/m)}else{value}}
pub fn write_sample(buffer:&mut [f32],pixel:usize,off:usize,value:V3)->i32{
  if pixel+off+3>buffer.len(){return 0;}
  for i in 0..3{buffer[pixel+off+i]+=value[i];}1}
pub fn write_combined(buffer:&mut [f32],pixel:usize,off:usize,value:V4){
  if pixel+off+4<=buffer.len(){for i in 0..4{buffer[pixel+off+i]+=value[i];}}}
pub fn write_transparent(buffer:&mut [f32],pixel:usize,off:usize,throughput:V3){
  write_sample(buffer,pixel,off,throughput);}
pub fn write_holdout(buffer:&mut [f32],pixel:usize,off:usize,alpha:f32){
  if pixel+off<buffer.len(){buffer[pixel+off]+=alpha;}}
pub fn write_background(buffer:&mut [f32],pixel:usize,off:usize,value:V3,throughput:V3){
  write_sample(buffer,pixel,off,[value[0]*throughput[0],value[1]*throughput[1],value[2]*throughput[2]]);}
pub fn write_emission(buffer:&mut [f32],pixel:usize,off:usize,emission:V3,throughput:V3){
  write_background(buffer,pixel,off,emission,throughput);}
pub fn write_direct_light(buffer:&mut [f32],pixel:usize,off_diffuse:usize,off_glossy:usize,eval:&BsdfEval){
  write_sample(buffer,pixel,off_diffuse,eval.diffuse);
  write_sample(buffer,pixel,off_glossy,v3_add(eval.glossy,eval.transmission));}
/// Shadow catcher: matte = background throughput minus catcher throughput.
pub fn shadow_catcher_matte(background:V3,catcher:V3)->V3{v3_sub(background,catcher)}
pub fn adaptive_buffer_value(combined:V4,sample_count:f32)->V4{
  if sample_count<=0.0{combined}else{[combined[0]/sample_count,combined[1]/sample_count,combined[2]/sample_count,combined[3]/sample_count]}}
#[cfg(test)]mod tests{use super::*;
#[test]fn eval(){let mut e=BsdfEval::zero();e.init([1.0,0.0,0.0],[0.0,1.0,0.0],[0.0;3],[0.0;3]);
assert_eq!(e.sum(),[1.0,1.0,0.0]);assert!(!e.is_zero());e.mul_scalar(0.5);assert_eq!(e.sum(),[0.5,0.5,0.0]);
assert_eq!(e.diffuse_weight(),[1.0,0.0,0.0]);}
#[test]fn clamp(){assert_eq!(clamp_light([10.0,5.0,0.0],5.0,0.0,true),[5.0,2.5,0.0]);
assert_eq!(clamp_light([10.0,5.0,0.0],5.0,0.0,false),[10.0,5.0,0.0]);}}
