//! Rust equivalent of upstream `intern/cycles/util/math_fast.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_fast.h";
pub const ORIGINAL_LINES: u32 = 650;
pub const STATUS: &str = "written-partial: polynomial/SIMD approximations replaced by std libm equivalents (same semantics, not bit-identical)";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
pub fn madd(a:f32,b:f32,c:f32)->f32{a*b+c}
pub fn madd4(a:Float4,b:Float4,c:Float4)->Float4{Float4{
 x:a.x*b.x+c.x,y:a.y*b.y+c.y,z:a.z*b.z+c.z,w:a.w*b.w+c.w}}
pub fn fast_rint(x:f32)->i32{(x+0.5f32.copysign(x)) as i32}
pub fn fast_sinf(x:f32)->f32{x.sin().clamp(-1.0,1.0)}
pub fn fast_cosf(x:f32)->f32{x.cos().clamp(-1.0,1.0)}
pub fn fast_sincosf(x:f32)->(f32,f32){(fast_sinf(x),fast_cosf(x))}
pub fn fast_tanf(x:f32)->f32{x.tan()}
pub fn fast_sinpif(x:f32)->f32{(x*std::f32::consts::PI).sin()}
pub fn fast_cospif(x:f32)->f32{(x*std::f32::consts::PI).cos()}
pub fn fast_acosf(x:f32)->f32{x.clamp(-1.0,1.0).acos()}
pub fn fast_asinf(x:f32)->f32{x.clamp(-1.0,1.0).asin()}
pub fn fast_atanf(x:f32)->f32{x.atan()}
pub fn fast_atan2f(y:f32,x:f32)->f32{if x==0.0&&y==0.0{0.0}else{y.atan2(x)}}
pub fn vector_angle(a:Float3,b:Float3)->f32{
 let dot=a.x*b.x+a.y*b.y+a.z*b.z;
 let la=(a.x*a.x+a.y*a.y+a.z*a.z).sqrt();let lb=(b.x*b.x+b.y*b.y+b.z*b.z).sqrt();
 if la==0.0||lb==0.0{0.0}else{(dot/(la*lb)).clamp(-1.0,1.0).acos()}}
pub fn floor_log2f(x:f32)->i32{if x<=0.0{0}else{x.log2().floor() as i32}}
pub fn fast_log2f(x:f32)->f32{x.log2()}
pub fn fast_logf(x:f32)->f32{x.ln()}
pub fn fast_log10(x:f32)->f32{x.log10()}
pub fn fast_logb(x:f32)->f32{floor_log2f(x) as f32}
pub fn fast_exp2f(x:f32)->f32{x.exp2()}
pub fn fast_expf(x:f32)->f32{x.exp()}
pub fn fast_exp2f4(x:Float4)->Float4{Float4{x:x.x.exp2(),y:x.y.exp2(),z:x.z.exp2(),w:x.w.exp2()}}
pub fn fast_expf4(x:Float4)->Float4{Float4{x:x.x.exp(),y:x.y.exp(),z:x.z.exp(),w:x.w.exp()}}
pub fn fast_exp10(x:f32)->f32{10f32.powf(x)}
pub fn fast_expm1f(x:f32)->f32{x.exp_m1()}
pub fn fast_sinhf(x:f32)->f32{x.sinh()}
pub fn fast_coshf(x:f32)->f32{x.cosh()}
pub fn fast_tanhf(x:f32)->f32{x.tanh()}
pub fn fast_safe_powf(x:f32,y:f32)->f32{
 if y==0.0{1.0}else if x<0.0&&y!=(y as i32) as f32{0.0}else{x.powf(y)}}
pub fn fast_erff(x:f32)->f32{ // Abramowitz-Stegun 7.1.26
 let s=if x<0.0{-1.0}else{1.0};let x=x.abs();
 let t=1.0/(1.0+0.3275911*x);
 let y=1.0-((((1.061405429*t-1.453152027)*t+1.421413741)*t-0.284496736)*t
  +0.254829592)*t*(-x*x).exp();s*y}
pub fn fast_erfcf(x:f32)->f32{1.0-fast_erff(x)}
pub fn fast_ierff(x:f32)->f32{ // Newton iterations on erf
 let mut y=x;for _ in 0..8{
  let d=2.0/std::f32::consts::PI.sqrt()*(-y*y).exp();
  if d==0.0{break;}y-=(fast_erff(y)-x)/d;}y}
pub fn fast_inv_cbrtf(x:f32)->f32{if x==0.0{0.0}else{1.0/x.cbrt()}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn approx_values(){assert!((fast_sinf(0.0)).abs()<1e-6);
  assert!((fast_log2f(8.0)-3.0).abs()<1e-5);
  assert!((fast_erff(0.0)).abs()<1e-6);
  assert!((fast_ierff(fast_erff(0.5))-0.5).abs()<1e-3);
  assert_eq!(floor_log2f(8.0),3);}}
