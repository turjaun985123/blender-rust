//! Rust port of `extern/mantaflow/preprocessed/timing.h` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/timing.h";
pub const ORIGINAL_LINES: u32 = 157;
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

#[derive(Debug,Default)]
pub struct TimingData{
 pub data:BTreeMap<String,TimingSet>, // keyed by solver/parent name
 pub updated:bool,pub num:u64,pub last_plugin:String,
 plugin_started:Option<Instant>,
}
impl TimingData{
 pub fn new()->Self{Self::default()}
 pub fn start(&mut self,parent:&str,name:&str){
  self.plugin_started=Some(Instant::now());
  let e=self.data.entry(parent.to_string()).or_default().entries.entry(name.to_string()).or_default();
  e.running_since=Some(Instant::now());self.last_plugin=name.to_string();self.updated=true;}
 pub fn stop(&mut self,parent:&str,name:&str){
  if let Some(set)=self.data.get_mut(parent){
   if let Some(e)=set.entries.get_mut(name){
    if let Some(t)=e.running_since.take(){e.last=t.elapsed();e.total+=e.last;e.count+=1;}}}
  self.updated=true;}
 pub fn step(&mut self){if self.updated{self.num+=1;self.updated=false;}}
 pub fn print(&mut self)->String{self.render(false)}
 pub fn save_mean(&mut self)->String{self.render(true)}
 fn render(&mut self,mean:bool)->String{
  self.step();
  let mut out=format!("\n-- STEP {:3} ----------------------------\n",self.num);
  let mut grand=Duration::ZERO;
  for (parent,set) in &self.data{
   for (name,e) in &set.entries{
    grand+=e.total;
    if mean&&self.num>0{out+=&format!("{parent} {name}: {:?} (mean {:?})\n",e.total,e.total/(self.num as u32));}
    else{out+=&format!("{parent} {name}: {:?}\n",e.total);}}}
  out+="----------------------------------------\n";
  if mean&&self.num>0{out+=&format!("Total : {:?} (mean {:?})\n\n",grand,grand/(self.num as u32));}
  else{out+=&format!("Total : {:?}\n\n",grand);}
  out}
}
/// PbClass-facing facade (`Timings` in upstream).
#[derive(Debug,Default)] pub struct Timings{pub inner:TimingData}
impl Timings{
 pub fn new()->Self{Self::default()}
 pub fn display(&mut self)->String{self.inner.print()}
 pub fn save_mean(&mut self,file:&str)->std::io::Result<()>{
  let text=self.inner.save_mean();std::fs::write(file,text)}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn start_stop_step(){let mut t=TimingData::new();t.start("solver","advect");t.stop("solver","advect");
  let s=t.print();assert!(s.contains("advect"));assert_eq!(t.num,1);}
 #[test] fn mean_render(){let mut t=Timings::new();t.inner.start("s","k");t.inner.stop("s","k");
  assert!(t.inner.save_mean().contains("mean"));}
}
