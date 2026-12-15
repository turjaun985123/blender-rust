
//! SVM displacement/bump nodes: set bump, displacement, vector displacement.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/displace.h";
pub const ORIGINAL_LINES: u32 = 193;
pub const STATUS: &str = "written-partial: object-space transforms and tangent attribute host-supplied";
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

/// Bump normal from height centre/dx/dy and position differentials.
pub fn set_bump(normal_in:Vec3,dp_dx:Vec3,dp_dy:Vec3,h_c:f32,h_x:f32,h_y:f32,
 strength_in:f32,scale_in:f32,invert:bool,bump_filter_width:f32)->Vec3{
 let rx=vcross(dp_dy,normal_in);let ry=vcross(normal_in,dp_dx);
 let det=vdot(dp_dx,rx);
 let surfgrad=vadd(vscale(rx,h_x-h_c),vscale(ry,h_y-h_c));
 let absdet=det.abs();let mut scale=scale_in;if invert{scale*=-1.0;}
 let strength=strength_in.max(0.0);
 let sign=if det>0.0{1.0}else if det<0.0{-1.0}else{0.0};
 let out=vnorm(vsub(vscale(normal_in,bump_filter_width*absdet),vscale(surfgrad,scale*sign)));
 if vlen(out)==0.0{normal_in}else{vnorm(vadd(vscale(out,strength),vscale(normal_in,1.0-strength)))}}
pub fn set_displacement(p:Vec3,dp:Vec3)->Vec3{vadd(p,dp)}
pub fn displacement(height:f32,midlevel:f32,scale:f32,normal:Vec3)->Vec3{
 vscale(normal,(height-midlevel)*scale)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Space{Tangent,Object,World}
pub fn vector_displacement(vector:Vec3,midlevel:f32,scale:f32,space:Space,
 normal:Vec3,tangent:Option<Vec3>,dpdu:Vec3,tangent_sign:Option<f32>)->Vec3{
 let dp=vscale(vsub(vector,[midlevel;3]),scale);
 if space==Space::Tangent{
  let t=vnorm(tangent.unwrap_or(dpdu));
  let mut bitangent=vnorm(vcross(normal,t));
  if let Some(s)=tangent_sign{bitangent=vscale(bitangent,s);}
  vadd(vadd(vscale(t,dp[0]),vscale(normal,dp[1])),vscale(bitangent,dp[2]))}
 else{dp}}
pub fn node_displacement(stack:&mut Stack,height:usize,midlevel:usize,scale:usize,normal:Vec3,out:Option<usize>){
 let dp=displacement(load(stack,height),load(stack,midlevel),load(stack,scale),normal);
 store3(stack,out,dp);}
#[cfg(test)] mod tests{use super::*;#[test]fn disp(){
 assert_eq!(displacement(1.0,0.5,2.0,[0.0,0.0,1.0]),[0.0,0.0,1.0]);
 let n=set_bump([0.0,0.0,1.0],[1.0,0.0,0.0],[0.0,1.0,0.0],0.0,0.0,0.0,1.0,1.0,false,0.1);
 assert!((n[2]-1.0).abs()<1e-5);
 assert_eq!(vector_displacement([1.0,0.0,0.0],0.0,1.0,Space::Tangent,[0.0,0.0,1.0],Some([1.0,0.0,0.0]),[1.0,0.0,0.0],None),[1.0,0.0,0.0]);}}
