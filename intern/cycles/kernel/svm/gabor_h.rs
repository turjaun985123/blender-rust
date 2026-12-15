
//! SVM Gabor noise texture: 2D/3D anisotropic Gabor kernels over cell impulses.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/gabor.h";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str = "written-partial: exact impulse hash sequence and std-dev normalisation approximated";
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

pub fn gabor_kernel_2d(position:[f32;2],frequency:f32,orientation:f32)->[f32;2]{
 let dir=[frequency*orientation.cos(),frequency*orientation.sin()];
 let angle=2.0*std::f32::consts::PI*(position[0]*dir[0]+position[1]*dir[1]);
 let r2=position[0]*position[0]+position[1]*position[1];
 let window=(-std::f32::consts::PI*r2).exp();
 [window*angle.cos(),window*angle.sin()]}
pub fn gabor_std_dev_2d()->f32{0.5}
pub fn gabor_std_dev_3d()->f32{0.5}
fn hash_cell(cell:&[i32],salt:u32)->f32{let mut h=salt;for c in cell{h^=*c as u32;h=h.wrapping_mul(16777619);}hash_f32(h)}
pub fn gabor_noise_2d(position:[f32;2],frequency:f32,isotropy:f32,base_orientation:f32)->[f32;2]{
 let cell=[position[0].floor() as i32,position[1].floor() as i32];
 let mut noise=[0.0;2];let impulses=8;
 for dy in -1..=1{for dx in -1..=1{let c=[cell[0]+dx,cell[1]+dy];
  for i in 0..impulses{
   let random_orientation=(hash_cell(&c,(i*3) as u32)-0.5)*std::f32::consts::PI;
   let orientation=base_orientation+random_orientation*isotropy;
   let center=[c[0] as f32+hash_cell(&c,(i*3+1) as u32),c[1] as f32+hash_cell(&c,(i*3+2) as u32)];
   let local=[position[0]-center[0],position[1]-center[1]];
   if local[0]*local[0]+local[1]*local[1]>=1.0{continue;}
   let weight=if hash_cell(&c,(i*7+5) as u32)<0.5{-1.0}else{1.0};
   let k=gabor_kernel_2d(local,frequency,orientation);
   noise[0]+=weight*k[0];noise[1]+=weight*k[1];}}}
 [noise[0]/gabor_std_dev_2d()/8.0,noise[1]/gabor_std_dev_2d()/8.0]}
pub fn orientation_3d(inclination:f32,azimuth:f32)->Vec3{
 [inclination.sin()*azimuth.cos(),inclination.sin()*azimuth.sin(),inclination.cos()]}
pub fn gabor_kernel_3d(position:Vec3,frequency:f32,orientation:Vec3)->[f32;2]{
 let angle=2.0*std::f32::consts::PI*frequency*vdot(position,orientation);
 let window=(-std::f32::consts::PI*vdot(position,position)).exp();
 [window*angle.cos(),window*angle.sin()]}
pub fn gabor_noise_3d(position:Vec3,frequency:f32,isotropy:f32,base_orientation:Vec3)->[f32;2]{
 let cell=[position[0].floor() as i32,position[1].floor() as i32,position[2].floor() as i32];
 let mut noise=[0.0;2];
 for dz in -1..=1{for dy in -1..=1{for dx in -1..=1{let c=[cell[0]+dx,cell[1]+dy,cell[2]+dz];
  for i in 0..4{
   let incl=(hash_cell(&c,(i*3) as u32)-0.5)*std::f32::consts::PI*isotropy;
   let azim=(hash_cell(&c,(i*3+1) as u32)-0.5)*2.0*std::f32::consts::PI*isotropy;
   let rand_dir=orientation_3d(std::f32::consts::FRAC_PI_2+incl,azim);
   let orient=vnorm(vadd(vscale(base_orientation,1.0-isotropy),vscale(rand_dir,isotropy)));
   let center=[c[0] as f32+hash_cell(&c,(i*5+2) as u32),c[1] as f32+hash_cell(&c,(i*5+3) as u32),c[2] as f32+hash_cell(&c,(i*5+4) as u32)];
   let local=vsub(position,center);
   if vdot(local,local)>=1.0{continue;}
   let weight=if hash_cell(&c,(i*7+6) as u32)<0.5{-1.0}else{1.0};
   let k=gabor_kernel_3d(local,frequency,orient);
   noise[0]+=weight*k[0];noise[1]+=weight*k[1];}}}}
 [noise[0]/16.0,noise[1]/16.0]}
/// Node: isotropy = 1 - clamp(anisotropy), frequency floored at 0.001.
pub fn node(stack:&mut Stack,co:usize,scale:usize,frequency:usize,anisotropy:usize,
 orientation:Vec3,is_3d:bool,value_out:Option<usize>,phase_out:Option<usize>){
 let scaled=vscale(load3(stack,co),load(stack,scale));
 let freq=load(stack,frequency).max(0.001);
 let isotropy=1.0-clampf(load(stack,anisotropy),0.0,1.0);
 let base_angle=orientation[1].atan2(orientation[0]);
 let n=if is_3d{gabor_noise_3d(scaled,freq,isotropy,vnorm(orientation))}
  else{gabor_noise_2d([scaled[0],scaled[1]],freq,isotropy,base_angle)};
 store(stack,value_out,0.5+0.5*n[0]);store(stack,phase_out,n[1].atan2(n[0]));}
#[cfg(test)] mod tests{use super::*;#[test]fn finite(){
 let n=gabor_noise_2d([0.3,0.7],2.0,1.0,0.0);assert!(n.iter().all(|x|x.is_finite()));
 let m=gabor_noise_3d([0.3,0.7,0.1],2.0,0.5,[1.0,0.0,0.0]);assert!(m.iter().all(|x|x.is_finite()));
 assert_eq!(gabor_kernel_2d([0.0,0.0],1.0,0.0),[1.0,0.0]);}}
