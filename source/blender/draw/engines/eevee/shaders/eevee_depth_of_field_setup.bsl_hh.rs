//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_setup.bsl.hh";
pub const ORIGINAL_LINES: u32 = 821;
pub const STATUS: &str = "written-partial: shared-memory cache layouts and exact history reprojection simplified to weighting/rejection mirrors";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "compute setup family: initial colour/CoC from depth, temporal stabilisation with history and velocity, downsample mips, and reduce pass computing scatter rejection weights";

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
 binding(0,"uniform","dof_buf","DepthOfFieldData"),
 binding(0,"sampler2d","color_tx","float"),binding(1,"sampler2d_depth","depth_tx","depth"),
 binding(0,"image_write","out_color_img","SFLOAT_16_16_16_16"),
 binding(1,"image_write","out_coc_img","SFLOAT_16")];
pub fn weighted_sum_array(val:[Vec4;4],weights:Vec4)->Vec4{
 let mut o=[0.0;4];for i in 0..4{for c in 0..4{o[c]+=val[i][c]*weights[i];}}o}
/// Setup: CoC from depth, colour premultiplied by HDR weight.
pub fn setup_sample(color:Vec4,view_depth:f32,focus:f32,coc_scale:f32,max_coc:f32)->(Vec4,f32){
 let coc=if view_depth<=1e-6{-max_coc}
  else{((view_depth-focus)/view_depth*coc_scale).clamp(-max_coc,max_coc)};
 let luma=color[0]*0.2126+color[1]*0.7152+color[2]*0.0722;
 let w=1.0/(1.0+luma.max(0.0));
 ([color[0]*w,color[1]*w,color[2]*w,w],coc)}
#[derive(Clone,Copy,Debug,Default)]
pub struct DofSample{pub color:Vec4,pub coc:f32}
#[derive(Clone,Copy,Debug)]
pub struct NeighborhoodMinMax{pub min_coc:f32,pub max_coc:f32,pub min_color:Vec4,pub max_color:Vec4}
pub fn neighborhood_min_max(samples:&[DofSample])->NeighborhoodMinMax{
 let mut r=NeighborhoodMinMax{min_coc:f32::MAX,max_coc:f32::MIN,
  min_color:[f32::MAX;4],max_color:[f32::MIN;4]};
 for s in samples{r.min_coc=r.min_coc.min(s.coc);r.max_coc=r.max_coc.max(s.coc);
  for i in 0..4{r.min_color[i]=r.min_color[i].min(s.color[i]);
   r.max_color[i]=r.max_color[i].max(s.color[i]);}}
 r}
pub fn luma_weight(luma:f32)->f32{1.0/(1.0+luma.max(0.0))}
pub fn bilateral_weight(reference_coc:f32,sample_coc:f32)->f32{
 let d=(reference_coc-sample_coc)*0.25;(-d*d).exp()}
/// History blend factor: less history where motion is large or CoC changed.
pub fn history_blend_factor(motion_px:f32,coc_delta:f32,base:f32)->f32{
 saturate(base/(1.0+motion_px*0.5+coc_delta.abs()*0.25))}
pub fn stabilize(current:DofSample,history:DofSample,motion_px:f32)->DofSample{
 let t=history_blend_factor(motion_px,current.coc-history.coc,0.9);
 let mut color=[0.0;4];
 for i in 0..4{color[i]=mix(current.color[i],history.color[i],t);}
 DofSample{color,coc:mix(current.coc,history.coc,t)}}
/// 2x2 downsample with bilateral CoC weights; CoC picks largest magnitude.
pub fn downsample(samples:[DofSample;4])->DofSample{
 let coc=samples.into_iter().fold(0.0f32,|a,s|if s.coc.abs()>a.abs(){s.coc}else{a});
 let mut w=[0.0;4];let mut sum=0.0;
 for i in 0..4{w[i]=bilateral_weight(coc,samples[i].coc);sum+=w[i];}
 if sum>1e-8{for i in 0..4{w[i]/=sum;}}
 DofSample{color:weighted_sum_array(
  [samples[0].color,samples[1].color,samples[2].color,samples[3].color],w),coc}}
pub fn fast_luma(color:Vec3)->f32{color[0]*0.2126+color[1]*0.7152+color[2]*0.0722}
/// Scatter rejection terms from the reduce pass (each 0..1, 1 = reject).
pub fn scatter_neighborhood_rejection(color:Vec3,neighborhood_luma:f32)->f32{
 saturate((fast_luma(color)-neighborhood_luma-0.7).max(0.0))}
pub fn scatter_screen_border_rejection(coc:f32,texel:IVec2,extent:IVec2)->f32{
 let margin=coc.abs();
 let d=(texel[0].min(texel[1]).min(extent[0]-1-texel[0]).min(extent[1]-1-texel[1])) as f32;
 saturate((margin-d)/(margin*0.1).max(1e-6))}
pub fn scatter_luminosity_rejection(color:Vec3)->f32{saturate(fast_luma(color)-1.0)}
pub fn scatter_coc_radius_rejection(coc:f32,max_radius:f32)->f32{
 saturate((coc.abs()-max_radius)*0.3)}
pub fn scatter_accept_weight(color:Vec3,coc:f32,texel:IVec2,extent:IVec2,
                             neighborhood_luma:f32,max_radius:f32)->f32{
 1.0-scatter_neighborhood_rejection(color,neighborhood_luma)
   .max(scatter_screen_border_rejection(coc,texel,extent))
   .max(scatter_luminosity_rejection(color))
   .max(scatter_coc_radius_rejection(coc,max_radius))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn coc_signs(){assert!(setup_sample([0.0;4],2.0,5.0,100.0,50.0).1<0.0);
  assert!(setup_sample([0.0;4],10.0,5.0,100.0,50.0).1>0.0);}
 #[test] fn motion_reduces_history(){assert!(history_blend_factor(10.0,0.0,0.9)<
  history_blend_factor(0.0,0.0,0.9));}
 #[test] fn downsample_picks_coc(){let s=[DofSample{color:[1.0;4],coc:2.0},
  DofSample{color:[0.0;4],coc:-9.0},DofSample{color:[0.0;4],coc:1.0},
  DofSample{color:[0.0;4],coc:0.0}];assert_eq!(downsample(s).coc,-9.0);}}
