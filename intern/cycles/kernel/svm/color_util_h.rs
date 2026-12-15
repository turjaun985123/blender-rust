
//! SVM colour blend modes (mix node core) and brightness/contrast.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/color_util.h";
pub const ORIGINAL_LINES: u32 = 409;
pub const STATUS: &str = "written";
pub type Vec3 = [f32; 3];
pub type Color = [f32; 3];
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { if lo <= hi { x.clamp(lo, hi) } else { x.clamp(hi, lo) } }
pub fn sat(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn safe_div(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vmul(a: Vec3, b: Vec3) -> Vec3 { [a[0]*b[0], a[1]*b[1], a[2]*b[2]] }
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l > 0.0 { vscale(a, 1.0/l) } else { [0.0;3] } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn vmax0(a: Vec3) -> Vec3 { [a[0].max(0.0), a[1].max(0.0), a[2].max(0.0)] }
pub fn hash_u32(mut x: u32) -> u32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; x }
pub fn hash_f32(x: u32) -> f32 { (hash_u32(x) >> 8) as f32 * (1.0/16_777_216.0) }
/// Closure stand-in: kind tag plus linear weight (colour already folded in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closure { pub kind: &'static str, pub weight: Color }
impl Closure { pub fn new(kind: &'static str, weight: Color) -> Self { Self { kind, weight } } }
/// OSL node descriptor (own words): socket names only.
#[derive(Clone, Copy, Debug)]
pub struct ShaderDesc { pub name: &'static str, pub inputs: &'static [&'static str], pub outputs: &'static [&'static str] }
pub type Stack=Vec<f32>;
pub fn load(s:&Stack,o:usize)->f32{s.get(o).copied().unwrap_or(0.0)}
pub fn load3(s:&Stack,o:usize)->Vec3{[load(s,o),load(s,o+1),load(s,o+2)]}
pub fn store(s:&mut Stack,o:Option<usize>,v:f32){if let Some(o)=o{if o>=s.len(){s.resize(o+1,0.0);}s[o]=v;}}
pub fn store3(s:&mut Stack,o:Option<usize>,v:Vec3){if let Some(o)=o{store(s,Some(o),v[0]);store(s,Some(o+1),v[1]);store(s,Some(o+2),v[2]);}}

fn blend1(t:f32,a:f32,b:f32)->f32{mixf(a,b,t)}
fn map_blend(t:f32,c1:Color,c2:Color,f:fn(f32,f32)->f32)->Color{
 [blend1(t,c1[0],f(c1[0],c2[0])),blend1(t,c1[1],f(c1[1],c2[1])),blend1(t,c1[2],f(c1[2],c2[2]))]}
pub fn mix_blend(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|_a,b|b)}
pub fn mix_add(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|a+b)}
pub fn mix_mul(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|a*b)}
pub fn mix_screen(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|1.0-(1.0-a)*(1.0-b))}
pub fn mix_overlay(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|if a<0.5{2.0*a*b}else{1.0-2.0*(1.0-a)*(1.0-b)})}
pub fn mix_sub(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|a-b)}
pub fn mix_div(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|if b!=0.0{a/b}else{0.0})}
pub fn mix_diff(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|(a-b).abs())}
pub fn mix_exclusion(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|a+b-2.0*a*b)}
pub fn mix_dark(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,f32::min)}
pub fn mix_light(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,f32::max)}
pub fn mix_dodge(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|if b<1.0{a/(1.0-b)}else{1.0})}
pub fn mix_burn(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|if b>0.0{1.0-(1.0-a)/b}else{0.0})}
pub fn rgb_to_hsv(c:Color)->Color{let mx=c[0].max(c[1]).max(c[2]);let mn=c[0].min(c[1]).min(c[2]);let d=mx-mn;
 let h=if d==0.0{0.0}else if mx==c[0]{((c[1]-c[2])/d).rem_euclid(6.0)}else if mx==c[1]{(c[2]-c[0])/d+2.0}else{(c[0]-c[1])/d+4.0};
 [h/6.0,if mx==0.0{0.0}else{d/mx},mx]}
pub fn hsv_to_rgb(c:Color)->Color{let h=c[0].rem_euclid(1.0)*6.0;let i=h.floor() as i32%6;let f=h-h.floor();
 let p=c[2]*(1.0-c[1]);let q=c[2]*(1.0-c[1]*f);let tt=c[2]*(1.0-c[1]*(1.0-f));
 match i{0=>[c[2],tt,p],1=>[q,c[2],p],2=>[p,c[2],tt],3=>[p,q,c[2]],4=>[tt,p,c[2]],_=>[c[2],p,q]}}
fn hsv_mix(t:f32,c1:Color,c2:Color,channel:usize)->Color{
 let a=rgb_to_hsv(c1);let b=rgb_to_hsv(c2);let mut hsv=a;hsv[channel]=b[channel];
 let out=hsv_to_rgb(hsv);[blend1(t,c1[0],out[0]),blend1(t,c1[1],out[1]),blend1(t,c1[2],out[2])]}
pub fn mix_hue(t:f32,c1:Color,c2:Color)->Color{hsv_mix(t,c1,c2,0)}
pub fn mix_sat(t:f32,c1:Color,c2:Color)->Color{hsv_mix(t,c1,c2,1)}
pub fn mix_val(t:f32,c1:Color,c2:Color)->Color{hsv_mix(t,c1,c2,2)}
pub fn mix_color_mode(t:f32,c1:Color,c2:Color)->Color{let a=rgb_to_hsv(c1);let b=rgb_to_hsv(c2);
 let out=hsv_to_rgb([b[0],b[1],a[2]]);[blend1(t,c1[0],out[0]),blend1(t,c1[1],out[1]),blend1(t,c1[2],out[2])]}
pub fn mix_soft(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|
 if b<0.5{a-(1.0-2.0*b)*a*(1.0-a)}else{a+(2.0*b-1.0)*(a.sqrt()-a)})}
pub fn mix_linear(t:f32,c1:Color,c2:Color)->Color{map_blend(t,c1,c2,|a,b|a+2.0*b-1.0)}
pub fn mix_clamp(c:Color)->Color{[sat(c[0]),sat(c[1]),sat(c[2])]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MixType{Blend,Add,Mul,Screen,Overlay,Sub,Div,Diff,Exclusion,Dark,Light,Dodge,Burn,Hue,Sat,Val,Color,Soft,Linear}
pub fn mix(t:MixType,fac:f32,c1:Color,c2:Color)->Color{match t{
 MixType::Blend=>mix_blend(fac,c1,c2),MixType::Add=>mix_add(fac,c1,c2),MixType::Mul=>mix_mul(fac,c1,c2),
 MixType::Screen=>mix_screen(fac,c1,c2),MixType::Overlay=>mix_overlay(fac,c1,c2),MixType::Sub=>mix_sub(fac,c1,c2),
 MixType::Div=>mix_div(fac,c1,c2),MixType::Diff=>mix_diff(fac,c1,c2),MixType::Exclusion=>mix_exclusion(fac,c1,c2),
 MixType::Dark=>mix_dark(fac,c1,c2),MixType::Light=>mix_light(fac,c1,c2),MixType::Dodge=>mix_dodge(fac,c1,c2),
 MixType::Burn=>mix_burn(fac,c1,c2),MixType::Hue=>mix_hue(fac,c1,c2),MixType::Sat=>mix_sat(fac,c1,c2),
 MixType::Val=>mix_val(fac,c1,c2),MixType::Color=>mix_color_mode(fac,c1,c2),
 MixType::Soft=>mix_soft(fac,c1,c2),MixType::Linear=>mix_linear(fac,c1,c2)}}
pub fn mix_clamped_factor(t:MixType,fac:f32,c1:Color,c2:Color)->Color{mix(t,sat(fac),c1,c2)}
pub fn brightness_contrast(color:Color,brightness:f32,contrast:f32)->Color{
 let a=1.0+contrast;let b=brightness-contrast*0.5;
 [(a*color[0]+b).max(0.0),(a*color[1]+b).max(0.0),(a*color[2]+b).max(0.0)]}
#[cfg(test)] mod tests{use super::*;#[test]fn modes(){
 assert_eq!(mix(MixType::Blend,0.5,[0.0;3],[1.0;3]),[0.5;3]);
 assert_eq!(mix(MixType::Mul,1.0,[0.5;3],[0.5;3]),[0.25;3]);
 assert_eq!(mix(MixType::Screen,1.0,[0.5;3],[0.5;3]),[0.75;3]);
 assert_eq!(mix_clamp([2.0,-1.0,0.5]),[1.0,0.0,0.5]);}}
