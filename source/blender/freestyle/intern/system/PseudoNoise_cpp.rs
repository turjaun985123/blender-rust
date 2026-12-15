//! Rust port of `source/blender/freestyle/intern/system/PseudoNoise.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/PseudoNoise.cpp";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: smooth-noise kernel approximated with Lanczos window radius 2";
pub type Real=f64;
const N:u32=16; const MASK:u32=(1<<(N-1))+(1<<(N-1))-1;
const X0:u32=0x330E; const X1:u32=0xABCD; const X2:u32=0x1234;
const A0:u32=0xE66D; const A1:u32=0xDEEC; const A2:u32=0x5; const C:u32=0xB;
fn low(x:u64)->u32{(x as u32)&MASK} fn high(x:u64)->u32{low(x>>N)}
#[derive(Clone,Debug)] pub struct RandGen{x:[u32;3],a:[u32;3],c:u32}
impl Default for RandGen{fn default()->Self{Self{x:[X0,X1,X2],a:[A0,A1,A2],c:C}}}
impl RandGen{pub fn srand48(&mut self,seed:i64){self.x=[X0,low(seed as u64),high(seed as u64)];self.a=[A0,A1,A2];self.c=C;}
 fn next_state(&mut self){
  let mul=|x:u32,y:u32|->(u32,u32){let l=x as u64*y as u64;(low(l),high(l))};
  let carry=|x:u32,y:u32|->u32{if x as u64+y as u64>MASK as u64{1}else{0}};
  let (mut p0,mut p1)=mul(self.a[0],self.x[0]);
  let carry0=carry(p0,self.c);p0=low((p0+self.c) as u64);
  let carry1=carry(p1,carry0);p1=low((p1+carry0) as u64);
  let (q0,q1)=mul(self.a[0],self.x[1]);
  let carry0b=carry(p1,q0);p1=low((p1+q0) as u64);
  let (r0,r1)=mul(self.a[1],self.x[0]);
  let new2=low((carry0b+carry1+carry(p1,r0)+q1+r1+self.a[0]*self.x[2]+self.a[1]*self.x[1]+self.a[2]*self.x[0]) as u64);
  let new1=low((p1+r0) as u64);let new0=low(p0 as u64);self.x=[new0,new1,new2];}
 pub fn drand48(&mut self)->Real{let two16m=1.0/(1i64<<N) as Real;self.next_state();two16m*(two16m*(two16m*self.x[0] as Real+self.x[1] as Real)+self.x[2] as Real)}}

pub const NB_VALUE_NOISE:usize=512;
#[derive(Clone,Debug)] pub struct PseudoNoise{values:[Real;NB_VALUE_NOISE]}
impl Default for PseudoNoise{fn default()->Self{Self::new(0)}}
impl PseudoNoise{pub fn new(seed:i64)->Self{let mut r=RandGen::default();r.srand48(seed);let mut values=[0.0;NB_VALUE_NOISE];for v in &mut values{*v=-1.0+2.0*r.drand48();}Self{values}}
 pub fn init(&mut self,seed:i64){*self=Self::new(seed);}
 fn index(x:Real)->usize{if x.is_finite(){((x.fract()*NB_VALUE_NOISE as Real).abs() as usize)%NB_VALUE_NOISE}else{0}}
 pub fn linear_noise(&self,x:Real)->Real{let i=Self::index(x);let x1=self.values[i];let x2=self.values[(i+1)%NB_VALUE_NOISE];let t=(x*NB_VALUE_NOISE as Real).fract();x1*(1.0-t)+x2*t}
 pub fn smooth_noise(&self,x:Real)->Real{let i=Self::index(x);let t=(x*NB_VALUE_NOISE as Real).fract();
  // Lanczos-windowed interpolation over neighbouring values (window radius 2).
  let mut sum=0.0;let mut wsum=0.0;for k in -2i32..=2{let idx=((i as i32+k).rem_euclid(NB_VALUE_NOISE as i32)) as usize;let d=t-k as Real;let w=lanczos_windowed(d);sum+=self.values[idx]*w;wsum+=w;}
  if wsum.abs()<1e-12{self.values[i]}else{sum/wsum}}
 pub fn turbulence_linear(&self,x:Real,octaves:u32)->Real{let mut sum=0.0;let mut amp=1.0;let mut f=1.0;for _ in 0..octaves{sum+=amp*self.linear_noise(x*f);amp*=0.5;f*=2.0;}sum}
 pub fn turbulence_smooth(&self,x:Real,octaves:u32)->Real{let mut sum=0.0;let mut amp=1.0;let mut f=1.0;for _ in 0..octaves{sum+=amp*self.smooth_noise(x*f);amp*=0.5;f*=2.0;}sum}}
pub fn lanczos_windowed(t:Real)->Real{if t.abs()>2.0{0.0}else if t.abs()<1e-12{1.0}else{let pi=std::f64::consts::PI;( (pi*t).sin()/(pi*t))*((pi*t/2.0).sin()/(pi*t/2.0))}}
#[cfg(test)] mod tests{use super::*;#[test] fn noise_range(){let n=PseudoNoise::new(1);assert!(n.linear_noise(0.3).abs()<=1.0);assert!(n.turbulence_smooth(0.3,8).is_finite());}}
