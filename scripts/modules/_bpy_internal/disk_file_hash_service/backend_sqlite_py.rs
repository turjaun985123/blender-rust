//! SQLite backend for disk file hash service.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/disk_file_hash_service/backend_sqlite.py";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written-partial: sqlite3 driver omitted; schema, SQL statements, pragmas and in-memory backend semantics ported over stand-ins";

use std::collections::HashMap;use std::path::{Path,PathBuf};
pub const DB_TIMEOUT_MSEC:u32=5000;
pub const DB_SCHEMA_VERSION:u32=1;
pub const CREATE_SCHEMA_V1:&str="BEGIN EXCLUSIVE;\nCREATE TABLE IF NOT EXISTS files (\n    file_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,\n    path TEXT UNIQUE NOT NULL\n);\nCREATE TABLE IF NOT EXISTS hashes (\n    file_id INTEGER NOT NULL,\n    hash_algo VARCHAR(10) NOT NULL,\n    hexdigest TEXT NOT NULL,\n    size_in_bytes BIGINT NOT NULL,\n    file_stat_mtime FLOAT NOT NULL,\n    last_checked DATETIME NOT NULL,\n    PRIMARY KEY(file_id, hash_algo)\n    FOREIGN KEY(file_id) REFERENCES files(file_id) ON DELETE CASCADE ON UPDATE CASCADE\n);\nCOMMIT;\n";
pub const PRAGMAS:&[&str]=&["PRAGMA busy_timeout = 5000","PRAGMA foreign_keys = 1",
 "PRAGMA journal_mode = WAL","PRAGMA synchronous = normal"];
pub const SQL_FETCH:&str="SELECT h.size_in_bytes, h.hexdigest, h.file_stat_mtime FROM files f INNER JOIN hashes h USING (file_id) WHERE f.path=? AND h.hash_algo=?";
pub const SQL_UPSERT_FILE:&str="INSERT INTO files (path) values (?) ON CONFLICT DO UPDATE SET file_id=file_id RETURNING file_id";
pub const SQL_UPSERT_HASH:&str="INSERT INTO hashes (file_id, hash_algo, hexdigest, size_in_bytes, file_stat_mtime, last_checked) VALUES (:file_id, :hash_algo, :hex, :size, :mtime, :now) ON CONFLICT DO UPDATE SET hexdigest=:hex, size_in_bytes=:size, file_stat_mtime=:mtime, last_checked=:now";
pub const SQL_MARK_FRESH:&str="UPDATE hashes SET last_checked=? WHERE file_id = (SELECT file_id FROM files WHERE path=?) AND hash_algo=?";
pub const SQL_DELETE_OLD_HASHES:&str="DELETE FROM hashes WHERE last_checked<?";
pub const SQL_DELETE_ORPHAN_FILES:&str="DELETE FROM files WHERE file_id IN (SELECT f.file_id FROM files f LEFT JOIN hashes h USING (file_id) GROUP BY f.file_id HAVING count(h.file_id) == 0)";
#[derive(Clone,Debug,PartialEq)] pub struct FileHashInfo{pub hexhash:String,
 pub file_size_bytes:u64,pub file_stat_mtime:f64}
#[derive(Clone,Debug)] struct Row{info:FileHashInfo,last_checked_unix:i64}
pub struct SqliteBackend{pub dbfile_path:PathBuf,storage_path:PathBuf,
 pub is_open:bool,rows:HashMap<(String,String),Row>,pub now_unix:i64}
impl SqliteBackend{
 pub fn new(storage_path:&Path)->Self{
  assert!(!storage_path.is_dir(),"SQLite back-end expects a directory + file prefix as storage path");
  assert!(storage_path.is_absolute(),"SQLite back-end needs an absolute storage path");
  let stem=storage_path.file_stem().map(|s|s.to_string_lossy().into_owned()).unwrap_or_default();
  Self{dbfile_path:storage_path.with_file_name(format!("{stem}_v{DB_SCHEMA_VERSION}.sqlite")),
   storage_path:storage_path.to_path_buf(),is_open:false,rows:HashMap::new(),now_unix:0}}
 pub fn repr(&self)->String{format!("SQLiteBackend({:?})",self.storage_path)}
 pub fn open(&mut self)->std::io::Result<()>{
  if let Some(p)=self.dbfile_path.parent(){std::fs::create_dir_all(p)?;}
  // RW + RO connections and CREATE_SCHEMA_V1 in the original; stand-in marks open.
  self.is_open=true;Ok(())}
 pub fn close(&mut self){self.is_open=false;} // RO closed first, RW last (WAL checkpoint)
 pub fn fetch_hash(&self,filepath:&Path,algo:&str)->Option<FileHashInfo>{
  self.rows.get(&(filepath.to_string_lossy().into_owned(),algo.into())).map(|r|r.info.clone())}
 pub fn store_hash(&mut self,filepath:&Path,algo:&str,info:&FileHashInfo,cb:Option<&dyn Fn()>){
  if let Some(cb)=cb{cb();} // inside the RW transaction, before writing
  self.rows.insert((filepath.to_string_lossy().into_owned(),algo.into()),
   Row{info:info.clone(),last_checked_unix:self.now_unix});}
 pub fn mark_hash_as_fresh(&mut self,filepath:&Path,algo:&str){
  if let Some(r)=self.rows.get_mut(&(filepath.to_string_lossy().into_owned(),algo.into())){
   r.last_checked_unix=self.now_unix;}}
 pub fn remove_older_than(&mut self,days:i64){
  let cutoff=self.now_unix-days*86400;
  self.rows.retain(|_,r|r.last_checked_unix>=cutoff);}
 pub fn transaction_rw<R,F:FnOnce(&mut Self)->R>(&mut self,f:F)->R{
  assert!(self.is_open,"Open the back-end before trying to use it");f(self)}
 pub fn transaction_ro<R,F:FnOnce(&Self)->R>(&self,f:F)->R{
  assert!(self.is_open,"Open the back-end before trying to use it");f(self)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn lifecycle(){let mut b=SqliteBackend::new(Path::new("/tmp/dfhs"));
  assert_eq!(b.dbfile_path,PathBuf::from("/tmp/dfhs_v1.sqlite"));
  b.open().unwrap();b.now_unix=100*86400;
  let info=FileHashInfo{hexhash:"ab".into(),file_size_bytes:1,file_stat_mtime:0.0};
  b.store_hash(Path::new("/tmp/x"),"sha256",&info,None);
  assert!(b.fetch_hash(Path::new("/tmp/x"),"sha256").is_some());
  b.remove_older_than(10);assert!(b.fetch_hash(Path::new("/tmp/x"),"sha256").is_some());
  b.now_unix+=20*86400;b.remove_older_than(10);
  assert!(b.fetch_hash(Path::new("/tmp/x"),"sha256").is_none());}}
