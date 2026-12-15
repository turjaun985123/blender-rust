//! Rust conversion of upstream Blender file `intern/cycles/util/time.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/time.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 188;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: rdtsc/QueryPerformanceCounter fast tick; monotonic clock used";

use std::sync::OnceLock;
use std::time::{Duration,Instant,SystemTime,UNIX_EPOCH};
fn epoch()->Instant{static E:OnceLock<Instant>=OnceLock::new();*E.get_or_init(Instant::now)}
/// Seconds since an arbitrary epoch (monotonic).
pub fn time_dt()->f64{epoch().elapsed().as_secs_f64()}
pub fn time_sleep(t:f64){if t>0.0{std::thread::sleep(Duration::from_secs_f64(t));}}
/// Fast tick counter (nanoseconds since epoch here) plus a CPU id stand-in.
pub fn time_fast_tick(last_cpu:&mut u32)->u64{*last_cpu=0;(time_dt()*1e9) as u64}
pub fn time_fast_frequency()->u64{1_000_000_000}
pub fn time_unix()->f64{SystemTime::now().duration_since(UNIX_EPOCH).map(|d|d.as_secs_f64()).unwrap_or(0.0)}
pub struct ScopedTimer{start:f64,value:Option<std::sync::Arc<std::sync::Mutex<f64>>>}
impl ScopedTimer{
 pub fn new()->Self{Self{start:time_dt(),value:None}}
 pub fn with_value(v:std::sync::Arc<std::sync::Mutex<f64>>)->Self{Self{start:time_dt(),value:Some(v)}}
 pub fn get_start(&self)->f64{self.start}
 pub fn get_time(&self)->f64{time_dt()-self.start}}
impl Default for ScopedTimer{fn default()->Self{Self::new()}}
impl Drop for ScopedTimer{fn drop(&mut self){
 if let Some(v)=&self.value{*v.lock().unwrap()=self.get_time();}}}
pub struct FastTimer{last_cpu:u32,last_value:u64}
impl FastTimer{
 pub fn new()->Self{let mut cpu=0;let v=time_fast_tick(&mut cpu);Self{last_cpu:cpu,last_value:v}}
 pub fn lap(&mut self)->Option<u64>{let mut cpu=0;let v=time_fast_tick(&mut cpu);
  let consistent=cpu==self.last_cpu;let delta=v.wrapping_sub(self.last_value);
  self.last_cpu=cpu;self.last_value=v;if consistent{Some(delta)}else{None}}}
impl Default for FastTimer{fn default()->Self{Self::new()}}
pub struct ScopedCallbackTimer<F:FnMut(f64)>{start:f64,callback:F}
impl<F:FnMut(f64)> ScopedCallbackTimer<F>{
 pub fn new(callback:F)->Self{Self{start:time_dt(),callback}}}
impl<F:FnMut(f64)> Drop for ScopedCallbackTimer<F>{
 fn drop(&mut self){let t=time_dt()-self.start;(self.callback)(t);}}
pub fn time_human_readable_from_seconds(seconds:f64)->String{
 if seconds<60.0{format!("{seconds:.1}s")}
 else if seconds<3600.0{format!("{}m {:02}s",(seconds/60.0) as u64,(seconds%60.0) as u64)}
 else{format!("{}h {:02}m {:02}s",(seconds/3600.0) as u64,((seconds%3600.0)/60.0) as u64,(seconds%60.0) as u64)}}
pub fn time_human_readable_to_seconds(s:&str)->f64{
 let mut total=0.0;let mut num=String::new();
 for c in s.chars(){
  if c.is_ascii_digit()||c=='.'{num.push(c);}
  else{let v:f64=num.parse().unwrap_or(0.0);num.clear();
   total+=match c{'h'=>v*3600.0,'m'=>v*60.0,'s'=>v,_=>0.0};}}
 if !num.is_empty(){total+=num.parse::<f64>().unwrap_or(0.0);} total}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 assert_eq!(time_human_readable_to_seconds("1h 2m 3s"),3723.0);
 assert!(time_dt()>=0.0);let timer=ScopedTimer::new();assert!(timer.get_time()>=0.0);}}
