//! Timer/TimeStamp measurement and runningTimeTest repetition counting.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/time_measure_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/time_measure_test.cc";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: LEMON Timer user/system-time split omitted; real-time Timer, TimeStamp and runningTimeTest ported";
use std::time::{Duration,Instant};
#[derive(Clone,Debug)]
pub struct Timer{start:Instant}
impl Timer{
 pub fn new()->Self{Self{start:Instant::now()}}
 pub fn real_time(&self)->f64{self.start.elapsed().as_secs_f64()}
 pub fn reset(&mut self){self.start=Instant::now();}}
impl std::fmt::Display for Timer{
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
  write!(f,"{:.4}s",self.real_time())}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct TimeStamp(pub Duration);
impl TimeStamp{
 pub fn seconds(&self)->f64{self.0.as_secs_f64()}}
impl std::fmt::Display for TimeStamp{
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
  write!(f,"{:.4}s",self.seconds())}}
pub fn f()->f64{let mut d=0.0;for _ in 0..1000{d+=0.1;}d}
pub fn g()->usize{ // 1000 timestamp constructions, as in the original
 let t=Timer::new();let mut n=0;
 for _ in 0..1000{let _x=TimeStamp(t.start.elapsed());n+=1;}n}
/// Run `func` until `limit` seconds elapse; returns per-run stamp, count
/// and total stamp (original runningTimeTest(f,0.1,&n,&full)).
pub fn running_time_test<F:FnMut()>(mut func:F,limit:f64)->(TimeStamp,u32,TimeStamp){
 let start=Instant::now();let mut n=0u32;
 while start.elapsed().as_secs_f64()<limit{func();n+=1;}
 let total=start.elapsed();
 let per=if n>0{total/n}else{total};
 (TimeStamp(per),n,TimeStamp(total))}
pub fn main()->i32{
 let t=Timer::new();let mut n=0u64;
 while t.real_time()<0.1{n+=1;}
 println!("{t} ({n} time queries)");
 let (stamp,count,full)=running_time_test(||{let _=f();},0.1);
 println!("{stamp} ({count} tests)\nTotal: {full}");
 let (stamp,count,full)=running_time_test(||{let _=g();},0.1);
 println!("{stamp} ({count} tests)\nTotal: {full}");
 if n>0&&count>0{0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn timing(){let (per,n,total)=running_time_test(||{let _=f();},0.01);
  assert!(n>0);assert!(total.seconds()>=0.01);assert!(per.seconds()>=0.0);
  assert!((f()-100.0).abs()<1e-6);assert_eq!(g(),1000);}}
