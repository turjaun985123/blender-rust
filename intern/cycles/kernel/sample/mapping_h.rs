
//! Sampling mappings: disk/hemisphere/cone/sphere/polygon and distributions.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/sample/mapping.h";
pub const ORIGINAL_LINES: u32 = 255;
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
pub type Vec2=[f32;2];
pub fn sample_uniform_disk(rand:Vec2)->Vec2{let a=2.0*rand[0]-1.0;let b=2.0*rand[1]-1.0;
 if a==0.0&&b==0.0{return [0.0;2];}
 let (r,phi)=if a*a>b*b{(a,std::f32::consts::FRAC_PI_4*(b/a))}else{(b,std::f32::consts::FRAC_PI_2-std::f32::consts::FRAC_PI_4*(a/b))};
 [r*phi.cos(),r*phi.sin()]}
pub fn make_orthonormals(n:Vec3)->(Vec3,Vec3){let a=if n[2].abs()<0.999{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};let t=vnorm(vcross(a,n));(t,vcross(n,t))}
pub fn make_orthonormals_tangent(n:Vec3,t:Vec3)->(Vec3,Vec3){let b=vcross(n,t);(vcross(b,n),b)}
pub fn make_orthonormals_safe_tangent(n:Vec3,t:Vec3)->(Vec3,Vec3){let (a,b)=make_orthonormals_tangent(n,t);if vdot(b,b)<0.99{make_orthonormals(n)}else{(a,b)}}
fn frame(n:Vec3,xy:Vec2,z:f32)->Vec3{let (t,b)=make_orthonormals(n);vadd(vadd(vscale(t,xy[0]),vscale(b,xy[1])),vscale(n,z))}
pub fn sample_cos_hemisphere(n:Vec3,rand:Vec2)->(Vec3,f32){let xy=sample_uniform_disk(rand);let z=(1.0-(xy[0]*xy[0]+xy[1]*xy[1])).max(0.0).sqrt();let wo=frame(n,xy,z);(wo,pdf_cos_hemisphere(n,wo))}
pub fn pdf_cos_hemisphere(n:Vec3,d:Vec3)->f32{let c=vdot(n,d);if c>0.0{c/std::f32::consts::PI}else{0.0}}
pub fn sample_uniform_hemisphere(n:Vec3,rand:Vec2)->(Vec3,f32){let mut xy=sample_uniform_disk(rand);let z=1.0-(xy[0]*xy[0]+xy[1]*xy[1]);let s=(z+1.0).max(0.0).sqrt();xy=[xy[0]*s,xy[1]*s];(frame(n,xy,z),1.0/(2.0*std::f32::consts::PI))}
pub fn one_minus_cos(angle:f32)->f32{1.0-angle.cos()}
pub fn pdf_uniform_cone(n:Vec3,d:Vec3,angle:f32)->f32{let z=clampf(vdot(vnorm(n),vnorm(d)),-1.0,1.0).acos();if z<angle{(1.0/(2.0*std::f32::consts::PI))/one_minus_cos(angle)}else{0.0}}
pub fn sample_uniform_cone(n:Vec3,omc:f32,rand:Vec2)->(Vec3,f32,f32){
 if omc<=0.0{return (n,1.0,0.0);}let mut xy=sample_uniform_disk(rand);let r2=xy[0]*xy[0]+xy[1]*xy[1];
 let cos_theta=1.0-omc*r2;let s=(omc*(2.0-omc*r2)).max(0.0).sqrt();xy=[xy[0]*s,xy[1]*s];
 (frame(n,xy,cos_theta),cos_theta,1.0/(2.0*std::f32::consts::PI*omc))}
pub fn sample_uniform_sphere(rand:Vec2)->Vec3{let z=1.0-2.0*rand[0];let r=(1.0-z*z).max(0.0).sqrt();let phi=2.0*std::f32::consts::PI*rand[1];[r*phi.cos(),r*phi.sin(),z]}
pub fn regular_polygon_sample(corners:f32,mut rotation:f32,rand:Vec2)->Vec2{
 let mut u=rand[0];let mut v=rand[1];let corner=(u*corners).floor();u=u*corners-corner;u=u.sqrt();v*=u;u=1.0-u;
 let angle=std::f32::consts::PI/corners;let p=[(u+v)*angle.cos(),(u-v)*angle.sin()];
 rotation+=corner*2.0*angle;let (cr,sr)=(rotation.cos(),rotation.sin());[cr*p[0]-sr*p[1],sr*p[0]+cr*p[1]]}
pub fn sample_geometric_distribution(rand:f32,r:f32,cut_off:i32)->(i32,f32){
 let n=((rand.ln()/(1.0-r).ln()).floor() as i32).min(cut_off);
 let pmf=if n==cut_off{(1.0-r).powi(n)}else{r*(1.0-r).powi(n)};(n,pmf)}
pub fn sample_exponential_distribution(rand:f32,lambda:f32)->f32{-(1.0-rand).ln()/lambda}
pub fn sample_exponential_interval(rand:f32,lambda:f32,tmin:f32,tmax:f32)->f32{
 let attenuation=1.0-(lambda*(tmin-tmax)).exp();clampf(tmin-(1.0-rand*attenuation).ln()/lambda,tmin,tmax)}
pub fn pdf_exponential_interval(x:f32,lambda:f32,tmin:f32,tmax:f32)->f32{
 let attenuation=(-lambda*tmin).exp()-(-lambda*tmax).exp();safe_div(lambda*(-lambda*clampf(x,tmin,tmax)).exp(),attenuation)}
#[cfg(test)] mod tests{use super::*;#[test]fn mappings(){
 assert_eq!(sample_uniform_disk([0.5,0.5]),[0.0;2]);
 let (wo,pdf)=sample_cos_hemisphere([0.0,0.0,1.0],[0.5,0.5]);assert!((wo[2]-1.0).abs()<1e-6);assert!((pdf-1.0/std::f32::consts::PI).abs()<1e-6);
 assert!((vlen(sample_uniform_sphere([0.25,0.3]))-1.0).abs()<1e-5);
 assert!(sample_exponential_distribution(0.5,2.0)>0.0);
 let (n,pmf)=sample_geometric_distribution(0.5,0.5,i32::MAX);assert!(n>=0&&pmf>0.0);}}
