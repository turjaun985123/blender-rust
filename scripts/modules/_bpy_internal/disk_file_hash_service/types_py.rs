//! Disk file hash service types.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/disk_file_hash_service/types.py";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

use std::path::Path;
#[derive(Clone,Debug,PartialEq)] pub struct FileHashInfo{pub hexhash:String,
 pub file_size_bytes:u64,pub file_stat_mtime:f64}
pub trait DiskFileHashBackend{
 fn open(&mut self); fn close(&mut self);
 fn fetch_hash(&self,filepath:&Path,hash_algorithm:&str)->Option<FileHashInfo>;
 fn store_hash(&mut self,filepath:&Path,hash_algorithm:&str,hash_info:&FileHashInfo,
  pre_write_callback:Option<&dyn Fn()>);
 fn mark_hash_as_fresh(&mut self,filepath:&Path,hash_algorithm:&str);
 fn remove_older_than(&mut self,days:i64);}
#[cfg(test)] mod tests{use super::*;
 #[test] fn info(){let i=FileHashInfo{hexhash:"ab".into(),file_size_bytes:3,file_stat_mtime:1.5};
  assert_eq!(i.file_size_bytes,3);}}
