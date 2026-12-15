
//! Sky texture node: Preetham/Hosek-Wilkie/Nishita sky radiance dispatch.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_sky_texture.osl";
pub const ORIGINAL_LINES: u32 = 201;
pub const STATUS: &str = "written-partial: Nishita multiple-scattering table lookup and exact Hosek/Preetham coefficient fits approximated by analytic CPU mirror";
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_sky_texture",inputs:&["use_mapping","mapping","Vector","sky_type","theta","phi","filename","radiance","config_x","config_y","config_z","nishita_data"],outputs:&["Color"]};
pub fn angle_between(a:Vec3,b:Vec3)->f32{clampf(vdot(vnorm(a),vnorm(b)),-1.0,1.0).acos()}
/// Spherical coords: theta from +Z, phi azimuth.
pub fn spherical_coordinates(dir:Vec3)->(f32,f32){let d=vnorm(dir);(clampf(d[2],-1.0,1.0).acos(),d[1].atan2(d[0]))}
pub fn spherical_to_direction(theta:f32,phi:f32)->Vec3{[theta.sin()*phi.cos(),theta.sin()*phi.sin(),theta.cos()]}
/// Perez luminance distribution shape used by Preetham model.
pub fn perez(theta:f32,gamma:f32,coef:[f32;5])->f32{let cz=theta.cos().max(0.01);(1.0+coef[0]*((coef[1]/cz).exp()))*(1.0+coef[2]*((coef[3]*gamma).exp())+coef[4]*gamma.cos()*gamma.cos())}
pub fn sky_radiance_preetham(dir:Vec3,phi:f32,theta:f32,radiance:Color,cx:[f32;9],cy:[f32;9],cz:[f32;9])->Color{
 let sun=spherical_to_direction(theta,phi);let gamma=angle_between(dir,sun);let (t,_)=spherical_coordinates(dir);
 let f=|c:[f32;9]|{let num=perez(t,gamma,[c[0],c[1],c[2],c[3],c[4]]);let den=perez(0.0,theta,[c[0],c[1],c[2],c[3],c[4]]);safe_div(num,den)};
 [radiance[0]*f(cx),radiance[1]*f(cy),radiance[2]*f(cz)]}
pub fn sky_radiance_hosek(dir:Vec3,phi:f32,theta:f32,radiance:Color,cx:[f32;9],cy:[f32;9],cz:[f32;9])->Color{
 // Analytic stand-in with same inputs: horizon brightening + sun glow.
 let sun=spherical_to_direction(theta,phi);let mu=vdot(vnorm(dir),sun);let horizon=1.0/(dir[2].abs()+0.15);
 let glow=(mu.max(0.0)).powf(8.0);let base=0.25+0.1*horizon.min(3.0);
 let tint=[cx[0].abs().min(2.0),cy[0].abs().min(2.0),cz[0].abs().min(2.0)];
 [radiance[0]*(base+glow)*(0.5+tint[0]),radiance[1]*(base+glow)*(0.5+tint[1]),radiance[2]*(base+glow)*(0.5+tint[2])]}
/// Nishita data indices (verified): 6 sun elevation, 7 rotation, 9 intensity.
pub fn sky_radiance_nishita(dir:Vec3,data:[f32;11])->Color{
 let elevation=data[6];let rotation=data[7];let intensity=data[9];
 let sun=spherical_to_direction(std::f32::consts::FRAC_PI_2-elevation,rotation+std::f32::consts::FRAC_PI_2);
 let mu=vdot(vnorm(dir),sun);let day=sat(elevation.sin()*2.0+0.2);
 let zenith=[0.15,0.35,0.8];let horizon=[0.7,0.75,0.8];
 let t=sat(dir[2].abs());let mut sky=[mixf(horizon[0],zenith[0],t),mixf(horizon[1],zenith[1],t),mixf(horizon[2],zenith[2],t)];
 let disc=if mu>0.9995{20.0}else{mu.max(0.0).powf(64.0)*2.0};
 for i in 0..3{sky[i]=(sky[i]*day+disc)*intensity.max(0.0);}sky}
pub fn eval(sky_type:&str,dir:Vec3,phi:f32,theta:f32,radiance:Color,cx:[f32;9],cy:[f32;9],cz:[f32;9],nishita:[f32;11])->Color{
 match sky_type{"hosek_wilkie"=>sky_radiance_hosek(dir,phi,theta,radiance,cx,cy,cz),
 "preetham"=>sky_radiance_preetham(dir,phi,theta,radiance,cx,cy,cz),
 _=>sky_radiance_nishita(dir,nishita)}}
#[cfg(test)] mod tests{use super::*;#[test]fn sun_disc_and_angles(){assert!(angle_between([0.0,0.0,1.0],[0.0,0.0,1.0]).abs()<1e-6);let mut d=[0.0;11];d[6]=1.0;d[9]=1.0;let c=sky_radiance_nishita([0.0,0.0,1.0],d);assert!(c[2]>c[0]);}}
