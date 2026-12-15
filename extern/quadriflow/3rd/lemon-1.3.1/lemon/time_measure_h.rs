//! Time measurement: TimeStamp, Timer, TimeReport.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/time_measure.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/time_measure.h";
pub const ORIGINAL_LINES: u32 = 610;
pub const STATUS: &str = "written-partial: gettimeofday/times()/Win32 process CPU times omitted (real clock via Instant, user time approximated by real, system/child zero); TimeStamp arithmetic/format, Timer, TimeReport/NoTimeReport, runningTimeTest ported";
use std::fmt;
use std::time::Instant;
/// Output format for TimeStamp (global in the original).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Format{Real,User,System,ChildUser,ChildSystem,Cumulated,Total}
static FORMAT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(6);
/// TimeStamp: real/user/system/child times in seconds. stamp() reads
/// the wall clock via Instant anchored at first use; CPU times are
/// approximated by real time (see STATUS).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct TimeStamp{
    pub utime:f64,pub stime:f64,pub cutime:f64,pub cstime:f64,pub rtime:f64}
fn epoch()->Instant{
    use std::sync::OnceLock;
    static E:OnceLock<Instant>=OnceLock::new();
    *E.get_or_init(Instant::now)}
impl TimeStamp{
    pub fn new()->Self{Self::default()}
    pub fn now()->Self{let mut t=Self::new();t.stamp();t}
    pub fn set_format(f:Format){
        FORMAT.store(f as usize,std::sync::atomic::Ordering::Relaxed);}
    pub fn format()->Format{match FORMAT.load(std::sync::atomic::Ordering::Relaxed){
        0=>Format::Real,1=>Format::User,2=>Format::System,3=>Format::ChildUser,
        4=>Format::ChildSystem,5=>Format::Cumulated,_=>Format::Total}}
    pub fn stamp(&mut self){let r=epoch().elapsed().as_secs_f64();
        self.rtime=r;self.utime=r;self.stime=0.0;self.cutime=0.0;self.cstime=0.0;}
    pub fn reset(&mut self)->&mut Self{*self=Self::default();self}
    pub fn elapsed(&self)->Self{Self::now()-*self}
    pub fn user_time(&self)->f64{self.utime}
    pub fn system_time(&self)->f64{self.stime}
    pub fn c_user_time(&self)->f64{self.cutime}
    pub fn c_system_time(&self)->f64{self.cstime}
    pub fn real_time(&self)->f64{self.rtime}
    pub fn total_time(&self)->f64{
        self.utime+self.stime+self.cutime+self.cstime}
}
impl std::ops::Add for TimeStamp{type Output=Self;
    fn add(mut self,b:Self)->Self{self+=b;self}}
impl std::ops::AddAssign for TimeStamp{
    fn add_assign(&mut self,b:Self){self.utime+=b.utime;self.stime+=b.stime;
        self.cutime+=b.cutime;self.cstime+=b.cstime;self.rtime+=b.rtime;}}
impl std::ops::Sub for TimeStamp{type Output=Self;
    fn sub(mut self,b:Self)->Self{self-=b;self}}
impl std::ops::SubAssign for TimeStamp{
    fn sub_assign(&mut self,b:Self){self.utime-=b.utime;self.stime-=b.stime;
        self.cutime-=b.cutime;self.cstime-=b.cstime;self.rtime-=b.rtime;}}
impl std::ops::Mul<f64> for TimeStamp{type Output=Self;
    fn mul(mut self,b:f64)->Self{self*=b;self}}
impl std::ops::MulAssign<f64> for TimeStamp{
    fn mul_assign(&mut self,b:f64){self.utime*=b;self.stime*=b;
        self.cutime*=b;self.cstime*=b;self.rtime*=b;}}
impl std::ops::Div<f64> for TimeStamp{type Output=Self;
    fn div(mut self,b:f64)->Self{self/=b;self}}
impl std::ops::DivAssign<f64> for TimeStamp{
    fn div_assign(&mut self,b:f64){*self*=1.0/b;}}
impl fmt::Display for TimeStamp{
    fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{
        match Self::format(){
            Format::Real=>write!(f,"{}s",self.rtime),
            Format::User=>write!(f,"{}s",self.utime),
            Format::System=>write!(f,"{}s",self.stime),
            Format::ChildUser=>write!(f,"{}s",self.cutime),
            Format::ChildSystem=>write!(f,"{}s",self.cstime),
            Format::Cumulated=>write!(f,"{}s",self.total_time()),
            Format::Total=>write!(f,"{}s ({}+{}+{}+{}s)",self.total_time(),
                self.utime,self.stime,self.cutime,self.cstime)}}}
/// Timer: accumulates elapsed time across start/stop, halt/restart.
#[derive(Clone,Copy,Debug)]
pub struct Timer{running:bool,start_time:TimeStamp,accumulated:TimeStamp}
impl Default for Timer{fn default()->Self{Self::new(true)}}
impl Timer{
    pub fn new(run:bool)->Self{let mut t=Self{running:run,
        start_time:TimeStamp::new(),accumulated:TimeStamp::new()};t.reset();t}
    fn reset_stamp(&mut self){
        if self.running{self.start_time.stamp();}else{self.start_time.reset();}}
    pub fn reset(&mut self){self.accumulated.reset();self.reset_stamp();}
    pub fn start(&mut self){if !self.running{self.running=true;
        self.start_time.stamp();}}
    pub fn stop(&mut self){if self.running{self.accumulated+=
        TimeStamp::now()-self.start_time;self.running=false;}}
    pub fn halt(&mut self){self.stop();}
    pub fn restart(&mut self){self.reset();self.running=true;
        self.start_time.stamp();}
    pub fn running(&self)->bool{self.running}
    pub fn elapsed(&self)->TimeStamp{
        if self.running{self.accumulated+(TimeStamp::now()-self.start_time)}
        else{self.accumulated}}
    pub fn user_time(&self)->f64{self.elapsed().user_time()}
    pub fn system_time(&self)->f64{self.elapsed().system_time()}
    pub fn c_user_time(&self)->f64{self.elapsed().c_user_time()}
    pub fn c_system_time(&self)->f64{self.elapsed().c_system_time()}
    pub fn real_time(&self)->f64{self.elapsed().real_time()}
}
impl From<Timer> for TimeStamp{fn from(t:Timer)->Self{t.elapsed()}}
/// TimeReport: Timer that prints "<title>: <time>" on drop when active.
pub struct TimeReport{pub timer:Timer,title:String,active:bool,reported:bool}
impl TimeReport{
    pub fn new(title:&str,run:bool,active:bool)->Self{
        Self{timer:Timer::new(run),title:title.to_string(),active,reported:false}}
    pub fn active(&self)->bool{self.active}
    pub fn set_active(&mut self,a:bool){self.active=a;}
    pub fn title(&self)->&str{&self.title}
    pub fn report(&mut self)->String{self.reported=true;
        format!("{}: {}",self.title,self.timer.elapsed())}
    pub fn reset(&mut self){self.timer.reset();}
    pub fn start(&mut self){self.timer.start();}
    pub fn stop(&mut self){self.timer.stop();}
    pub fn halt(&mut self){self.timer.halt();}
    pub fn restart(&mut self){self.timer.restart();}
}
impl Drop for TimeReport{
    fn drop(&mut self){if self.active&&!self.reported{
        eprintln!("{}: {}",self.title,self.timer.elapsed());}}}
/// NoTimeReport: drop-in no-op with the same interface.
#[derive(Clone,Copy,Debug,Default)]
pub struct NoTimeReport;
impl NoTimeReport{
    pub fn new(_title:&str)->Self{Self}
    pub fn reset(&mut self){}
    pub fn start(&mut self){}
    pub fn stop(&mut self){}
    pub fn halt(&mut self){}
    pub fn restart(&mut self){}
    pub fn user_time(&self)->f64{0.0}
    pub fn system_time(&self)->f64{0.0}
    pub fn c_user_time(&self)->f64{0.0}
    pub fn c_system_time(&self)->f64{0.0}
    pub fn real_time(&self)->f64{0.0}
}
impl From<NoTimeReport> for TimeStamp{fn from(_:NoTimeReport)->Self{TimeStamp::new()}}
/// runningTimeTest: run f repeatedly (doubling) until min_time seconds
/// elapsed; returns per-run time, optionally total runs/full time.
pub fn running_time_test<F:FnMut()>(mut f:F,min_time:f64)
    ->(TimeStamp,u32,TimeStamp){
    let mut num:u32=1;let full_start=TimeStamp::now();
    loop{
        let t=Timer::new(true);
        for _ in 0..num{f();}
        let elapsed=t.elapsed();
        if elapsed.real_time()>=min_time||num>=1<<30{
            let full=TimeStamp::now()-full_start;
            return (elapsed/num as f64,num,full);}
        num*=2;}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn timer(){let mut t=Timer::new(true);
  let mut x=0u64;for i in 0..1000{x+=i;} assert!(x>0);
  t.stop();assert!(!t.running());assert!(t.real_time()>=0.0);
  let a=TimeStamp{utime:1.0,stime:2.0,cutime:3.0,cstime:4.0,rtime:5.0};
  assert_eq!((a*2.0).total_time(),20.0);
  assert_eq!((a/2.0).real_time(),2.5);
  let (per,num,_)=running_time_test(||{},0.0);
  assert!(num>=1&&per.real_time()>=0.0);}}
