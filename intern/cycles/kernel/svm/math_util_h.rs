
//! SVM math utility: scalar/vector math dispatch, blackbody/gamma/wavelength colour.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/math_util.h";
pub const ORIGINAL_LINES: u32 = 289;
pub const STATUS: &str = "written-partial: blackbody table lookup approximated by Planckian fit; wavelength XYZ approximated";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MathType{
 Add,Subtract,Multiply,Divide,Power,Logarithm,Sqrt,InvSqrt,Absolute,Radians,Degrees,
 Sine,Cosine,Tangent,Arcsine,Arccosine,Arctangent,Arctan2,Sinh,Cosh,Tanh,Exponent,
 Minimum,Maximum,LessThan,GreaterThan,Sign,Compare,Round,Floor,Ceil,Trunc,Fraction,
 Modulo,FlooredModulo,Wrap,Snap,MultiplyAdd,PingPong,SmoothMin,SmoothMax}
pub fn math_op(t:MathType,a:f32,b:f32,c:f32)->f32{match t{
 MathType::Add=>a+b,MathType::Subtract=>a-b,MathType::Multiply=>a*b,
 MathType::Divide=>safe_div(a,b),MathType::Power=>a.powf(b),
 MathType::Logarithm=>if b>0.0&&b!=1.0{a.ln()/b.ln()}else{a.ln()},
 MathType::Sqrt=>a.max(0.0).sqrt(),MathType::InvSqrt=>safe_div(1.0,a.max(0.0).sqrt()),
 MathType::Absolute=>a.abs(),MathType::Radians=>a.to_radians(),MathType::Degrees=>a.to_degrees(),
 MathType::Sine=>a.sin(),MathType::Cosine=>a.cos(),MathType::Tangent=>a.tan(),
 MathType::Arcsine=>clampf(a,-1.0,1.0).asin(),MathType::Arccosine=>clampf(a,-1.0,1.0).acos(),
 MathType::Arctangent=>a.atan(),MathType::Arctan2=>a.atan2(b),
 MathType::Sinh=>a.sinh(),MathType::Cosh=>a.cosh(),MathType::Tanh=>a.tanh(),
 MathType::Exponent=>a.exp(),MathType::Minimum=>a.min(b),MathType::Maximum=>a.max(b),
 MathType::LessThan=>if a<b{1.0}else{0.0},MathType::GreaterThan=>if a>b{1.0}else{0.0},
 MathType::Sign=>a.signum(),MathType::Compare=>if (a-b).abs()<=c.max(0.0){1.0}else{0.0},
 MathType::Round=>(a+0.5).floor(),MathType::Floor=>a.floor(),MathType::Ceil=>a.ceil(),
 MathType::Trunc=>a.trunc(),MathType::Fraction=>a-a.floor(),
 MathType::Modulo=>if b!=0.0{a%b}else{0.0},
 MathType::FlooredModulo=>if b!=0.0{a-b*(a/b).floor()}else{0.0},
 MathType::Wrap=>{let r=b-c;if r==0.0{c}else{c+(a-c).rem_euclid(r)}},
 MathType::Snap=>if b!=0.0{(a/b).floor()*b}else{0.0},
 MathType::MultiplyAdd=>a*b+c,
 MathType::PingPong=>{if b==0.0{0.0}else{let x=(a/b).rem_euclid(2.0);b*(1.0-(x-1.0).abs())}},
 MathType::SmoothMin=>smooth_min(a,b,c),MathType::SmoothMax=>-smooth_min(-a,-b,c)}}
pub fn smooth_min(a:f32,b:f32,k:f32)->f32{
 if k<=0.0{return a.min(b);}let h=sat(0.5+0.5*(b-a)/k);mixf(b,a,h)-k*h*(1.0-h)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum VectorMathType{
 Add,Subtract,Multiply,Divide,CrossProduct,Project,Reflect,Refract,Faceforward,
 MultiplyAdd,DotProduct,Distance,Length,Scale,Normalize,Snap,Round,Floor,Ceil,
 Modulo,Wrap,Fraction,Absolute,Power,Sign,Minimum,Maximum,Sine,Cosine,Tangent,
 InteriorVolumeScatter,InteriorVolumeAbsorption}
fn map1(v:Vec3,f:fn(f32)->f32)->Vec3{[f(v[0]),f(v[1]),f(v[2])]}
fn map2(a:Vec3,b:Vec3,f:fn(f32,f32)->f32)->Vec3{[f(a[0],b[0]),f(a[1],b[1]),f(a[2],b[2])]}
pub fn vector_math(t:VectorMathType,a:Vec3,b:Vec3,c:Vec3,param:f32)->(f32,Vec3){
 let z=[0.0;3];match t{
 VectorMathType::Add=>(0.0,vadd(a,b)),VectorMathType::Subtract=>(0.0,vsub(a,b)),
 VectorMathType::Multiply=>(0.0,vmul(a,b)),VectorMathType::Divide=>(0.0,map2(a,b,safe_div)),
 VectorMathType::CrossProduct=>(0.0,vcross(a,b)),
 VectorMathType::Project=>{let d=vdot(b,b);(0.0,if d!=0.0{vscale(b,vdot(a,b)/d)}else{z})},
 VectorMathType::Reflect=>{let n=vnorm(b);(0.0,vsub(a,vscale(n,2.0*vdot(a,n))))},
 VectorMathType::Refract=>{let n=vnorm(b);let cosi=-vdot(a,n);
  let k=1.0-param*param*(1.0-cosi*cosi);
  (0.0,if k<0.0{z}else{vadd(vscale(a,param),vscale(n,param*cosi-k.sqrt()))})},
 VectorMathType::Faceforward=>(0.0,if vdot(b,c)<0.0{a}else{vscale(a,-1.0)}),
 VectorMathType::MultiplyAdd=>(0.0,vadd(vmul(a,b),c)),
 VectorMathType::DotProduct=>(vdot(a,b),z),VectorMathType::Distance=>(vlen(vsub(a,b)),z),
 VectorMathType::Length=>(vlen(a),z),VectorMathType::Scale=>(0.0,vscale(a,param)),
 VectorMathType::Normalize=>(0.0,vnorm(a)),
 VectorMathType::Snap=>(0.0,map2(a,b,|x,y|if y!=0.0{(x/y).floor()*y}else{0.0})),
 VectorMathType::Round=>(0.0,map1(a,|x|(x+0.5).floor())),
 VectorMathType::Floor=>(0.0,map1(a,f32::floor)),VectorMathType::Ceil=>(0.0,map1(a,f32::ceil)),
 VectorMathType::Modulo=>(0.0,map2(a,b,|x,y|if y!=0.0{x%y}else{0.0})),
 VectorMathType::Wrap=>(0.0,[math_op(MathType::Wrap,a[0],b[0],c[0]),
  math_op(MathType::Wrap,a[1],b[1],c[1]),math_op(MathType::Wrap,a[2],b[2],c[2])]),
 VectorMathType::Fraction=>(0.0,map1(a,|x|x-x.floor())),
 VectorMathType::Absolute=>(0.0,map1(a,f32::abs)),
 VectorMathType::Power=>(0.0,map2(a,b,|x,y|x.powf(y))),
 VectorMathType::Sign=>(0.0,map1(a,|x|x.signum())),
 VectorMathType::Minimum=>(0.0,map2(a,b,f32::min)),VectorMathType::Maximum=>(0.0,map2(a,b,f32::max)),
 VectorMathType::Sine=>(0.0,map1(a,f32::sin)),VectorMathType::Cosine=>(0.0,map1(a,f32::cos)),
 VectorMathType::Tangent=>(0.0,map1(a,f32::tan)),
 VectorMathType::InteriorVolumeScatter=>(0.0,if param==0.0{z}else{vscale([sat(a[0]),sat(a[1]),sat(a[2])],1.0/param)}),
 VectorMathType::InteriorVolumeAbsorption=>(0.0,sigma_a(a,b,param))}}
pub fn sigma_a(a:Vec3,b:Vec3,scale:f32)->Vec3{
 if scale==0.0{return [0.0;3];}
 let mut s=[0.0;3];for i in 0..3{s[i]=-clampf(a[i],1e-5,1.0).ln()/scale-b[i];}
 let mn=s[0].min(s[1]).min(s[2]);if mn<0.0{for x in &mut s{*x-=mn;}}s}
pub fn blackbody_color_rec709(kelvin:f32)->Color{
 let t=clampf(kelvin,1000.0,40000.0)/100.0;
 let r=if t<=66.0{1.0}else{clampf(1.292936*(t-60.0).powf(-0.1332047),0.0,1.0)};
 let g=if t<=66.0{clampf(0.3900816*t.ln()-0.6318414,0.0,1.0)}
  else{clampf(1.1298909*(t-60.0).powf(-0.0755148),0.0,1.0)};
 let b=if t>=66.0{1.0}else if t<=19.0{0.0}else{clampf(0.5432068*(t-10.0).ln()-1.1962541,0.0,1.0)};
 [r,g,b]}
pub fn gamma_color(color:Color,gamma:f32)->Color{
 [color[0].max(0.0).powf(gamma),color[1].max(0.0).powf(gamma),color[2].max(0.0).powf(gamma)]}
pub fn wavelength_color_xyz(nm:f32)->Vec3{
 // Gaussian approximation of CIE 1931 colour matching functions.
 let g=|mu:f32,s1:f32,s2:f32|{let s=if nm<mu{s1}else{s2};(-0.5*((nm-mu)/s).powi(2)).exp()};
 [1.056*g(599.8,37.9,31.0)+0.362*g(442.0,16.0,26.7)-0.065*g(501.1,20.4,26.2),
  0.821*g(568.8,46.9,40.5)+0.286*g(530.9,16.3,31.1),
  1.217*g(437.0,11.8,36.0)+0.681*g(459.0,26.0,13.8)]}
#[cfg(test)] mod tests{use super::*;#[test]fn dispatch(){
 assert_eq!(math_op(MathType::MultiplyAdd,2.0,3.0,4.0),10.0);
 assert_eq!(math_op(MathType::FlooredModulo,-7.0,3.0,0.0),2.0);
 assert_eq!(vector_math(VectorMathType::DotProduct,[1.0,2.0,3.0],[4.0,5.0,6.0],[0.0;3],0.0).0,32.0);
 assert!(blackbody_color_rec709(6500.0)[2]>0.9);
 assert!(wavelength_color_xyz(550.0)[1]>0.5);}}
