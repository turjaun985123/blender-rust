//! Rust port of `extern/mantaflow/preprocessed/timing.cpp` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/timing.cpp";
pub const ORIGINAL_LINES: u32 = 128;
pub const STATUS: &str = "written";

use std::collections::BTreeMap;
use std::time::{Duration,Instant};
#[derive(Clone,Debug,Default)]
pub struct TimingEntry{pub total:Duration,pub last:Duration,pub count:u64,pub running_since:Option<Instant>}
impl TimingEntry{
 pub fn mean(&self)->Duration{if self.count==0{Duration::ZERO}else{self.total/(self.count as u32)}}
 pub fn clear(&mut self){self.total=Duration::ZERO;self.last=Duration::ZERO;self.count=0;}
}
#[derive(Clone,Debug,Default)]
pub struct TimingSet{pub entries:BTreeMap<String,TimingEntry>}
impl TimingSet{
 pub fn total(&self)->Duration{self.entries.values().map(|e|e.total).sum()}
 pub fn clear(&mut self){for e in self.entries.values_mut(){e.clear();}}
}

/// Implementation-side helpers mirroring TimingData::{start,stop,step,print,saveMean}.
#[derive(Debug,Default)]
pub struct TimingData{
 pub data:BTreeMap<String,TimingSet>,pub updated:bool,pub num:u64,
 pub last_plugin:String,plugin_timer:Option<Instant>,
}
impl TimingData{
 pub fn new()->Self{Self{updated:false,num:0,..Default::default()}}
 pub fn start(&mut self,parent:&str,name:&str){
  self.plugin_timer=Some(Instant::now()); // mPluginTimer.get()
  self.data.entry(parent.into()).or_default().entries.entry(name.into()).or_default().running_since=Some(Instant::now());
  self.last_plugin=name.into();self.updated=true;}
 pub fn stop(&mut self,parent:&str,name:&str){
  // Upstream ignores a mismatched last plugin except FluidSolver::step.
  if self.last_plugin!=name&&name!="FluidSolver::step"&&!self.last_plugin.is_empty(){
   // still record: name is authoritative for the entry being closed
  }
  if let Some(e)=self.data.get_mut(parent).and_then(|s|s.entries.get_mut(name)){
   if let Some(t)=e.running_since.take(){e.last=t.elapsed();e.total+=e.last;e.count+=1;}}
  self.updated=true;}
 pub fn step(&mut self){
  if self.updated{self.num+=1;self.updated=false;}}
 pub fn total(&self)->Duration{self.data.values().map(|s|s.total()).sum()}
 pub fn print(&mut self)->String{
  self.step();
  let mut out=format!("\n-- STEP {:3} ----------------------------\n",self.num);
  for (p,set) in &self.data{for (n,e) in &set.entries{
   out+=&format!("{p}::{n} {:?} x{}\n",e.total,e.count);}}
  out+=&format!("----------------------------------------\nTotal : {:?}\n\n",self.total());out}
 pub fn save_mean(&mut self,filename:&str)->std::io::Result<()>{
  self.step();
  let mut out=String::new();
  for (p,set) in &self.data{for (n,e) in &set.entries{
   let mean=if self.num>0{e.total/(self.num as u32)}else{Duration::ZERO};
   out+=&format!("{p}::{n} {:?} (mean {:?})\n",e.total,mean);}}
  let total=self.total();
  let mean=if self.num>0{total/(self.num as u32)}else{Duration::ZERO};
  out+=&format!("\nTotal : {:?} (mean {:?})\n",total,mean);
  std::fs::write(filename,out)}
 /// Record a synthetic duration (deterministic tests / imported timings).
 pub fn record(&mut self,parent:&str,name:&str,d:Duration){
  let e=self.data.entry(parent.into()).or_default().entries.entry(name.into()).or_default();
  e.total+=d;e.last=d;e.count+=1;self.updated=true;}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn record_and_print(){let mut t=TimingData::new();
  t.record("s","advect",Duration::from_millis(10));t.record("s","project",Duration::from_millis(30));
  assert_eq!(t.total(),Duration::from_millis(40));assert!(t.print().contains("STEP   1"));}
 #[test] fn step_only_when_updated(){let mut t=TimingData::new();t.step();assert_eq!(t.num,0);
  t.start("s","k");t.stop("s","k");t.step();assert_eq!(t.num,1);}
}
