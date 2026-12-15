
//! Wave texture node: bands/rings with sine/saw/triangle profiles and distortion.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_wave_texture.osl";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: fbm distortion noise approximated by hash-based value noise";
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_wave_texture",inputs:&["use_mapping","mapping","wave_type","bands_direction","rings_direction","profile","Scale","Distortion","Detail","DetailScale","DetailRoughness","PhaseOffset","Vector"],outputs:&["Fac","Color"]};
pub fn value_noise(p:Vec3)->f32{let i=[p[0].floor(),p[1].floor(),p[2].floor()];let f=[p[0]-i[0],p[1]-i[1],p[2]-i[2]];
 let h=|x:f32,y:f32,z:f32|hash_f32((x as i32).wrapping_mul(374761393) as u32 ^ (y as i32).wrapping_mul(668265263) as u32 ^ (z as i32).wrapping_mul(1274126177) as u32);
 let u=[f[0]*f[0]*(3.0-2.0*f[0]),f[1]*f[1]*(3.0-2.0*f[1]),f[2]*f[2]*(3.0-2.0*f[2])];
 let a=mixf(h(i[0],i[1],i[2]),h(i[0]+1.0,i[1],i[2]),u[0]);let b=mixf(h(i[0],i[1]+1.0,i[2]),h(i[0]+1.0,i[1]+1.0,i[2]),u[0]);
 let c=mixf(h(i[0],i[1],i[2]+1.0),h(i[0]+1.0,i[1],i[2]+1.0),u[0]);let d=mixf(h(i[0],i[1]+1.0,i[2]+1.0),h(i[0]+1.0,i[1]+1.0,i[2]+1.0),u[0]);
 mixf(mixf(a,b,u[1]),mixf(c,d,u[1]),u[2])}
pub fn fbm(p:Vec3,detail:f32,roughness:f32)->f32{let octaves=(detail.max(0.0) as i32).min(8);let mut amp=1.0;let mut sum=0.0;let mut norm=0.0;let mut q=p;
 for _ in 0..=octaves{sum+=amp*value_noise(q);norm+=amp;q=vscale(q,2.0);amp*=roughness;}if norm>0.0{sum/norm}else{0.0}}
pub fn wave(p_in:Vec3,wave_type:&str,bands_dir:&str,rings_dir:&str,profile:&str,distortion:f32,detail:f32,dscale:f32,droughness:f32,phase:f32)->f32{
 let p=vscale(vadd(p_in,[0.000001;3]),0.999999);
 let mut n=if wave_type=="bands"{match bands_dir{"x"=>p[0]*20.0,"y"=>p[1]*20.0,"z"=>p[2]*20.0,_=>(p[0]+p[1]+p[2])*10.0}}
 else{let rp=match rings_dir{"x"=>[0.0,p[1],p[2]],"y"=>[p[0],0.0,p[2]],"z"=>[p[0],p[1],0.0],_=>p};vlen(rp)*20.0};
 n+=phase;if distortion!=0.0{n+=distortion*(fbm(vscale(p,dscale),detail,droughness)*2.0-1.0);}
 match profile{"sine"=>0.5+0.5*(n-std::f32::consts::FRAC_PI_2).sin(),
 "saw"=>{let x=n/(2.0*std::f32::consts::PI);x-x.floor()},
 _=>{let x=n/(2.0*std::f32::consts::PI);(x-(x+0.5).floor()).abs()*2.0}}}
pub fn eval(p:Vec3,scale:f32,wave_type:&str,bands_dir:&str,rings_dir:&str,profile:&str,distortion:f32,detail:f32,dscale:f32,droughness:f32,phase:f32)->(f32,Color){
 let fac=wave(vscale(p,scale),wave_type,bands_dir,rings_dir,profile,distortion,detail,dscale,droughness,phase);(fac,[fac;3])}
#[cfg(test)] mod tests{use super::*;#[test]fn profiles_range(){for prof in ["sine","saw","tri"]{let f=wave([0.3,0.2,0.1],"bands","x","x",prof,0.0,2.0,1.0,0.5,0.0);assert!((0.0..=1.0).contains(&f));}}}
