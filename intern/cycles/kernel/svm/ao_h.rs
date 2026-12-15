
//! SVM ambient occlusion node: hemisphere ray sampling fraction unoccluded.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/ao.h";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written-partial: BVH scene intersection and branched RNG host-supplied via closure";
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

pub const FLAG_GLOBAL_RADIUS: i32 = 1;
pub const FLAG_INSIDE: i32 = 2;
pub const FLAG_ONLY_LOCAL: i32 = 4;
pub fn orthonormals(n:Vec3)->(Vec3,Vec3){let a=if n[2].abs()<0.999{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};let t=vnorm(vcross(a,n));(t,vcross(n,t))}
pub fn uniform_disk(rand:[f32;2])->[f32;2]{let a=2.0*rand[0]-1.0;let b=2.0*rand[1]-1.0;
 if a==0.0&&b==0.0{return [0.0;2];}
 let (r,phi)=if a*a>b*b{(a,std::f32::consts::FRAC_PI_4*(b/a))}else{(b,std::f32::consts::FRAC_PI_2-std::f32::consts::FRAC_PI_4*(a/b))};
 [r*phi.cos(),r*phi.sin()]}
/// intersect(dir, max_dist, only_local) -> true if occluded.
pub fn ao(normal:Vec3,mut max_dist:f32,num_samples:i32,flags:i32,global_radius:f32,has_object:bool,has_bvh:bool,
 rng:&dyn Fn(i32)->[f32;2],intersect:&dyn Fn(Vec3,f32,bool)->bool)->f32{
 if flags&FLAG_GLOBAL_RADIUS!=0{max_dist=global_radius;}
 if max_dist<=0.0||num_samples<1||!has_object||!has_bvh{return 1.0;}
 let n=if flags&FLAG_INSIDE!=0{vscale(normal,-1.0)}else{normal};
 let (t,b)=orthonormals(n);let mut unoccluded=0;
 for sample in 0..num_samples{let d=uniform_disk(rng(sample));
  let local=[d[0],d[1],(1.0-d[0]*d[0]-d[1]*d[1]).max(0.0).sqrt()];
  let dir=vadd(vadd(vscale(t,local[0]),vscale(b,local[1])),vscale(n,local[2]));
  if !intersect(dir,max_dist,flags&FLAG_ONLY_LOCAL!=0){unoccluded+=1;}}
 unoccluded as f32/num_samples as f32}
pub fn node(stack:&mut Stack,color:usize,distance:usize,normal:Vec3,num_samples:i32,flags:i32,global_radius:f32,
 rng:&dyn Fn(i32)->[f32;2],intersect:&dyn Fn(Vec3,f32,bool)->bool,out:Option<usize>){
 let f=ao(normal,load(stack,distance),num_samples,flags,global_radius,true,true,rng,intersect);
 store3(stack,out,vscale(load3(stack,color),f));}
#[cfg(test)] mod tests{use super::*;#[test]fn unoccluded(){let f=ao([0.0,0.0,1.0],1.0,8,0,0.0,true,true,&|_| [0.5,0.5],&|_,_,_|false);assert_eq!(f,1.0);
 let g=ao([0.0,0.0,1.0],0.0,8,0,0.0,true,true,&|_| [0.5,0.5],&|_,_,_|true);assert_eq!(g,1.0);}}
