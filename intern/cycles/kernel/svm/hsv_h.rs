
//! SVM HSV adjust node: hue shift, saturation/value scale, factor mix.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/hsv.h";
pub const ORIGINAL_LINES: u32 = 47;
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

pub fn rgb_to_hsv(c:Color)->Color{let mx=c[0].max(c[1]).max(c[2]);let mn=c[0].min(c[1]).min(c[2]);let d=mx-mn;
 let h=if d==0.0{0.0}else if mx==c[0]{((c[1]-c[2])/d).rem_euclid(6.0)}else if mx==c[1]{(c[2]-c[0])/d+2.0}else{(c[0]-c[1])/d+4.0};
 [h/6.0,if mx==0.0{0.0}else{d/mx},mx]}
pub fn hsv_to_rgb(c:Color)->Color{let h=c[0].rem_euclid(1.0)*6.0;let i=h.floor();let f=h-i;
 let p=c[2]*(1.0-c[1]);let q=c[2]*(1.0-c[1]*f);let t=c[2]*(1.0-c[1]*(1.0-f));
 match i as i32%6{0=>[c[2],t,p],1=>[q,c[2],p],2=>[p,c[2],t],3=>[p,q,c[2]],4=>[t,p,c[2]],_=>[c[2],p,q]}}
pub fn hsv_adjust(color:Color,fac:f32,hue:f32,sat_scale:f32,val:f32)->Color{
 let mut hsv=rgb_to_hsv(color);hsv[0]=(hsv[0]+hue+0.5).rem_euclid(1.0);hsv[1]=sat(hsv[1]*sat_scale);hsv[2]*=val;
 let out=hsv_to_rgb(hsv);vmax0([mixf(color[0],out[0],fac),mixf(color[1],out[1],fac),mixf(color[2],out[2],fac)])}
pub fn node(stack:&mut Stack,fac:usize,color:usize,hue:usize,sat_:usize,val:usize,out:Option<usize>){
 let c=hsv_adjust(load3(stack,color),load(stack,fac),load(stack,hue),load(stack,sat_),load(stack,val));store3(stack,out,c);}
#[cfg(test)] mod tests{use super::*;#[test]fn neutral(){let c=hsv_adjust([1.0,0.0,0.0],1.0,0.0,1.0,1.0);assert!((c[0]-1.0).abs()<1e-5);}}
