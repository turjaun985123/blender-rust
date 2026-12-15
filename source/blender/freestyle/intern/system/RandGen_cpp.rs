//! Rust port of `source/blender/freestyle/intern/system/RandGen.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/RandGen.cpp";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written-partial: global state as instance struct; constants verified X0=0x330E A=0xE66D/0xDEEC/5 C=0xB";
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
#[cfg(test)] mod tests{use super::*;#[test] fn deterministic(){let mut a=RandGen::default();a.srand48(42);let mut b=RandGen::default();b.srand48(42);assert_eq!(a.drand48(),b.drand48());let v=a.drand48();assert!((0.0..1.0).contains(&v));}}
