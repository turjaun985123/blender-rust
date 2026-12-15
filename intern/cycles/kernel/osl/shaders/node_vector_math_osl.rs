
//! Vector math node: full operation dispatch including sigma conversions.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_vector_math.osl";
pub const ORIGINAL_LINES: u32 = 126;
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_vector_math",inputs:&["math_type","Vector1","Vector2","Vector3","Scale"],outputs:&["Value","Vector"]};
pub fn reflect(v:Vec3,n:Vec3)->Vec3{vsub(v,vscale(n,2.0*vdot(v,n)))}
pub fn refract(v:Vec3,n:Vec3,eta:f32)->Vec3{let cosi=-vdot(v,n);let k=1.0-eta*eta*(1.0-cosi*cosi);if k<0.0{[0.0;3]}else{vadd(vscale(v,eta),vscale(n,eta*cosi-k.sqrt()))}}
fn map1(v:Vec3,f:fn(f32)->f32)->Vec3{[f(v[0]),f(v[1]),f(v[2])]}
fn map2(a:Vec3,b:Vec3,f:fn(f32,f32)->f32)->Vec3{[f(a[0],b[0]),f(a[1],b[1]),f(a[2],b[2])]}
pub fn eval(math_type:&str,v1:Vec3,v2:Vec3,v3:Vec3,scale:f32)->(f32,Vec3){
 let z=[0.0;3];match math_type{
 "add"=>(0.0,vadd(v1,v2)),"subtract"=>(0.0,vsub(v1,v2)),"multiply"=>(0.0,vmul(v1,v2)),
 "divide"=>(0.0,map2(v1,v2,safe_div)),"cross_product"=>(0.0,vcross(v1,v2)),
 "project"=>{let d=vdot(v2,v2);(0.0,if d!=0.0{vscale(v2,vdot(v1,v2)/d)}else{z})},
 "reflect"=>(0.0,reflect(v1,vnorm(v2))),"refract"=>(0.0,refract(v1,vnorm(v2),scale)),
 "faceforward"=>(0.0,if vdot(v2,v3)<0.0{v1}else{vscale(v1,-1.0)}),
 "multiply_add"=>(0.0,vadd(vmul(v1,v2),v3)),"dot_product"=>(vdot(v1,v2),z),
 "distance"=>(vlen(vsub(v1,v2)),z),"length"=>(vlen(v1),z),"scale"=>(0.0,vscale(v1,scale)),
 "normalize"=>(0.0,vnorm(v1)),
 "snap"=>(0.0,map2(v1,v2,|a,b|if b!=0.0{(a/b).floor()*b}else{0.0})),
 "round"=>(0.0,map1(v1,|x|(x+0.5).floor())),"floor"=>(0.0,map1(v1,f32::floor)),
 "ceil"=>(0.0,map1(v1,f32::ceil)),"modulo"=>(0.0,map2(v1,v2,|a,b|if b!=0.0{a%b}else{0.0})),
 "wrap"=>(0.0,[wrap1(v1[0],v2[0],v3[0]),wrap1(v1[1],v2[1],v3[1]),wrap1(v1[2],v2[2],v3[2])]),
 "fraction"=>(0.0,map1(v1,|x|x-x.floor())),"absolute"=>(0.0,map1(v1,f32::abs)),
 "power"=>(0.0,map2(v1,v2,|a,b|a.powf(b))),"sign"=>(0.0,map1(v1,|x|x.signum())),
 "minimum"=>(0.0,map2(v1,v2,f32::min)),"maximum"=>(0.0,map2(v1,v2,f32::max)),
 "sine"=>(0.0,map1(v1,f32::sin)),"cosine"=>(0.0,map1(v1,f32::cos)),"tangent"=>(0.0,map1(v1,f32::tan)),
 "sigma_s"=>(0.0,if scale==0.0{z}else{vscale([sat(v1[0]),sat(v1[1]),sat(v1[2])],1.0/scale)}),
 "sigma_a"=>(0.0,sigma_a(v1,v2,scale)),_=>(0.0,z)}}
pub fn wrap1(x:f32,mx:f32,mn:f32)->f32{let r=mx-mn;if r==0.0{mn}else{mn+(x-mn).rem_euclid(r)}}
pub fn sigma_a(v1:Vec3,v2:Vec3,scale:f32)->Vec3{if scale==0.0{return [0.0;3];}
 let mut s=[0.0;3];for i in 0..3{s[i]=-clampf(v1[i],1e-5,1.0).ln()/scale-v2[i];}
 let mn=s[0].min(s[1]).min(s[2]);if mn<0.0{for x in &mut s{*x-=mn;}}s}
#[cfg(test)] mod tests{use super::*;#[test]fn ops(){assert_eq!(eval("cross_product",[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0;3],1.0).1,[0.0,0.0,1.0]);assert_eq!(eval("dot_product",[1.0,2.0,3.0],[4.0,5.0,6.0],[0.0;3],1.0).0,32.0);assert_eq!(eval("wrap",[1.5,0.0,0.0],[1.0;3],[0.0;3],1.0).1[0],0.5);}}
