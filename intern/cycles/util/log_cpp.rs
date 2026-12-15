//! Rust equivalent of upstream `intern/cycles/util/log.cpp` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/log.cpp";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] #[repr(i32)]
pub enum LogLevel{Fatal=0,Dfatal=1,Error=2,Derror=3,Warning=4,Dwarning=5,
 InfoImportant=6,Info=7,Debug=8,Trace=9,Unknown=-1}
pub type LogFunction=fn(LogLevel,&str,&str,&str);
pub fn log_level_to_string(level:LogLevel)->&'static str{use LogLevel::*;
 match level{Fatal|Dfatal=>"FATAL",Error|Derror=>"ERROR",Warning|Dwarning=>"WARNING",
  InfoImportant|Info=>"INFO",Debug=>"DEBUG",Trace=>"TRACE",Unknown=>"UNKNOWN"}}
pub fn log_string_to_level(s:&str)->LogLevel{match s.to_ascii_lowercase().as_str(){
 "fatal"=>LogLevel::Fatal,"error"=>LogLevel::Error,"warning"=>LogLevel::Warning,
 "info"=>LogLevel::Info,"debug"=>LogLevel::Debug,"trace"=>LogLevel::Trace,
 _=>LogLevel::Unknown}}

use std::io::Write as _;
use std::sync::atomic::{AtomicI32,Ordering};
use std::sync::Mutex;
use std::time::Instant;
pub static LOG_LEVEL:AtomicI32=AtomicI32::new(LogLevel::InfoImportant as i32);
static LOG_FUNCTION:Mutex<Option<LogFunction>>=Mutex::new(None);
static LOG_START:Mutex<Option<Instant>>=Mutex::new(None);
pub fn log_init(func:Option<LogFunction>){
 *LOG_FUNCTION.lock().unwrap()=func;
 *LOG_START.lock().unwrap()=Some(Instant::now());}
pub fn log_level_set(level:LogLevel){LOG_LEVEL.store(level as i32,Ordering::Relaxed);}
pub fn log_level_set_str(level:&str){let new=log_string_to_level(level);
 if new==LogLevel::Unknown{log_message(LogLevel::Error,"","",
   &format!("Unknown log level specified: {level}"));return;}
 log_level_set(new);}
fn elapsed_string()->String{let start=LOG_START.lock().unwrap();
 let secs=start.map(|t|t.elapsed().as_secs_f64()).unwrap_or(0.0);
 let total=secs as u64;format!("{:02}:{:02}:{:02}.{:03}",
  total/3600,(total/60)%60,total%60,((secs.fract())*1000.0) as u64)}
fn log_default(level:LogLevel,time:&str,msg:&str){
 if (level as i32)>=(LogLevel::Info as i32){println!("{time} | {msg}");}
 else{let _=std::io::stdout().flush();
  eprintln!("{time} | {}: {msg}",log_level_to_string(level));}}
pub fn log_message(level:LogLevel,file_line:&str,func:&str,msg:&str){
 debug_assert!((level as i32)<=(LOG_LEVEL.load(Ordering::Relaxed)));
 if let Some(f)=*LOG_FUNCTION.lock().unwrap(){f(level,file_line,func,msg);return;}
 let time=elapsed_string();
 if !msg.contains('\n'){log_default(level,&time,msg);return;}
 for line in msg.split('\n'){log_default(level,&time,line);}
 if matches!(level,LogLevel::Fatal|LogLevel::Dfatal){std::process::abort();}}
#[derive(Clone,Copy,Debug)] pub struct Int2{pub x:i32,pub y:i32}
#[derive(Clone,Copy,Debug)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl std::fmt::Display for Int2{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
 write!(f,"({}, {})",self.x,self.y)}}
impl std::fmt::Display for Float3{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
 write!(f,"({}, {}, {})",self.x,self.y,self.z)}}
impl std::fmt::Display for Float4{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
 write!(f,"({}, {}, {}, {})",self.x,self.y,self.z,self.w)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn level_names(){assert_eq!(log_string_to_level("warning"),LogLevel::Warning);
  assert_eq!(log_string_to_level("nope"),LogLevel::Unknown);
  log_init(None);log_level_set(LogLevel::Debug);
  assert_eq!(LOG_LEVEL.load(Ordering::Relaxed),8);}}
