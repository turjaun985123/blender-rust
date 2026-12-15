
//! SVM integer math node: arithmetic, gcd/lcm, power, division modes.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/integer_math.h";
pub const ORIGINAL_LINES: u32 = 118;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum IntegerMath{Add,Subtract,Multiply,Divide,MultiplyAdd,Power,FlooredModulo,Absolute,Minimum,Maximum,Gcd,Lcm,Negate,DivideFloor,DivideCeil,DivideRound,Modulo}
pub fn divide_floor(a:i32,b:i32)->i32{if b==0{return 0;}let d=a/b;let r=a%b;if r!=0{d-((a<0)!=(b<0)) as i32}else{d}}
pub fn divide_ceil(a:i32,b:i32)->i32{if b==0{return 0;}let d=a/b;let r=a%b;if r!=0{d+((a<0)==(b<0)) as i32}else{d}}
pub fn gcd(mut a:i32,mut b:i32)->i32{a=a.abs();b=b.abs();while b!=0{let t=b;b=a%b;a=t;}a}
pub fn power(base:i32,mut exponent:i32)->i32{
 if exponent<0{if base==1||base==-1{return if base<0&&(exponent&1)!=0{-1}else{1};}return 0;}
 let mut result=1i32;let mut base=base;
 while exponent!=0{if exponent&1!=0{result=result.wrapping_mul(base);}exponent>>=1;base=base.wrapping_mul(base);}result}
pub fn integer_math(t:IntegerMath,a:i32,b:i32,c:i32)->i32{match t{
 IntegerMath::Add=>a.wrapping_add(b),IntegerMath::Subtract=>a.wrapping_sub(b),
 IntegerMath::Multiply=>a.wrapping_mul(b),IntegerMath::Divide=>if b!=0{a/b}else{0},
 IntegerMath::MultiplyAdd=>a.wrapping_mul(b).wrapping_add(c),IntegerMath::Power=>power(a,b),
 IntegerMath::FlooredModulo=>if b!=0{((a%b)+b)%b}else{0},IntegerMath::Absolute=>a.abs(),
 IntegerMath::Minimum=>a.min(b),IntegerMath::Maximum=>a.max(b),IntegerMath::Gcd=>gcd(a,b),
 IntegerMath::Lcm=>{let g=gcd(a,b);if g!=0{(a/g*b).abs()}else{0}},IntegerMath::Negate=>-a,
 IntegerMath::DivideFloor=>divide_floor(a,b),IntegerMath::DivideCeil=>divide_ceil(a,b),
 IntegerMath::DivideRound=>{let abs_b=b.abs();let sign_b=(b>0) as i32-(b<0) as i32;
  if a>=0{(if abs_b!=0{(2*a+abs_b)/(2*abs_b)}else{0})*sign_b}
  else{-((if abs_b!=0{(2*(-a)+abs_b)/(2*abs_b)}else{0})*sign_b)}},
 IntegerMath::Modulo=>if b!=0{a%b}else{0}}}
pub fn node(stack:&mut Stack,t:IntegerMath,v1:usize,v2:usize,v3:usize,result:Option<usize>){
 let r=integer_math(t,load(stack,v1) as i32,load(stack,v2) as i32,load(stack,v3) as i32);
 store(stack,result,r as f32);}
#[cfg(test)] mod tests{use super::*;#[test]fn ops(){
 assert_eq!(integer_math(IntegerMath::Gcd,12,18,0),6);
 assert_eq!(integer_math(IntegerMath::Lcm,4,6,0),12);
 assert_eq!(divide_floor(-7,2),-4);assert_eq!(power(2,10),1024);assert_eq!(power(2,-1),0);
 assert_eq!(integer_math(IntegerMath::FlooredModulo,-7,3,0),2);}}
