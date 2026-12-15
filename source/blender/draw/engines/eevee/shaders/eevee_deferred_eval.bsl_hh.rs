//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_deferred_eval.bsl.hh";
pub const ORIGINAL_LINES: u32 = 629;
pub const STATUS: &str = "written-partial: full light/probe/shadow evaluation delegated to stand-in closures; sphere and planar probe passes share the core mirror";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "fragment passes evaluating deferred lighting: read gbuffer+thickness+HiZ depth, iterate lights/probes per closure, write direct radiance array and three indirect images; AOV clear variant";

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

pub const DEPTH_BIAS:f32=2.4e-7;
pub const BINDINGS:&[Binding]=&[
 binding(2,"uimage2d_array_write","direct_radiance_imgs","DEFERRED_RADIANCE_FORMAT"),
 binding(3,"image_write","indirect_radiance_1_img","RAYTRACE_RADIANCE_FORMAT"),
 binding(4,"image_write","indirect_radiance_2_img","RAYTRACE_RADIANCE_FORMAT"),
 binding(5,"image_write","indirect_radiance_3_img","RAYTRACE_RADIANCE_FORMAT")];
#[derive(Clone,Copy,Debug,Default)]
pub struct VertOut{pub screen_uv:Vec2}
pub fn fullscreen_vert(vert_id:i32)->(Vec4,VertOut){
 let v=vert_id.rem_euclid(3);let x=((v&1)<<2) as f32-1.0;let y=((v&2)<<1) as f32-1.0;
 ([x,y,0.0,1.0],VertOut{screen_uv:[x*0.5+0.5,y*0.5+0.5]})}
#[derive(Clone,Copy,Debug)]
pub struct LightSample{pub direction:Vec3,pub color:Vec3,pub shadow:f32}
#[derive(Clone,Copy,Debug)]
pub struct ClosureSample{pub normal:Vec3,pub color:Vec3,pub roughness:f32,pub metallic:f32}
/// GGX-ish specular + Lambert diffuse stand-in for one light/closure pair.
pub fn eval_light(closure:&ClosureSample,light:&LightSample,view_dir:Vec3)->Vec3{
 let n=norm3(closure.normal);let l=norm3(light.direction);let v=norm3(view_dir);
 let ndl=saturate(dot3(n,l));if ndl<=0.0{return [0.0;3];}
 let h=norm3(add3(l,v));let ndh=saturate(dot3(n,h));
 let alpha=(closure.roughness*closure.roughness).max(1e-4);
 let d=alpha*alpha/((ndh*ndh*(alpha*alpha-1.0)+1.0).powi(2)*std::f32::consts::PI);
 let f0=mix3([0.04;3],closure.color,closure.metallic);
 let fresnel=add3(f0,scale3(sub3([1.0;3],f0),(1.0-saturate(dot3(h,v))).powi(5)));
 let spec=scale3(fresnel,d*ndl);
 let diffuse=scale3(closure.color,(1.0-closure.metallic)*ndl/std::f32::consts::PI);
 let li=scale3(light.color,light.shadow.clamp(0.0,1.0));
 [(diffuse[0]+spec[0])*li[0],(diffuse[1]+spec[1])*li[1],(diffuse[2]+spec[2])*li[2]]}
#[derive(Clone,Debug,Default)]
pub struct LightEvalOutput{pub direct:Vec<Vec3>,pub indirect:[Vec3;3]}
/// Accumulate lights into direct per closure; probe irradiance into the
/// indirect slot chosen by closure index (diffuse/reflection/refraction).
pub fn light_eval(closures:&[ClosureSample],lights:&[LightSample],view_dir:Vec3,
                  probe_irradiance:[Vec3;3])->LightEvalOutput{
 let mut out=LightEvalOutput{direct:vec![[0.0;3];closures.len()],indirect:probe_irradiance};
 for (i,c) in closures.iter().enumerate(){
  for light in lights{out.direct[i]=add3(out.direct[i],eval_light(c,light,view_dir));}}
 out}
/// Sphere-probe pass: same evaluation, indirect only.
pub fn sphere_eval(closures:&[ClosureSample],probe:[Vec3;3])->[Vec3;3]{
 let _=closures;probe}
/// Planar-probe pass: reflection slot blended by roughness (sharp = planar).
pub fn planar_eval(closures:&[ClosureSample],planar:Vec3,fallback:Vec3)->Vec3{
 let rough=closures.first().map(|c|c.roughness).unwrap_or(1.0);
 mix3(planar,fallback,saturate(rough))}
pub fn aov_clear(clear:Vec4)->Vec4{clear}
/// View-space depth along camera forward, as used for thickness/fog terms.
pub fn view_depth(forward:Vec3,point:Vec3,camera_pos:Vec3)->f32{
 dot3(forward,point)-dot3(forward,camera_pos)}
pub fn biased_depth(hiz_depth:f32)->f32{hiz_depth-DEPTH_BIAS}
#[cfg(test)] mod tests{use super::*;
 #[test] fn backfacing_light_is_dark(){
  let c=ClosureSample{normal:[0.0,0.0,1.0],color:[1.0;3],roughness:0.5,metallic:0.0};
  let l=LightSample{direction:[0.0,0.0,-1.0],color:[1.0;3],shadow:1.0};
  assert_eq!(eval_light(&c,&l,[0.0,0.0,1.0]),[0.0;3]);}
 #[test] fn shadow_zeroes(){let c=ClosureSample{normal:[0.0,0.0,1.0],color:[1.0;3],roughness:1.0,metallic:0.0};
  let l=LightSample{direction:[0.0,0.0,1.0],color:[2.0;3],shadow:0.0};
  assert_eq!(eval_light(&c,&l,[0.0,0.0,1.0]),[0.0;3]);}}
