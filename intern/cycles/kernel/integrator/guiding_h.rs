//! Path guiding: RIS target, segment recording model, BSDF/phase guiding PDFs.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/guiding.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/guiding.h";
pub const ORIGINAL_LINES: u32 = 766;
pub const STATUS: &str = "written-partial: OpenPGL field/segment storage, RIS candidate generation in integrator";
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

pub const GUIDING_FLT_LARGE:f32=1.844e18;
pub const GUIDING_MAX_LIGHT_DISTANCE:f32=1e6;
#[derive(Clone,Copy,Debug,Default)]
pub struct GuidingRisSample{pub direction:V3,pub pdf:f32,pub target:f32,pub weight:f32}
pub fn is_guiding_valid(v:V3)->bool{v.iter().all(|x|x.is_finite()&&x.abs()<GUIDING_FLT_LARGE)}
pub fn clamp_guiding_position(p:V3)->V3{
  [clampf(p[0],-GUIDING_MAX_LIGHT_DISTANCE,GUIDING_MAX_LIGHT_DISTANCE),
   clampf(p[1],-GUIDING_MAX_LIGHT_DISTANCE,GUIDING_MAX_LIGHT_DISTANCE),
   clampf(p[2],-GUIDING_MAX_LIGHT_DISTANCE,GUIDING_MAX_LIGHT_DISTANCE)]}
/// RIS target: luminance of throughput-weighted radiance over pdf.
pub fn calculate_ris_target(radiance:V3,throughput:V3,pdf:f32)->Option<f32>{
  if pdf<=0.0||!is_guiding_valid(radiance){return None;}
  let lum=0.2126*radiance[0]*throughput[0]+0.7152*radiance[1]*throughput[1]+0.0722*radiance[2]*throughput[2];
  Some((lum/pdf).min(GUIDING_FLT_LARGE))}
pub fn ris_weight(target:f32,pdf:f32,num_candidates:usize)->f32{
  if pdf<=0.0||num_candidates==0{0.0}else{target/(pdf*num_candidates as f32)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SegmentKind{Surface,Bssrdf,Volume,LightSurface,Background}
#[derive(Clone,Copy,Debug,Default)]
pub struct PathSegment{pub kind:Option<SegmentKind>,pub position:V3,pub direction:V3,
 pub radiance:V3,pub pdf:f32,pub continuation_probability:f32,pub is_emission:bool}
#[derive(Clone,Debug,Default)]
pub struct GuidingRecorder{pub segments:Vec<PathSegment>,pub max_segments:usize}
impl GuidingRecorder{
  pub fn new(max_segments:usize)->Self{Self{segments:Vec::new(),max_segments}}
  pub fn has_next_segment(&self)->bool{self.segments.len()<self.max_segments}
  fn record(&mut self,kind:SegmentKind,p:V3,d:V3,radiance:V3,pdf:f32,emission:bool)->bool{
    if !self.has_next_segment()||!is_guiding_valid(p){return false;}
    self.segments.push(PathSegment{kind:Some(kind),position:clamp_guiding_position(p),
      direction:v3_norm(d),radiance,pdf,continuation_probability:1.0,is_emission:emission});true}
  pub fn record_surface(&mut self,p:V3,d:V3,r:V3,pdf:f32)->bool{self.record(SegmentKind::Surface,p,d,r,pdf,false)}
  pub fn record_surface_emission(&mut self,p:V3,d:V3,r:V3)->bool{self.record(SegmentKind::Surface,p,d,r,1.0,true)}
  pub fn record_bssrdf(&mut self,p:V3,d:V3,r:V3,pdf:f32)->bool{self.record(SegmentKind::Bssrdf,p,d,r,pdf,false)}
  pub fn record_volume(&mut self,p:V3,d:V3,r:V3,pdf:f32)->bool{self.record(SegmentKind::Volume,p,d,r,pdf,false)}
  pub fn record_volume_emission(&mut self,p:V3,d:V3,r:V3)->bool{self.record(SegmentKind::Volume,p,d,r,1.0,true)}
  pub fn record_light_surface(&mut self,p:V3,d:V3,r:V3)->bool{self.record(SegmentKind::LightSurface,p,d,r,1.0,true)}
  pub fn record_background(&mut self,d:V3,r:V3)->bool{self.record(SegmentKind::Background,[0.0;3],d,r,1.0,true)}
  pub fn record_direct_light(&mut self,p:V3,d:V3,r:V3,pdf:f32)->bool{self.record(SegmentKind::LightSurface,p,d,r,pdf,true)}
  pub fn set_continuation_probability(&mut self,prob:f32){
    if let Some(s)=self.segments.last_mut(){s.continuation_probability=clampf(prob,0.0,1.0);}}}
/// Mixture PDF between BSDF sampling and the guiding distribution.
pub fn guiding_mixture_pdf(bsdf_pdf:f32,guiding_pdf:f32,guiding_probability:f32)->f32{
  let g=clampf(guiding_probability,0.0,1.0);
  bsdf_pdf*(1.0-g)+guiding_pdf*g}
pub fn guiding_bsdf_pdf(bsdf_pdf:f32,guiding_pdf:f32,prob:f32)->f32{guiding_mixture_pdf(bsdf_pdf,guiding_pdf,prob)}
pub fn guiding_phase_pdf(phase_pdf:f32,guiding_pdf:f32,prob:f32)->f32{guiding_mixture_pdf(phase_pdf,guiding_pdf,prob)}
pub fn surface_incoming_radiance_pdf(guiding_pdf:f32,cos_theta:f32)->f32{
  if cos_theta<=0.0{0.0}else{guiding_pdf*cos_theta}}
pub fn debug_pass_values(rec:&GuidingRecorder)->(f32,f32){
  (rec.segments.len()as f32,rec.segments.iter().map(|s|average3(s.radiance)).sum())}
#[cfg(test)]mod tests{use super::*;
#[test]fn guiding(){assert_eq!(GUIDING_MAX_LIGHT_DISTANCE,1e6);
let t=calculate_ris_target([1.0,1.0,1.0],[1.0,1.0,1.0],0.5).unwrap();assert!((t-2.0).abs()<1e-5);
let mut r=GuidingRecorder::new(2);
assert!(r.record_surface([0.0;3],[0.0,0.0,1.0],[1.0;3],0.5));
assert!(r.record_background([0.0,1.0,0.0],[0.5;3]));assert!(!r.has_next_segment());
assert!(!r.record_volume([0.0;3],[0.0,0.0,1.0],[1.0;3],0.5));
assert!((guiding_mixture_pdf(1.0,3.0,0.5)-2.0).abs()<1e-6);}}
