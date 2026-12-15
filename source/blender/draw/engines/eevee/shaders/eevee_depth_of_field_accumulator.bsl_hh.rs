//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_accumulator.bsl.hh";
pub const ORIGINAL_LINES: u32 = 732;
pub const STATUS: &str = "written-partial: exact ring sample placement, LUT-shaped sampling and occlusion mirroring simplified to weight/accumulation mirrors";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "gather accumulator library: ring sampling geometry constants, intersection and accumulation weights, per-sample/pair/ring accumulation with foreground mirroring, density-change decision, slight-focus gather";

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

pub const COC_RADIUS_ERROR:f32=2.0;
pub const MIRRORING_MIN_DISTANCE:f32=15.0;
pub const BINDINGS:&[Binding]=&[
 binding(5,"sampler2d_conditional","bokeh_lut_tx","float"),
 binding(0,"uniform","dof_buf","DepthOfFieldData")];
#[derive(Clone,Copy,Debug)]
pub struct GatherGeometry{pub ring_count:i32,pub ring_density:i32,pub density_change_ring:i32}
impl GatherGeometry{
 pub fn unit_ring_radius(&self)->f32{1.0/self.ring_count.max(1) as f32}
 pub fn unit_sample_radius(&self)->f32{1.0/(self.ring_count as f32+0.5)}
 pub fn large_kernel_radius(&self)->f32{0.5+self.ring_count as f32}
 pub fn smaller_kernel_radius(&self)->f32{0.5+(self.ring_count-self.density_change_ring) as f32}
 pub fn radius_downscale_factor(&self)->f32{self.smaller_kernel_radius()/self.large_kernel_radius()}
 pub fn change_density_at_ring(&self)->i32{self.ring_count-self.density_change_ring+1}
 pub fn total_sample_count(&self)->i32{
  // Centre + each ring contributes density * ring index samples.
  1+self.ring_density*(self.ring_count*(self.ring_count+1)/2)}
 pub fn total_sample_count_with_density_change(&self)->i32{
  let inner=self.change_density_at_ring().clamp(0,self.ring_count);
  1+self.ring_density*(inner*(inner+1)/2)
   +(self.ring_density/2)*((self.ring_count*(self.ring_count+1)-inner*(inner+1))/2)}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct DofGatherData{pub color:Vec4,pub coc:f32,pub weight:f32,pub occlusion:f32}
/// How much a sample disc of radius |coc| covers a point at `distance`.
pub fn dof_intersection_weight(coc:f32,distance:f32,sample_radius:f32)->f32{
 let r=coc.abs()+sample_radius;
 saturate((r-distance)/COC_RADIUS_ERROR.max(1e-6)+0.5)}
pub fn dof_gather_accum_weight(coc:f32,bordering_radius:f32,first_ring:bool)->f32{
 let base=dof_intersection_weight(coc,bordering_radius,0.5);
 if first_ring{base.max(0.25)}else{base}}
pub fn dof_gather_amend_weight(sample:&mut DofGatherData,weight:f32){sample.weight*=weight;}
#[derive(Clone,Copy,Debug,Default)]
pub struct Accumulator{pub color:Vec4,pub weight_sum:f32,pub occlusion:f32,pub sample_count:i32}
impl Accumulator{
 pub fn accumulate_sample(&mut self,sample:DofGatherData){
  let w=sample.weight.max(0.0);
  for i in 0..4{self.color[i]+=sample.color[i]*w;}
  self.weight_sum+=w;self.occlusion+=sample.occlusion*w;self.sample_count+=1;}
 pub fn accumulate_pair(&mut self,pair:[DofGatherData;2]){
  self.accumulate_sample(pair[0]);self.accumulate_sample(pair[1]);}
 /// Ring accumulation; foreground samples far behind the focal plane are
 /// mirrored (weight boosted) so silhouettes do not leak background.
 pub fn accumulate_ring(&mut self,ring:&[DofGatherData],foreground:bool,reversed_occlusion:bool){
  for &s in ring{let mut s=s;
   if foreground&&s.coc<-MIRRORING_MIN_DISTANCE{s.weight*=1.5;}
   if reversed_occlusion{s.occlusion=1.0-s.occlusion;}
   self.accumulate_sample(s);}}
 pub fn accumulate_center(&mut self,center:DofGatherData,foreground:bool,resolve:bool){
  let mut c=center;if foreground||resolve{c.weight*=2.0;}self.accumulate_sample(c);}
 pub fn resolve(&self)->(Vec4,f32){
  if self.weight_sum<=1e-8{return ([0.0;4],0.0);}
  let inv=1.0/self.weight_sum;
  ([self.color[0]*inv,self.color[1]*inv,self.color[2]*inv,self.color[3]*inv],
   self.occlusion*inv)}
}
pub fn dof_do_density_change(base_radius:f32,min_intersectable_radius:f32)->bool{
 base_radius>min_intersectable_radius*2.0}
/// Slight-focus gather: small fixed kernel, weights from CoC overlap.
pub fn dof_slight_focus_gather(samples:&[DofGatherData],center_coc:f32)->Vec4{
 let mut acc=Accumulator::default();
 for &s in samples{let mut s=s;
  s.weight*=dof_intersection_weight(s.coc,(s.coc-center_coc).abs(),0.5);
  acc.accumulate_sample(s);}
 acc.resolve().0}
#[cfg(test)] mod tests{use super::*;
 #[test] fn counts_grow(){let g=GatherGeometry{ring_count:4,ring_density:6,density_change_ring:2};
  assert!(g.total_sample_count()>g.total_sample_count_with_density_change());}
 #[test] fn resolve_normalises(){let mut a=Accumulator::default();
  a.accumulate_sample(DofGatherData{color:[2.0,0.0,0.0,1.0],coc:5.0,weight:0.5,occlusion:0.0});
  assert_eq!(a.resolve().0[0],2.0);}
 #[test] fn intersection_falls_off(){assert!(dof_intersection_weight(10.0,0.0,0.5)>
  dof_intersection_weight(10.0,20.0,0.5));}}
