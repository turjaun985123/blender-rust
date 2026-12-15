//! Disk file hash service.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/disk_file_hash_service/hash_service.py";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written-partial: hashlib algorithms omitted (hasher is a stand-in trait); cache/stat/match logic ported";

use std::path::Path;
pub const HASH_BLOCK_SIZE:usize=1024*1024;
pub const HASH_RETAIN_AGE_DAYS:i64=180;
pub const KNOWN_ALGORITHMS:&[&str]=&["sha1","sha224","sha256","sha384","sha512","sha3_224",
 "sha3_256","sha3_384","sha3_512","blake2b","blake2s","md5"];
#[derive(Clone,Debug,PartialEq)] pub struct FileHashInfo{pub hexhash:String,
 pub file_size_bytes:u64,pub file_stat_mtime:f64}
pub trait Backend{
 fn open(&mut self);fn close(&mut self);
 fn fetch_hash(&self,filepath:&Path,algo:&str)->Option<FileHashInfo>;
 fn store_hash(&mut self,filepath:&Path,algo:&str,info:&FileHashInfo,cb:Option<&dyn Fn()>);
 fn mark_hash_as_fresh(&mut self,filepath:&Path,algo:&str);
 fn remove_older_than(&mut self,days:i64);}
pub trait Hasher{fn update(&mut self,block:&[u8]);fn hexdigest(&self)->String;}
pub struct DiskFileHashService<B:Backend>{pub backend:B,is_open:bool}
impl<B:Backend> DiskFileHashService<B>{
 pub fn new(backend:B)->Self{Self{backend,is_open:false}}
 pub fn open(&mut self){self.backend.open();self.is_open=true;}
 pub fn close(&mut self){if !self.is_open{return;}
  self.backend.remove_older_than(HASH_RETAIN_AGE_DAYS);
  self.backend.close();self.is_open=false;}
 pub fn get_hash<H:Hasher,F:Fn(&str)->Result<H,String>>(&mut self,filepath:&Path,algo:&str,make_hasher:F)
  ->Result<String,String>{
  if let Some(cached)=self.backend.fetch_hash(filepath,algo){
   if file_stat_matches(filepath,cached.file_size_bytes,cached.file_stat_mtime){
    self.backend.mark_hash_as_fresh(filepath,algo);return Ok(cached.hexhash);}}
  let fresh=hash_file(filepath,algo,make_hasher)?;
  self.backend.store_hash(filepath,algo,&fresh,None);Ok(fresh.hexhash)}
 pub fn store_hash(&mut self,filepath:&Path,algo:&str,info:&FileHashInfo,
  pre_write_callback:Option<&dyn Fn()>)->Result<(),String>{
  if pre_write_callback.is_none()
   &&!file_stat_matches(filepath,info.file_size_bytes,info.file_stat_mtime){
   return Err("to store a hash that does NOT match the file on disk, a pre_write_callback \
    function that ensures the file matches the to-be-stored info, MUST be passed".into());}
  self.backend.store_hash(filepath,algo,info,pre_write_callback);Ok(())}
 pub fn file_matches<H:Hasher,F:Fn(&str)->Result<H,String>>(&mut self,filepath:&Path,algo:&str,
  hexhash:&str,size_in_bytes:u64,make_hasher:F)->Result<bool,String>{
  let stat=std::fs::metadata(filepath).map_err(|e|e.to_string())?;
  if stat.len()!=size_in_bytes{return Ok(false);}
  Ok(self.get_hash(filepath,algo,make_hasher)?.to_lowercase()==hexhash.to_lowercase())}}
pub fn file_stat_matches(filepath:&Path,size:u64,mtime:f64)->bool{
 let Ok(stat)=std::fs::metadata(filepath)else{return false};
 stat.len()==size&&stat_mtime(&stat)==mtime}
pub fn stat_mtime(stat:&std::fs::Metadata)->f64{
 stat.modified().ok().and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok())
  .map(|d|d.as_secs_f64()).unwrap_or(0.0)}
pub fn hash_file<H:Hasher,F:Fn(&str)->Result<H,String>>(filepath:&Path,algo:&str,make_hasher:F)
 ->Result<FileHashInfo,String>{
 let stat=std::fs::metadata(filepath).map_err(|e|e.to_string())?;
 let mut hasher=get_hasher(algo,make_hasher)?;
 let data=std::fs::read(filepath).map_err(|e|e.to_string())?;
 for block in data.chunks(HASH_BLOCK_SIZE){hasher.update(block);}
 Ok(FileHashInfo{hexhash:hasher.hexdigest(),file_size_bytes:stat.len(),
  file_stat_mtime:stat_mtime(&stat)})}
pub fn get_hasher<H:Hasher,F:Fn(&str)->Result<H,String>>(algo:&str,make:F)->Result<H,String>{
 if !KNOWN_ALGORITHMS.contains(&algo){
  return Err(format!("Hash algorithm {algo:?} not available ({:?})",KNOWN_ALGORITHMS.join(", ")));}
 make(algo)}
#[cfg(test)] mod tests{use super::*;
 struct Sum(u64);impl Hasher for Sum{fn update(&mut self,b:&[u8]){self.0+=b.iter().map(|x|*x as u64).sum::<u64>();}
  fn hexdigest(&self)->String{format!("{:x}",self.0)}}
 #[test] fn unknown_algo(){assert!(get_hasher("nope",|_|Ok(Sum(0))).is_err());}}
