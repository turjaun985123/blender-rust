//! File mutex locking with retry.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/filesystem/locking.py";
pub const ORIGINAL_LINES: u32 = 130;
pub const STATUS: &str = "written-partial: OS file locking (fcntl/msvcrt) omitted; retry/open semantics ported over stand-in lock callback";

use std::path::{Path,PathBuf};
#[derive(Debug)] pub struct MutexAcquisitionError(pub String);
impl std::fmt::Display for MutexAcquisitionError{
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{}",self.0)}}
impl std::error::Error for MutexAcquisitionError{}
#[derive(Debug)] pub struct LockedFile{pub path:PathBuf,pub mode:String}
/// Open + exclusively lock; None when another process holds it. Mode must be binary.
/// `obtain` stands in for flock/msvcrt.locking on the first byte.
pub fn mutex_lock_and_open<F:FnMut(&Path)->bool>(file_path:&Path,mode:&str,mut obtain:F)
 ->Option<LockedFile>{
 assert!(mode.contains('b'),"mode must include 'b' for binary");
 let open_result=if mode.contains('r'){std::fs::File::open(file_path).map(|_|())}
  else{std::fs::OpenOptions::new().write(true).create(true).truncate(mode.contains('w'))
   .open(file_path).map(|_|())};
 if open_result.is_err(){return None;}
 if !obtain(file_path){return None;}
 Some(LockedFile{path:file_path.to_path_buf(),mode:mode.into()})}
pub fn unlock_and_close(_file:LockedFile){} // closing releases the OS lock
pub fn mutex_lock_and_open_with_retry<F:FnMut(&Path)->bool,S:FnMut(f64)>(
 file_path:&Path,mode:&str,max_tries:usize,wait_time_sec:f64,mut obtain:F,mut sleep:S)
 ->Result<LockedFile,MutexAcquisitionError>{
 if mode.contains('r')&&!file_path.exists(){
  return Err(MutexAcquisitionError(format!("FileNotFound: {}",file_path.display())));}
 for _ in 0..max_tries{
  if let Some(f)=mutex_lock_and_open(file_path,mode,&mut obtain){return Ok(f);}
  sleep(wait_time_sec);}
 Err(MutexAcquisitionError(format!("could not open & lock file {}",file_path.display())))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn retry(){let dir=std::env::temp_dir().join("scr12_locking_test");
  std::fs::create_dir_all(&dir).unwrap();let p=dir.join("meta.json");
  let mut attempts=0;
  let f=mutex_lock_and_open_with_retry(&p,"wb",3,0.0,|_|{attempts+=1;attempts>=2},|_|{}).unwrap();
  assert_eq!(attempts,2);unlock_and_close(f);
  assert!(mutex_lock_and_open_with_retry(&dir.join("nope"),"rb",1,0.0,|_|true,|_|{}).is_err());}}
