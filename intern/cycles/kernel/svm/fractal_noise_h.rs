
//! SVM fractal noise: fbm, multi/hetero/hybrid/ridged fractals in 1-4D.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/fractal_noise.h";
pub const ORIGINAL_LINES: u32 = 550;
pub const STATUS: &str = "written-partial: simplex snoise replaced by value-noise stand-in";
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

/// Value-noise stand-in for simplex snoise (range approx -1..1), 1-4D via coords slice.
pub fn snoise(p:&[f32])->f32{
 let dim=p.len();let base:Vec<i32>=p.iter().map(|x|x.floor() as i32).collect();
 let frac:Vec<f32>=p.iter().zip(&base).map(|(x,b)|x-*b as f32).collect();
 let mut sum=0.0;
 for corner in 0..(1usize<<dim){let mut cell=base.clone();let mut w=1.0;
  for i in 0..dim{let bit=(corner>>i)&1;cell[i]+=bit as i32;
   let t=frac[i]*frac[i]*(3.0-2.0*frac[i]);w*=if bit==1{t}else{1.0-t};}
  let mut h=2166136261u32;for c in &cell{h^=*c as u32;h=h.wrapping_mul(16777619);}
  sum+=w*(hash_f32(h)*2.0-1.0);}
 sum}
fn octaves(detail:f32)->(i32,f32){let d=detail.max(0.0);(d.floor() as i32,d-d.floor())}

pub fn noise_fbm(p:&[f32],detail:f32,roughness:f32,lacunarity:f32,normalize:bool)->f32{
 let (full,rmd)=octaves(detail);let mut amp=1.0;let mut fscale=1.0;let mut sum=0.0;let mut norm=0.0;
 for _ in 0..=full{let q:Vec<f32>=p.iter().map(|x|x*fscale).collect();
  sum+=amp*snoise(&q);norm+=amp;amp*=roughness;fscale*=lacunarity;}
 if rmd>0.0{let q:Vec<f32>=p.iter().map(|x|x*fscale).collect();sum+=rmd*amp*snoise(&q);norm+=rmd*amp;}
 if normalize&&norm>0.0{sum/norm}else{sum}}
pub fn noise_multi_fractal(p:&[f32],detail:f32,roughness:f32,lacunarity:f32)->f32{
 let (full,rmd)=octaves(detail);let mut value=1.0;let mut pwr=1.0;let mut q=p.to_vec();
 for _ in 0..=full{value*=pwr*snoise(&q)+1.0;pwr*=roughness;for x in &mut q{*x*=lacunarity;}}
 if rmd>0.0{value*=rmd*pwr*snoise(&q)+1.0;}value}
pub fn noise_hetero_terrain(p:&[f32],detail:f32,roughness:f32,lacunarity:f32,offset:f32)->f32{
 let (full,rmd)=octaves(detail);let mut q=p.to_vec();
 let mut value=offset+snoise(&q);let mut pwr=roughness;
 for _ in 0..full{for x in &mut q{*x*=lacunarity;}
  let increment=(snoise(&q)+offset)*pwr*value;value+=increment;pwr*=roughness;}
 if rmd>0.0{for x in &mut q{*x*=lacunarity;}
  let increment=(snoise(&q)+offset)*pwr*value;value+=rmd*increment;}value}
pub fn noise_hybrid_multi_fractal(p:&[f32],detail:f32,roughness:f32,lacunarity:f32,offset:f32,gain:f32)->f32{
 let (full,rmd)=octaves(detail);let mut q=p.to_vec();
 let mut value=offset+snoise(&q);let mut weight=gain*value;let mut pwr=roughness;
 for _ in 0..full{for x in &mut q{*x*=lacunarity;}
  if weight>1.0{weight=1.0;}
  let signal=(snoise(&q)+offset)*pwr;value+=weight*signal;weight*=gain*signal;pwr*=roughness;}
 if rmd>0.0{for x in &mut q{*x*=lacunarity;}
  let signal=(snoise(&q)+offset)*pwr;value+=rmd*weight.min(1.0)*signal;}value}
pub fn noise_ridged_multi_fractal(p:&[f32],detail:f32,roughness:f32,lacunarity:f32,offset:f32,gain:f32)->f32{
 let (full,rmd)=octaves(detail);let mut q=p.to_vec();
 let mut signal=offset-snoise(&q).abs();signal*=signal;
 let mut value=signal;let mut weight=1.0;let mut pwr=roughness;
 for _ in 0..full{for x in &mut q{*x*=lacunarity;}
  weight=sat(signal*gain);signal=offset-snoise(&q).abs();signal*=signal;signal*=weight;
  value+=signal*pwr;pwr*=roughness;}
 if rmd>0.0{for x in &mut q{*x*=lacunarity;}
  signal=offset-snoise(&q).abs();value+=rmd*signal*signal*pwr;}value}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum FractalType{Fbm,Multi,Hetero,Hybrid,Ridged}
pub fn fractal(t:FractalType,p:&[f32],detail:f32,roughness:f32,lacunarity:f32,offset:f32,gain:f32)->f32{
 match t{FractalType::Fbm=>noise_fbm(p,detail,roughness,lacunarity,true),
 FractalType::Multi=>noise_multi_fractal(p,detail,roughness,lacunarity),
 FractalType::Hetero=>noise_hetero_terrain(p,detail,roughness,lacunarity,offset),
 FractalType::Hybrid=>noise_hybrid_multi_fractal(p,detail,roughness,lacunarity,offset,gain),
 FractalType::Ridged=>noise_ridged_multi_fractal(p,detail,roughness,lacunarity,offset,gain)}}
#[cfg(test)] mod tests{use super::*;#[test]fn finite_and_range(){
 for t in [FractalType::Fbm,FractalType::Multi,FractalType::Hetero,FractalType::Hybrid,FractalType::Ridged]{
  let v=fractal(t,&[0.3,0.7,0.1],3.5,0.5,2.0,1.0,1.0);assert!(v.is_finite());}
 let f=noise_fbm(&[0.3,0.7],4.0,0.5,2.0,true);assert!((-1.01..=1.01).contains(&f));}}
