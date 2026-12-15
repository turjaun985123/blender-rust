//! Remote asset listing downloader.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/listing_downloader.py";
pub const ORIGINAL_LINES: u32 = 1079;
pub const STATUS: &str = "written-partial: bpy timers/version, background HTTP downloader process and cattrs model parsing omitted; locator, path sanitization, status machine, sanitize/backup/cache-bust logic ported over stand-ins";

use std::collections::HashMap;use std::path::{Path,PathBuf};
pub const HTTP_CACHEBUST_RESOLUTION_SEC:i64=60;
pub const MAX_JSON_FILE_SIZE_MB:u64=64;
pub const DOWNLOAD_POLL_INTERVAL:f64=0.01;
pub const DOWNLOAD_TIMEOUT_SEC:u32=300;
pub const ASSET_TOP_METADATA_FILENAME:&str="_asset-library-meta.json";
pub const ASSET_INDEX_JSON_FILENAME:&str="asset-index.json";
pub const API_VERSION:u32=1; pub const API_VERSIONED_SUBDIR:&str="_v1";
pub const ALL_EXPORTS:&[&str]=&["RemoteAssetListingLocator","DownloadStatus","RemoteAssetListingDownloader","is_more_recent_than"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DownloadStatus{Loading,FinishedSuccessfully,Failed}
impl DownloadStatus{pub fn as_str(self)->&'static str{match self{Self::Loading=>"loading",
 Self::FinishedSuccessfully=>"finished successfully",Self::Failed=>"failed"}}}
#[derive(Clone,Debug)] pub struct RemoteAssetListingLocator{pub remote_url:String,pub local_path:PathBuf,
 pub remote_url_path:String}
impl RemoteAssetListingLocator{
 pub fn new(remote_url:&str,local_path:impl Into<PathBuf>)->Self{
  let path_part=remote_url.split("://").nth(1).unwrap_or(remote_url);
  let url_path=match path_part.find('/'){Some(i)=>&path_part[i..],None=>"/"};
  Self{remote_url:remote_url.into(),local_path:local_path.into(),
   remote_url_path:sanitize_path_from_url(url_path)}}
 pub fn http_metadata_cache_location(&self)->PathBuf{self.local_path.join("_local-meta-cache")}
 pub fn catalogs_file(&self)->PathBuf{self.local_path.join("blender_assets.cats.txt")}
 pub fn listing_backup_path(&self)->PathBuf{self.local_path.join("_listing_backup")}
 pub fn is_system_path(&self,some_path:&Path)->bool{
  if !some_path.starts_with(&self.local_path){return false;}
  let name=some_path.file_name().map(|n|n.to_string_lossy().to_lowercase()).unwrap_or_default();
  if name.starts_with("_file_hashes")&&name.ends_with(".sqlite"){return true;}
  [self.catalogs_file(),self.listing_backup_path(),
   self.local_path.join(ASSET_TOP_METADATA_FILENAME),
   self.local_path.join(API_VERSIONED_SUBDIR)].iter().any(|p|some_path.starts_with(p))}
 pub fn asset_download_path(&self,asset_file_path:&str)->Result<PathBuf,String>{
  assert!(!asset_file_path.is_empty());
  let rel=Path::new(asset_file_path);
  let suffix=rel.extension().map(|e|e.to_string_lossy().to_lowercase()).unwrap_or_default();
  if suffix!="blend"{return Err(format!("asset file path ({asset_file_path}) does not end in .blend (but in .{suffix})"));}
  Ok(self.local_path.join(rel))}}
/// Remove root/anchor and resolve `..` without escaping.
pub fn path_make_relative_safe(path:&str)->String{
 let mut parts:Vec<&str>=Vec::new();
 for part in path.replace('\\',"/").split('/'){
  match part{""|"." =>{}
   ".."=>{parts.pop();}
   p if p.ends_with(':')&&p.len()==2=>{} // drive letter
   p=>parts.push(p)}}
 parts.join("/")}
pub fn sanitize_path_from_url(urlpath:&str)->String{
 path_make_relative_safe(&percent_unquote(&urlpath.replace('\\',"/")))}
pub fn percent_unquote(s:&str)->String{let b=s.as_bytes();let mut out=Vec::new();let mut i=0;
 while i<b.len(){if b[i]==b'%'&&i+2<b.len(){
   if let Ok(v)=u8::from_str_radix(&s[i+1..i+3],16){out.push(v);i+=3;continue;}}
  out.push(b[i]);i+=1;}
 String::from_utf8_lossy(&out).into_owned()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PathKind{Windows,Posix,Native}
pub fn str_to_path_multiplatform(s:&str)->PathKind{
 if s.contains('\\')||(s.len()>=2&&s.as_bytes()[1]==b':'){PathKind::Windows}
 else if s.contains('/'){PathKind::Posix}else{PathKind::Native}}
/// Cache-bust stamp: seconds since 2002-10-12T11:37:38Z divided by resolution.
/// Epoch constant for that date; doctest: 2026-01-29T16:57:47Z -> 12254720.
pub const CACHE_BUST_EPOCH_UNIX:i64=1034422658;
pub fn cache_bust_stamp(now_unix:i64)->i64{(now_unix-CACHE_BUST_EPOCH_UNIX)/HTTP_CACHEBUST_RESOLUTION_SEC}
#[derive(Clone,Debug,Default)] pub struct AssetPage{pub asset_count:usize,pub assets:Vec<Vec<String>>,
 pub file_count:usize,pub files:Vec<String>}
/// Fix counts and make file paths relative-safe, updating asset references.
/// Returns true when badness was found (file must be rewritten).
pub fn sanitize_asset_page(page:&mut AssetPage)->bool{let mut bad=false;
 if page.asset_count!=page.assets.len(){bad=true;page.asset_count=page.assets.len();}
 if page.file_count!=page.files.len(){bad=true;page.file_count=page.files.len();}
 let mut remap:HashMap<String,String>=HashMap::new();
 for f in page.files.iter_mut(){let safe=path_make_relative_safe(f);
  if safe!=*f{remap.insert(f.clone(),safe.clone());*f=safe;}}
 if !remap.is_empty(){bad=true;
  for asset in page.assets.iter_mut(){for p in asset.iter_mut(){
   if let Some(g)=remap.get(p){*p=g.clone();}}}}
 bad}
pub fn unsafe_to_safe(p:&Path)->PathBuf{
 let ext=p.extension().map(|e|e.to_string_lossy().replace("unsafe-","")).unwrap_or_default();p.with_extension(ext)}
pub fn safe_to_unsafe(p:&Path)->PathBuf{
 let ext=p.extension().map(|e|e.to_string_lossy().into_owned()).unwrap_or_default();
 p.with_extension(format!("unsafe-{ext}"))}
pub fn rename_to_safe(unsafe_path:&Path)->std::io::Result<PathBuf>{
 let safe=unsafe_to_safe(unsafe_path);
 if safe==unsafe_path{return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,
  format!("filepath cannot be transformed to 'safe' filepath: {}",unsafe_path.display())));}
 let _=std::fs::remove_file(&safe);std::fs::rename(unsafe_path,&safe)?;Ok(safe)}
/// Choose unsafe file if present else safe; enforce max JSON size.
pub fn parse_api_model_path(unsafe_file:&Path)->Result<(PathBuf,bool),String>{
 let (path,used)=if unsafe_file.exists(){(unsafe_file.to_path_buf(),true)}
  else{let safe=unsafe_to_safe(unsafe_file);
   if safe==unsafe_file{return Err(format!("FileNotFound: {}",unsafe_file.display()));}
   if !safe.exists(){return Err(format!("Both {} and {} do not exist",unsafe_file.display(),safe.display()));}
   (safe,false)};
 let size=std::fs::metadata(&path).map(|m|m.len()).unwrap_or(0);
 if size>MAX_JSON_FILE_SIZE_MB*1024*1024{
  return Err(format!("{} is larger than {MAX_JSON_FILE_SIZE_MB} MiB, rejecting",path.display()));}
 Ok((path,used))}
pub fn is_more_recent_than(library_path:&Path,max_age_sec:f64,now_unix:f64)->bool{
 let p=library_path.join(ASSET_TOP_METADATA_FILENAME);
 let Ok(meta)=std::fs::metadata(&p)else{return false};
 let Ok(mtime)=meta.modified()else{return false};
 let mtime_unix=mtime.duration_since(std::time::UNIX_EPOCH).map(|d|d.as_secs_f64()).unwrap_or(0.0);
 now_unix-mtime_unix<max_age_sec}
/// Downloader state machine over stand-in download queue/callbacks.
#[derive(Clone,Debug)] pub struct RemoteAssetListingDownloader{
 pub locator:RemoteAssetListingLocator,pub status:DownloadStatus,pub error_message:String,
 pub num_asset_pages_pending:usize,pub referenced_local_files:Vec<PathBuf>,
 pub queued:Vec<(String,PathBuf)>,pub auth_token_present:bool,pub blender_version:(u32,u32)}
impl RemoteAssetListingDownloader{
 pub fn new(remote_url:&str,local_path:impl Into<PathBuf>,auth:bool,version:(u32,u32))->Self{
  Self{locator:RemoteAssetListingLocator::new(remote_url,local_path),status:DownloadStatus::Loading,
   error_message:String::new(),num_asset_pages_pending:0,referenced_local_files:Vec::new(),
   queued:Vec::new(),auth_token_present:auth,blender_version:version}}
 pub fn http_headers(&self)->Vec<(String,String)>{
  let mut h=vec![("Accept".into(),"application/json".into()),
   ("X-Blender".into(),format!("{}.{}",self.blender_version.0,self.blender_version.1))];
  if self.auth_token_present{h.push(("Authorization".into(),"Bearer <token>".into()));}h}
 pub fn queue_download(&mut self,relative_url:&str,download_to:&Path)->PathBuf{
  let dest=self.locator.local_path.join(download_to);
  self.queued.push((join_url(&self.locator.remote_url,relative_url),dest.clone()));dest}
 pub fn download_and_process(&mut self,now_unix:i64){
  let top=format!("{ASSET_TOP_METADATA_FILENAME}?s={}",cache_bust_stamp(now_unix));
  self.queue_download(&top,&safe_to_unsafe(Path::new(ASSET_TOP_METADATA_FILENAME)));}
 /// Returns index URL for supported API version or fails the download.
 pub fn parse_asset_lib_metadata(&mut self,api_versions:&HashMap<String,String>)->Option<String>{
  let key=format!("v{API_VERSION}");
  match api_versions.get(&key){Some(u)=>Some(u.clone()),
   None=>{let mut keys:Vec<&String>=api_versions.keys().collect();keys.sort();
    self.report(&["ERROR"],&format!("This asset library supports API versions {}, but this Blender uses version {API_VERSION}",
     keys.iter().map(|k|k.as_str()).collect::<Vec<_>>().join(", ")));
    self.status=DownloadStatus::Failed;None}}}
 pub fn plan_asset_pages(&mut self,page_count:usize)->Vec<PathBuf>{
  self.num_asset_pages_pending=page_count;let mut out=Vec::new();
  for i in 0..page_count{
   let local=Path::new(API_VERSIONED_SUBDIR).join(format!("assets-{i:05}.json"));
   let dest=self.queue_download(&local.to_string_lossy(),&safe_to_unsafe(&local));
   let safe=unsafe_to_safe(&dest);self.referenced_local_files.push(safe.clone());out.push(safe);}
  out}
 pub fn on_asset_page_downloaded(&mut self)->bool{ // true when all pages done
  self.num_asset_pages_pending=self.num_asset_pages_pending.saturating_sub(1);
  if self.num_asset_pages_pending>0{
   self.report(&["INFO"],&format!("Asset library index page downloaded; needs {} more",self.num_asset_pages_pending));
   return false;}
  self.report(&["INFO"],"Asset library index downloaded");true}
 pub fn shutdown_if_done(&mut self,all_downloads_done:bool)->bool{
  if self.num_asset_pages_pending==0&&all_downloads_done{
   self.status=DownloadStatus::FinishedSuccessfully;true}else{false}}
 pub fn report(&mut self,level:&[&str],message:&str){
  if level.contains(&"ERROR"){self.error_message=message.into();}}}
 pub fn cancel_and_shutdown(&mut self){
  if self.status==DownloadStatus::Loading{self.status=DownloadStatus::Failed;}}
 pub fn on_callback_error(&mut self){
  self.report(&["ERROR"],"Asset library index had an issue, download aborted");
  self.status=DownloadStatus::Failed;}
 pub fn download_progress_report(&self,network_total:Option<u64>,streamed:u64,disk_written:u64)->String{
  match network_total{None=>format!("File download progress: {}",humanize_size(disk_written)),
   Some(t)=>format!("File download progress: {:.0}%",100.0*streamed as f64/t.max(1) as f64)}}}
pub fn join_url(base:&str,rel:&str)->String{
 if rel.starts_with("http://")||rel.starts_with("https://"){return rel.into();}
 format!("{}/{}",base.trim_end_matches('/'),rel.trim_start_matches('/'))}
pub fn humanize_size(size:u64)->String{const UNITS:&[&str]=&["B","KiB","MiB","GiB","TiB","PiB","EiB"];
 let mut s=size as f64;let mut u=0;while s>=1024.0&&u<UNITS.len()-1{s/=1024.0;u+=1;}
 let txt=format!("{s:.1}");let txt=txt.trim_end_matches('0').trim_end_matches('.');
 format!("{txt} {}",UNITS[u])}
/// Backup of listing files (`_asset-library-meta.json` + `_v1/`).
pub struct RemoteAssetListingBackupper{pub locator:RemoteAssetListingLocator}
impl RemoteAssetListingBackupper{
 pub fn new(remote_url:&str,local_path:impl Into<PathBuf>)->Self{
  Self{locator:RemoteAssetListingLocator::new(remote_url,local_path)}}
 pub fn listing_direntries(&self)->Vec<PathBuf>{
  vec![PathBuf::from(ASSET_TOP_METADATA_FILENAME),PathBuf::from(API_VERSIONED_SUBDIR)]}
 pub fn has_backup(&self)->bool{self.locator.listing_backup_path().is_dir()}
 pub fn create(&self)->std::io::Result<()>{let backup=self.locator.listing_backup_path();
  if backup.is_dir(){return Ok(());}
  let _=std::fs::remove_file(&backup);std::fs::create_dir_all(&backup)?;
  self.copy_files(&self.locator.local_path.clone(),&backup)}
 pub fn erase(&self){let _=std::fs::remove_dir_all(self.locator.listing_backup_path());}
 pub fn restore(&self)->std::io::Result<()>{if !self.has_backup(){return Ok(());}
  let local=self.locator.local_path.clone();
  for rel in self.listing_direntries(){let p=local.join(&rel);
   if p.is_dir(){let _=std::fs::remove_dir_all(&p);}else{let _=std::fs::remove_file(&p);}}
  self.copy_files(&self.locator.listing_backup_path(),&local)?;self.erase();Ok(())}
 fn copy_files(&self,src:&Path,dst:&Path)->std::io::Result<()>{
  for rel in self.listing_direntries(){let s=src.join(&rel);if !s.exists(){continue;}
   copy_recursive(&s,&dst.join(&rel))?;}Ok(())}}
fn copy_recursive(src:&Path,dst:&Path)->std::io::Result<()>{
 if src.is_dir(){std::fs::create_dir_all(dst)?;
  for e in std::fs::read_dir(src)?.flatten(){copy_recursive(&e.path(),&dst.join(e.file_name()))?;}Ok(())}
 else{if let Some(p)=dst.parent(){std::fs::create_dir_all(p)?;}std::fs::copy(src,dst).map(|_|())}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn stamp(){assert_eq!(cache_bust_stamp(1769705867),12254720);}
 #[test] fn sanitize(){assert_eq!(path_make_relative_safe("/a/../b"),"b");
  assert_eq!(path_make_relative_safe("../../etc/passwd"),"etc/passwd");}
 #[test] fn locator(){let l=RemoteAssetListingLocator::new("https://localhost:8000/","/tmp/dl");
  assert_eq!(l.asset_download_path("monkeys/suzanne.blend").unwrap(),PathBuf::from("/tmp/dl/monkeys/suzanne.blend"));
  assert!(l.asset_download_path("x.png").is_err());}}
