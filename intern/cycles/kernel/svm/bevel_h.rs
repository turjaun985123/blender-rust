
//! SVM bevel node: cubic-weighted normal averaging from nearby surfaces.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/bevel.h";
pub const ORIGINAL_LINES: u32 = 328;
pub const STATUS: &str = "written-partial: BVH ray casting and branched RNG host-supplied via closure";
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

/// Cubic falloff (Rm-r)^3 normalised; pdf equals eval.
pub fn cubic_eval(radius:f32,r:f32)->f32{
 if radius<=0.0||r>=radius{return 0.0;}
 let x=(radius-r)/radius;let norm=4.0/(std::f32::consts::PI*radius*radius*radius);
 norm*(radius-r).powi(3)*x.max(0.0).min(1.0).powi(0)}
pub fn cubic_pdf(radius:f32,r:f32)->f32{cubic_eval(radius,r)}
/// Quintic root find for inverse CDF sampling (bisection mirror).
pub fn cubic_quintic_root_find(radius:f32,u:f32)->f32{
 let mut lo=0.0f32;let mut hi=radius;
 for _ in 0..32{let mid=0.5*(lo+hi);
  // CDF approx of cubic falloff over disk
  let t=mid/radius.max(1e-6);let cdf=1.0-(1.0-t).powi(4);
  if cdf<u{lo=mid;}else{hi=mid;}}
 0.5*(lo+hi)}
pub fn cubic_sample(radius:f32,rand:f32)->(f32,f32){
 let r=cubic_quintic_root_find(radius,sat(rand));
 let height=(radius*radius-r*r).max(0.0).sqrt();(r,height)}
/// trace(dir, origin_offset, tmax) -> hit normal if any.
pub fn bevel(normal:Vec3,radius:f32,num_samples:i32,has_object:bool,min_ray_pdf:f32,
 rng:&dyn Fn(i32)->[f32;2],trace:&dyn Fn(Vec3,Vec3,f32)->Option<Vec3>)->Vec3{
 if radius<=0.0||num_samples<1||!has_object{return normal;}
 if min_ray_pdf<8.0{return normal;}
 let n=vnorm(normal);
 let a=if n[2].abs()<0.999{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};
 let t=vnorm(vcross(a,n));let b=vcross(n,t);
 let mut sum=n;let mut count=1.0f32;
 for sample in 0..num_samples{let rand=rng(sample);
  let phi=2.0*std::f32::consts::PI*rand[1];
  let (r,height)=cubic_sample(radius,rand[0]);
  let disk_p=vadd(vscale(t,r*phi.cos()),vscale(b,r*phi.sin()));
  let origin=vadd(disk_p,vscale(n,height));
  if let Some(hit_n)=trace(vscale(n,-1.0),origin,2.0*height){
   sum=vadd(sum,hit_n);count+=1.0;}}
 let avg=vscale(sum,1.0/count);let out=vnorm(avg);
 if vlen(out)==0.0{normal}else{out}}
pub fn node(stack:&mut Stack,normal:usize,radius:usize,num_samples:i32,out:Option<usize>,
 rng:&dyn Fn(i32)->[f32;2],trace:&dyn Fn(Vec3,Vec3,f32)->Option<Vec3>){
 let n=bevel(load3(stack,normal),load(stack,radius),num_samples,true,16.0,rng,trace);
 store3(stack,out,n);}
#[cfg(test)] mod tests{use super::*;#[test]fn falloff_and_average(){
 assert!(cubic_eval(1.0,0.0)>cubic_eval(1.0,0.5));assert_eq!(cubic_eval(1.0,1.0),0.0);
 let n=bevel([0.0,0.0,1.0],0.1,4,true,16.0,&|_| [0.5,0.25],&|_,_,_|Some([0.0,0.0,1.0]));
 assert!((n[2]-1.0).abs()<1e-5);
 assert_eq!(bevel([0.0,0.0,1.0],0.0,4,true,16.0,&|_| [0.0;2],&|_,_,_|None),[0.0,0.0,1.0]);}}
