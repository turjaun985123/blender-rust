//! Sync mutex for remote asset libraries.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/sync_mutex.py";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written-partial: OS file locking (fcntl/msvcrt) and atexit registration omitted; lock registry and _sync.lock semantics ported over stand-in lock handles";

use std::collections::HashMap;use std::path::{Path,PathBuf};
pub const LOCK_FILENAME:&str="_sync.lock";
#[derive(Debug)] pub struct LockHandle{pub path:PathBuf,pub released:bool}
#[derive(Default)] pub struct MutexRegistry{locks:HashMap<PathBuf,LockHandle>,pub atexit_registered:bool}
impl MutexRegistry{
 pub fn new()->Self{Self::default()}
 /// Lock library for syncing; false if another instance holds it. Not reentrant.
 /// `obtain` is the stand-in for the platform flock/msvcrt call.
 pub fn mutex_lock<F:FnMut(&Path)->bool>(&mut self,local_library_path:&Path,mut obtain:F)->bool{
  self.atexit_registered=true;
  assert!(!self.locks.contains_key(local_library_path),"Locks are not reentrant");
  let lockfile_path=local_library_path.join(LOCK_FILENAME);
  // Existence of the file is meaningless; only the OS lock communicates state.
  if std::fs::OpenOptions::new().write(true).create(true).truncate(true).open(&lockfile_path).is_err(){
   return false;}
  if !obtain(&lockfile_path){return false;}
  self.locks.insert(local_library_path.to_path_buf(),LockHandle{path:lockfile_path,released:false});true}
 pub fn mutex_unlock(&mut self,local_library_path:&Path){
  let mut handle=self.locks.remove(local_library_path).expect("library was not locked");
  handle.released=true; // closing releases the OS lock
  let _=std::fs::remove_file(&handle.path);}
 pub fn unlock_all(&mut self){let keys:Vec<PathBuf>=self.locks.keys().cloned().collect();
  for k in keys{self.mutex_unlock(&k);}}
 pub fn is_locked(&self,p:&Path)->bool{self.locks.contains_key(p)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn lock_cycle(){let dir=std::env::temp_dir().join("scr12_sync_mutex_test");
  std::fs::create_dir_all(&dir).unwrap();let mut r=MutexRegistry::new();
  assert!(r.mutex_lock(&dir,|_|true));assert!(r.is_locked(&dir));
  r.unlock_all();assert!(!r.is_locked(&dir));}}
