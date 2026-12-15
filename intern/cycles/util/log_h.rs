//! Rust equivalent of upstream `intern/cycles/util/log.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/log.h";
pub const ORIGINAL_LINES: u32 = 169;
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

use std::sync::atomic::{AtomicI32,Ordering};
pub static LOG_LEVEL:AtomicI32=AtomicI32::new(LogLevel::InfoImportant as i32);
pub fn log_level()->LogLevel{match LOG_LEVEL.load(Ordering::Relaxed){
 0=>LogLevel::Fatal,1=>LogLevel::Dfatal,2=>LogLevel::Error,3=>LogLevel::Derror,
 4=>LogLevel::Warning,5=>LogLevel::Dwarning,6=>LogLevel::InfoImportant,
 7=>LogLevel::Info,8=>LogLevel::Debug,9=>LogLevel::Trace,_=>LogLevel::Unknown}}
pub fn log_level_set(level:LogLevel){LOG_LEVEL.store(level as i32,Ordering::Relaxed);}
pub fn log_is_on(level:LogLevel)->bool{(level as i32)<=(log_level() as i32)}
pub struct LogMessage{level:LogLevel,file_line:String,func:String,buffer:String}
impl LogMessage{pub fn new(level:LogLevel,file_line:&str,func:&str)->Self{
  Self{level,file_line:file_line.into(),func:func.into(),buffer:String::new()}}
 pub fn stream(&mut self)->&mut String{&mut self.buffer}}
impl Drop for LogMessage{fn drop(&mut self){
 log_message_sink(self.level,&self.file_line,&self.func,&self.buffer);}}
// The sink is provided by the companion log implementation in a full build;
// here it prints directly so this header equivalent stands alone.
pub fn log_message_sink(level:LogLevel,_file_line:&str,_func:&str,msg:&str){
 if (level as i32)>=(LogLevel::Info as i32){println!("{msg}");}
 else{eprintln!("{}: {msg}",log_level_to_string(level));}}
pub fn log_if(level:LogLevel,cond:bool,msg:&str){if log_is_on(level)&&cond{
 log_message_sink(level,"","",msg);}}
#[derive(Clone,Copy,Debug)] pub struct Int2{pub x:i32,pub y:i32}
#[derive(Clone,Copy,Debug)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl std::fmt::Display for Int2{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
 write!(f,"({}, {})",self.x,self.y)}}
impl std::fmt::Display for Float3{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
 write!(f,"({}, {}, {})",self.x,self.y,self.z)}}
impl std::fmt::Display for Float4{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
 write!(f,"({}, {}, {}, {})",self.x,self.y,self.z,self.w)}}
pub fn dcheck_not_null<T>(value:Option<T>,_expr:&str)->Option<T>{value}
#[cfg(test)] mod tests{use super::*;
 #[test] fn levels(){assert_eq!(LogLevel::Fatal as i32,0);
  assert_eq!(LogLevel::Trace as i32,9);assert_eq!(LogLevel::Unknown as i32,-1);
  assert_eq!(log_string_to_level("DEBUG"),LogLevel::Debug);
  assert_eq!(log_level_to_string(LogLevel::Derror),"ERROR");
  assert_eq!(format!("{}",Int2{x:1,y:2}),"(1, 2)");}}
