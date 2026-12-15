//! Logging init/debug/verbosity state (glog/gflags stand-in).
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/logging.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/logging.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicBool,AtomicI32,Ordering};
static INITIALISED:AtomicBool=AtomicBool::new(false);
static VERBOSITY:AtomicI32=AtomicI32::new(0);
static VERBOSITY_SET:AtomicBool=AtomicBool::new(false);
static PROGRAM:std::sync::Mutex<String>=std::sync::Mutex::new(String::new());
pub fn is_verbosity_set()->bool{VERBOSITY_SET.load(Ordering::SeqCst)}
pub fn init_logging(argv0:&str){
 if let Ok(mut p)=PROGRAM.lock(){*p=argv0.to_string();}
 INITIALISED.store(true,Ordering::SeqCst);
 if !is_verbosity_set(){VERBOSITY.store(0,Ordering::SeqCst);}}
pub fn start_debug_logging(){set_logging_verbosity(3);}
pub fn set_logging_verbosity(verbosity:i32){
 VERBOSITY.store(verbosity,Ordering::SeqCst);
 VERBOSITY_SET.store(true,Ordering::SeqCst);}
pub fn verbosity()->i32{VERBOSITY.load(Ordering::SeqCst)}
pub fn is_initialised()->bool{INITIALISED.load(Ordering::SeqCst)}
pub fn should_log(level:i32)->bool{is_initialised()&&level<=verbosity()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn state(){init_logging("blender");assert!(is_initialised());
  set_logging_verbosity(2);assert_eq!(verbosity(),2);assert!(should_log(1));
  assert!(!should_log(5));start_debug_logging();assert_eq!(verbosity(),3);}}
