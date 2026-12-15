//! Conditional HTTP downloader with background process front-end.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/http/downloader.py";
pub const ORIGINAL_LINES: u32 = 1917;
pub const STATUS: &str = "written-partial: requests HTTP transport, multiprocessing background process, cattrs metadata JSON and bpy/bl_pkg user-agent omitted; conditional-download logic, queue/reporter state machines, metadata validity, errors and humanize ported over stand-ins";

pub const CLASS_TABLE: &[(&str, &str)] = &[
    ("ConditionalDownloader", "bases=;methods=__init__,download_to_file,_download_to_file,_request_and_stream,_stream_to_file,_add_compression_request_headers,_add_conditional_request_headers,_metadata_if_valid,add_reporter,has_reporter"),
    ("DownloaderOptions", "bases=;methods=__post_init__,_ensure_user_agent"),
    ("QueueSide", "bases=enum.Enum;methods="),
    ("BackgroundDownloader", "bases=;methods=__init__,add_reporter,queue_download,cancel_download,all_downloads_done,num_pending_downloads,clear_download_counts,start,is_shutdown_requested,is_shutdown_complete,is_subprocess_alive,shutdown,update,_handle_incoming_messages,_handle_report,download_starts,already_downloaded,download_error,download_progress,download_finished,_call_on_downloaded_callback,_absorb_cancelled_report"),
    ("PipeMsgType", "bases=enum.Enum;methods="),
    ("PipeMessage", "bases=;methods="),
    ("_download_queued_items", "function"),
    ("DownloadReporter", "bases=Protocol;methods=download_starts,already_downloaded,download_error,download_progress,download_finished"),
    ("_DummyReporter", "bases=DownloadReporter;methods=download_starts,already_downloaded,download_error,download_progress,download_finished"),
    ("QueueingReporter", "bases=DownloadReporter;methods=__init__,pop,download_starts,already_downloaded,download_error,download_progress,download_finished,_queue_call"),
    ("MetadataProvider", "bases=Protocol;methods=save,load,is_valid,forget"),
    ("MetadataProviderFilesystem", "bases=MetadataProvider;methods=__init__,__getstate__,__setstate__,_cache_key,_metadata_path,load,is_valid,forget,save,_ensure_converter"),
    ("HTTPMetadata", "bases=;methods="),
    ("RequestDescription", "bases=;methods=__hash__,__eq__,__str__,__repr__"),
    ("RequestDescriptionCounter", "bases=collections.Counter[RequestDescription];methods=add,remove"),
    ("DownloadProgress", "bases=;methods="),
    ("humanize_size", "function"),
    ("HTTPRequestDownloadError", "bases=RuntimeError;methods=__init__,__repr__,__str__"),
    ("ContentLengthUnknownError", "bases=HTTPRequestDownloadError;methods=__init__"),
    ("ContentLengthError", "bases=HTTPRequestDownloadError;methods=__init__,__repr__"),
    ("ContentLengthTooBigError", "bases=HTTPRequestDownloadError;methods=__init__,__repr__"),
    ("HTTPRequestUnknownContentEncoding", "bases=HTTPRequestDownloadError;methods=__init__,__repr__"),
    ("DownloadCancelled", "bases=HTTPRequestDownloadError;methods=__init__"),
    ("BackgroundProcessNotRunningError", "bases=Exception;methods="),
    ("http_session", "function"),
    ("_cleanup_main_file_attribute", "function"),
    ("_create_temp_file", "function"),
];
use std::collections::{HashMap,HashSet,VecDeque};use std::path::{Path,PathBuf};
pub const ALL_EXPORTS:&[&str]=&["ConditionalDownloader","DownloaderOptions","BackgroundDownloader",
 "DownloadReporter","QueueingReporter","MetadataProvider","MetadataProviderFilesystem",
 "HTTPMetadata","RequestDescription","HTTPRequestDownloadError","ContentLengthUnknownError",
 "ContentLengthTooBigError","ContentLengthError","HTTPRequestUnknownContentEncoding",
 "DownloadCancelled","BackgroundProcessNotRunningError","http_session"];
pub const DEFAULT_CHUNK_SIZE:usize=8192;
pub const METADATA_LOCK_MAX_TRIES:usize=20;
pub const METADATA_LOCK_WAIT_SEC:f64=0.1;
#[derive(Clone,Debug,PartialEq,Eq,Hash)] pub struct RequestDescription{
 pub http_method:String,pub url:String,pub response_headers:Vec<(String,String)>}
impl RequestDescription{
 pub fn new(method:&str,url:&str)->Self{Self{http_method:method.into(),url:url.into(),
  response_headers:Vec::new()}}
 pub fn with_headers(&self,headers:Vec<(String,String)>)->Self{
  let mut c=self.clone();
  c.response_headers=headers.into_iter().map(|(k,v)|(k.to_lowercase(),v)).collect();c}
 pub fn header(&self,name:&str)->Option<&str>{
  self.response_headers.iter().find(|(k,_)|k.eq_ignore_ascii_case(name)).map(|(_,v)|v.as_str())}}
impl std::fmt::Display for RequestDescription{
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
  write!(f,"RequestDescription({} {})",self.http_method,self.url)}}
#[derive(Clone,Debug,PartialEq)] pub struct HttpMetadata{pub request:RequestDescription,
 pub etag:String,pub last_modified:String,pub size_on_disk:u64}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct DownloadProgress{
 pub network_bytes_streamed:u64,pub network_bytes_total:Option<u64>,pub disk_bytes_written:u64}
#[derive(Clone,Debug,PartialEq)] pub enum DownloadError{
 Http(RequestDescription),ContentLengthUnknown(RequestDescription),
 ContentLength{descr:RequestDescription,expected:u64,actual:u64},
 ContentLengthTooBig{descr:RequestDescription,max:u64,actual:u64},
 UnknownContentEncoding{descr:RequestDescription,encoding:String},
 Cancelled(RequestDescription),BackgroundProcessNotRunning,Other(String)}
impl DownloadError{pub fn describe(&self)->String{match self{
 Self::ContentLength{descr,expected,actual}=>
  format!("ContentLengthError(expected_size={expected}, actual_size={actual}, {descr})"),
 Self::ContentLengthTooBig{descr,max,actual}=>
  format!("ContentLengthTooBigError(max_size={max}, actual_size={actual}, {descr})"),
 Self::UnknownContentEncoding{descr,encoding}=>
  format!("HTTPRequestUnknownContentEncoding(content_encoding={encoding}, {descr})"),
 Self::Cancelled(d)=>format!("DownloadCancelled({d})"),
 Self::BackgroundProcessNotRunning=>"BackgroundProcessNotRunningError".into(),
 Self::Http(d)|Self::ContentLengthUnknown(d)=>format!("{d}"),
 Self::Other(m)=>m.clone()}}}
pub trait DownloadReporter{
 fn download_starts(&mut self,descr:&RequestDescription);
 fn already_downloaded(&mut self,descr:&RequestDescription,local_file:&Path);
 fn download_error(&mut self,descr:&RequestDescription,local_file:&Path,error:&DownloadError);
 fn download_progress(&mut self,descr:&RequestDescription,progress:&DownloadProgress);
 fn download_finished(&mut self,descr:&RequestDescription,local_file:&Path);}
pub struct DummyReporter;
impl DownloadReporter for DummyReporter{
 fn download_starts(&mut self,_:&RequestDescription){}
 fn already_downloaded(&mut self,_:&RequestDescription,_:&Path){}
 fn download_error(&mut self,_:&RequestDescription,_:&Path,_:&DownloadError){}
 fn download_progress(&mut self,_:&RequestDescription,_:&DownloadProgress){}
 fn download_finished(&mut self,_:&RequestDescription,_:&Path){}}
#[derive(Clone,Debug,PartialEq)] pub enum ReportCall{
 Starts(RequestDescription),AlreadyDownloaded(RequestDescription,PathBuf),
 Error(RequestDescription,PathBuf,String),Progress(RequestDescription,DownloadProgress),
 Finished(RequestDescription,PathBuf)}
impl ReportCall{pub fn function_name(&self)->&'static str{match self{
 Self::Starts(_)=>"download_starts",Self::AlreadyDownloaded(..)=>"already_downloaded",
 Self::Error(..)=>"download_error",Self::Progress(..)=>"download_progress",
 Self::Finished(..)=>"download_finished"}}}
#[derive(Default)] pub struct QueueingReporter{queue:VecDeque<ReportCall>}
impl QueueingReporter{pub fn new()->Self{Self::default()}
 pub fn pop(&mut self)->Option<ReportCall>{self.queue.pop_front()}
 pub fn len(&self)->usize{self.queue.len()}}
impl DownloadReporter for QueueingReporter{
 fn download_starts(&mut self,d:&RequestDescription){self.queue.push_back(ReportCall::Starts(d.clone()));}
 fn already_downloaded(&mut self,d:&RequestDescription,p:&Path){
  self.queue.push_back(ReportCall::AlreadyDownloaded(d.clone(),p.to_path_buf()));}
 fn download_error(&mut self,d:&RequestDescription,p:&Path,e:&DownloadError){
  self.queue.push_back(ReportCall::Error(d.clone(),p.to_path_buf(),e.describe()));}
 fn download_progress(&mut self,d:&RequestDescription,pr:&DownloadProgress){
  self.queue.push_back(ReportCall::Progress(d.clone(),*pr));}
 fn download_finished(&mut self,d:&RequestDescription,p:&Path){
  self.queue.push_back(ReportCall::Finished(d.clone(),p.to_path_buf()));}}
pub trait MetadataProvider{
 fn save(&mut self,descr:&RequestDescription,meta:&HttpMetadata);
 fn load(&self,descr:&RequestDescription)->Option<HttpMetadata>;
 fn is_valid(&self,meta:&HttpMetadata,descr:&RequestDescription,local_path:&Path)->bool;
 fn forget(&mut self,descr:&RequestDescription);}
/// Filesystem metadata cache; JSON (de)serialization is the stand-in boundary,
/// entries held in memory keyed by sha256-style cache key of "METHOD:url".
pub struct MetadataProviderFilesystem{pub cache_location:PathBuf,
 entries:HashMap<String,HttpMetadata>}
impl MetadataProviderFilesystem{
 pub fn new(cache_location:PathBuf)->Self{Self{cache_location,entries:HashMap::new()}}
 pub fn cache_key(&self,descr:&RequestDescription)->String{
  simple_hash_hex(&format!("{}:{}",descr.http_method,descr.url))}
 pub fn metadata_path(&self,descr:&RequestDescription)->PathBuf{
  self.cache_location.join(format!("{}.json",self.cache_key(descr)))}}
impl MetadataProvider for MetadataProviderFilesystem{
 fn save(&mut self,descr:&RequestDescription,meta:&HttpMetadata){
  self.entries.insert(self.cache_key(descr),meta.clone());}
 fn load(&self,descr:&RequestDescription)->Option<HttpMetadata>{
  self.entries.get(&self.cache_key(descr)).cloned()}
 fn forget(&mut self,descr:&RequestDescription){self.entries.remove(&self.cache_key(descr));}
 fn is_valid(&self,meta:&HttpMetadata,_descr:&RequestDescription,local_path:&Path)->bool{
  std::fs::metadata(local_path).map(|m|m.len()==meta.size_on_disk).unwrap_or(false)}}
pub fn simple_hash_hex(s:&str)->String{ // FNV-1a stand-in for sha256 cache key
 let mut h:u64=0xcbf29ce484222325;
 for b in s.bytes(){h^=b as u64;h=h.wrapping_mul(0x100000001b3);}
 format!("{h:016x}")}
#[derive(Clone,Debug)] pub struct DownloaderOptions{pub timeout:Option<(u64,u64)>,
 pub http_headers:Vec<(String,String)>,pub max_disk_size_bytes:u64,
 pub num_parallel_downloads:usize}
impl DownloaderOptions{
 pub fn new(timeout:Option<(u64,u64)>)->Result<Self,String>{
  let mut o=Self{timeout,http_headers:Vec::new(),max_disk_size_bytes:0,num_parallel_downloads:1};
  o.post_init()?;Ok(o)}
 pub fn post_init(&mut self)->Result<(),String>{
  if self.num_parallel_downloads==0{
   return Err("num_parallel_downloads must be positive".into());}
  self.ensure_user_agent("Blender/unknown (unknown unknown; cycle=unknown)");Ok(())}
 pub fn ensure_user_agent(&mut self,fallback:&str){
  if self.http_headers.iter().any(|(k,_)|k.eq_ignore_ascii_case("user-agent")){return;}
  self.http_headers.push(("user-agent".into(),fallback.into()));}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum QueueSide{Back,Front}
impl QueueSide{pub fn as_str(self)->&'static str{match self{Self::Back=>"back",Self::Front=>"front"}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PipeMsgType{
 QueueDownload,QueueDownloadFront,CancelDownload,Shutdown,Report}
impl PipeMsgType{pub fn as_str(self)->&'static str{match self{
 Self::QueueDownload=>"queue",Self::QueueDownloadFront=>"queue-front",
 Self::CancelDownload=>"cancel",Self::Shutdown=>"shutdown",Self::Report=>"report"}}}
#[derive(Clone,Debug)] pub struct PipeMessage{pub msgtype:PipeMsgType,pub payload:String}
/// Synchronous conditional downloader over a stand-in transport:
/// `fetch` receives request headers and returns (status, headers, body chunks).
pub struct ConditionalDownloader<P:MetadataProvider>{
 pub metadata_provider:P,pub max_disk_size_bytes:u64,pub chunk_size:usize,
 pub timeout:Option<(u64,u64)>,reporter:Option<Box<dyn DownloadReporter>>,
 pub periodic_check:Box<dyn Fn(&RequestDescription)->bool>}
impl<P:MetadataProvider> ConditionalDownloader<P>{
 pub fn new(metadata_provider:P)->Self{Self{metadata_provider,max_disk_size_bytes:0,
  chunk_size:DEFAULT_CHUNK_SIZE,timeout:None,reporter:None,
  periodic_check:Box::new(|_|true)}}
 pub fn add_reporter(&mut self,reporter:Box<dyn DownloadReporter>)->Result<(),String>{
  if self.has_reporter(){
   return Err("Only one reporter is supported, I already have a reporter".into());}
  self.reporter=Some(reporter);Ok(())}
 pub fn has_reporter(&self)->bool{self.reporter.is_some()}
 pub fn compression_headers(&self)->Vec<(String,String)>{
  vec![("Accept-Encoding".into(),"gzip".into())]} // gzip only, per original
 pub fn conditional_headers(&self,meta:Option<&HttpMetadata>)->Vec<(String,String)>{
  let mut h=Vec::new();
  if let Some(m)=meta{
   if !m.last_modified.is_empty(){h.push(("If-Modified-Since".into(),m.last_modified.clone()));}
   if !m.etag.is_empty(){h.push(("If-None-Match".into(),m.etag.clone()));}}
  h}
 pub fn metadata_if_valid(&mut self,descr:&RequestDescription,local_path:&Path)
  ->Option<HttpMetadata>{
  let meta=self.metadata_provider.load(descr)?;
  if meta.request!=*descr{self.metadata_provider.forget(descr);return None;}
  if !self.metadata_provider.is_valid(&meta,descr,local_path){
   self.metadata_provider.forget(descr);return None;}
  Some(meta)}
 pub fn download_to_file<F>(&mut self,url:&str,local_path:&Path,http_method:&str,fetch:F)
  ->Result<RequestDescription,DownloadError>
 where F:FnOnce(&RequestDescription,&[(String,String)])
   ->Result<(u16,Vec<(String,String)>,Vec<Vec<u8>>),DownloadError>{
  let descr=RequestDescription::new(http_method,url);
  match self.download_inner(&descr,local_path,fetch){
   Ok(d)=>Ok(d),
   Err(e)=>{if let Some(r)=&mut self.reporter{r.download_error(&descr,local_path,&e);}Err(e)}}}
 fn download_inner<F>(&mut self,descr:&RequestDescription,local_path:&Path,fetch:F)
  ->Result<RequestDescription,DownloadError>
 where F:FnOnce(&RequestDescription,&[(String,String)])
   ->Result<(u16,Vec<(String,String)>,Vec<Vec<u8>>),DownloadError>{
  let meta=self.metadata_if_valid(descr,local_path);
  if let Some(r)=&mut self.reporter{r.download_starts(descr);}
  if let Some(parent)=local_path.parent(){let _=std::fs::create_dir_all(parent);}
  let temp_path=temp_file_path(local_path);
  let result=self.request_and_stream(descr,&temp_path,meta.as_ref(),fetch);
  let (new_meta,descr_headers)=match result{
   Ok(v)=>v,Err(e)=>{let _=std::fs::remove_file(&temp_path);return Err(e);}};
  let Some(new_meta)=new_meta else{
   let _=std::fs::remove_file(&temp_path);
   if let Some(r)=&mut self.reporter{r.already_downloaded(&descr_headers,local_path);}
   return Ok(descr_headers);};
  std::fs::rename(&temp_path,local_path).map_err(|e|DownloadError::Other(format!(
   "renaming downloaded file from {} to {} in {}: {e}",
   temp_path.file_name().unwrap_or_default().to_string_lossy(),
   local_path.file_name().unwrap_or_default().to_string_lossy(),
   local_path.parent().map(|p|p.display().to_string()).unwrap_or_default())))?;
  self.metadata_provider.save(&descr_headers,&new_meta);
  if let Some(r)=&mut self.reporter{r.download_finished(&descr_headers,local_path);}
  Ok(descr_headers)}
 fn request_and_stream<F>(&mut self,descr:&RequestDescription,local_path:&Path,
  meta:Option<&HttpMetadata>,fetch:F)
  ->Result<(Option<HttpMetadata>,RequestDescription),DownloadError>
 where F:FnOnce(&RequestDescription,&[(String,String)])
   ->Result<(u16,Vec<(String,String)>,Vec<Vec<u8>>),DownloadError>{
  if !(self.periodic_check)(descr){return Err(DownloadError::Cancelled(descr.clone()));}
  let mut headers=self.compression_headers();
  headers.extend(self.conditional_headers(meta));
  let (status,response_headers,chunks)=fetch(descr,&headers)?;
  let descr_headers=descr.with_headers(response_headers);
  if status==304{return Ok((None,descr_headers));} // Not Modified
  if status>=400{return Err(DownloadError::Http(descr_headers.clone()));}
  let meta=self.stream_to_file(&descr_headers,local_path,chunks)?;
  Ok((Some(meta),descr_headers))}
 fn stream_to_file(&mut self,descr:&RequestDescription,local_path:&Path,
  chunks:Vec<Vec<u8>>)->Result<HttpMetadata,DownloadError>{
  let content_length:Option<u64>=descr.header("Content-Length")
   .and_then(|s|s.parse::<u64>().ok());
  if let Some(len)=content_length{
   if self.max_disk_size_bytes>0&&len>self.max_disk_size_bytes{
    return Err(DownloadError::ContentLengthTooBig{
     descr:descr.clone(),max:self.max_disk_size_bytes,actual:len});}}
  let encoding=descr.header("Content-Encoding").unwrap_or("").to_string();
  // gzip decompression is a transport stand-in: chunks arrive decoded, byte
  // counting still follows the original network-vs-disk accounting.
  if !encoding.is_empty()&&encoding!="gzip"{
   return Err(DownloadError::UnknownContentEncoding{descr:descr.clone(),encoding});}
  if !(self.periodic_check)(descr){return Err(DownloadError::Cancelled(descr.clone()));}
  let mut progress=DownloadProgress{network_bytes_streamed:0,
   network_bytes_total:content_length,disk_bytes_written:0};
  if let Some(r)=&mut self.reporter{r.download_progress(descr,&progress);}
  let mut data=Vec::new();
  for chunk in chunks{
   if !(self.periodic_check)(descr){return Err(DownloadError::Cancelled(descr.clone()));}
   progress.network_bytes_streamed+=chunk.len() as u64;
   if let Some(len)=content_length{
    if progress.network_bytes_streamed>len{
     return Err(DownloadError::ContentLength{
      descr:descr.clone(),expected:len,actual:progress.network_bytes_streamed});}}
   progress.disk_bytes_written+=chunk.len() as u64;
   data.extend_from_slice(&chunk);
   if let Some(r)=&mut self.reporter{r.download_progress(descr,&progress);}}
  if let Some(len)=content_length{
   if progress.network_bytes_streamed!=len{
    return Err(DownloadError::ContentLength{
     descr:descr.clone(),expected:len,actual:progress.network_bytes_streamed});}}
  std::fs::write(local_path,&data).map_err(|e|DownloadError::Other(e.to_string()))?;
  Ok(HttpMetadata{request:descr.clone(),
   etag:descr.header("ETag").unwrap_or("").into(),
   last_modified:descr.header("Last-Modified").unwrap_or("").into(),
   size_on_disk:progress.disk_bytes_written})}}
pub fn temp_file_path(local_path:&Path)->PathBuf{
 let stem=local_path.file_stem().map(|s|s.to_string_lossy().into_owned()).unwrap_or_default();
 let suffix=local_path.extension().map(|e|format!(".{}",e.to_string_lossy())).unwrap_or_default();
 local_path.with_file_name(format!("{stem}-tmp{suffix}.part"))}
/// Background downloader front-end state machine (subprocess is a stand-in).
#[derive(Default)] pub struct BackgroundDownloader{
 pub num_downloads_ok:usize,pub num_downloads_error:usize,
 started:bool,shutdown_requested:bool,shutdown_complete:bool,
 queue:VecDeque<(RequestDescription,PathBuf)>,
 callbacks:HashMap<String,usize>,cancelled_awaiting_report:HashSet<String>,
 pub sent_messages:Vec<PipeMessage>,pub reports:Vec<ReportCall>}
impl BackgroundDownloader{
 pub fn new()->Self{Self::default()}
 pub fn start(&mut self)->Result<(),String>{
  if self.shutdown_requested{
   return Err("BackgroundDownloader was shut down, cannot start again".into());}
  self.started=true;Ok(())}
 pub fn queue_download(&mut self,url:&str,local_path:PathBuf,side:QueueSide)
  ->Result<RequestDescription,String>{
  if self.shutdown_requested{
   return Err("BackgroundDownloader is shutting down, cannot queue new downloads".into());}
  if !self.started{
   return Err("BackgroundDownloader is not started yet, cannot queue downloads".into());}
  let descr=RequestDescription::new("GET",url);
  self.callbacks.insert(descr.url.clone(),1);
  match side{QueueSide::Back=>self.queue.push_back((descr.clone(),local_path)),
   QueueSide::Front=>self.queue.push_front((descr.clone(),local_path))}
  self.sent_messages.push(PipeMessage{
   msgtype:match side{QueueSide::Back=>PipeMsgType::QueueDownload,
    QueueSide::Front=>PipeMsgType::QueueDownloadFront},payload:url.into()});
  Ok(descr)}
 pub fn cancel_download(&mut self,descr:&RequestDescription){
  self.cancelled_awaiting_report.insert(descr.url.clone());
  self.queue.retain(|(d,_)|d.url!=descr.url);
  self.sent_messages.push(PipeMessage{msgtype:PipeMsgType::CancelDownload,
   payload:descr.url.clone()});}
 pub fn all_downloads_done(&self)->bool{self.queue.is_empty()}
 pub fn num_pending_downloads(&self)->usize{self.queue.len()}
 pub fn clear_download_counts(&mut self){self.num_downloads_ok=0;self.num_downloads_error=0;}
 pub fn is_shutdown_requested(&self)->bool{self.shutdown_requested}
 pub fn is_shutdown_complete(&self)->bool{self.shutdown_complete}
 pub fn is_subprocess_alive(&self)->bool{self.started&&!self.shutdown_complete}
 pub fn shutdown(&mut self){
  if !self.started||self.shutdown_complete{self.shutdown_complete=true;return;}
  self.shutdown_requested=true;
  self.sent_messages.push(PipeMessage{msgtype:PipeMsgType::Shutdown,payload:String::new()});
  self.queue.clear();self.shutdown_complete=true;}
 /// Absorb a report; cancelled downloads are swallowed once.
 pub fn handle_report(&mut self,call:ReportCall)->bool{
  if let ReportCall::Error(descr,_,msg)=&call{
   if msg.contains("DownloadCancelled")
    &&self.cancelled_awaiting_report.remove(&descr.url){return false;}}
  match &call{ReportCall::Finished(..)=>self.num_downloads_ok+=1,
   ReportCall::Error(..)=>self.num_downloads_error+=1,_=>{}}
  self.reports.push(call);true}}
#[derive(Default)] pub struct RequestDescriptionCounter{counts:HashMap<String,usize>}
impl RequestDescriptionCounter{
 pub fn add(&mut self,key:&RequestDescription){*self.counts.entry(key.url.clone()).or_insert(0)+=1;}
 pub fn remove(&mut self,key:&RequestDescription){
  if let Some(c)=self.counts.get_mut(&key.url){*c-=1;if *c==0{self.counts.remove(&key.url);}}}
 pub fn get(&self,key:&RequestDescription)->usize{*self.counts.get(&key.url).unwrap_or(&0)}}
pub fn humanize_size(size_in_bytes:u64)->String{
 const UNITS:&[&str]=&["B","KiB","MiB","GiB","TiB","PiB","EiB"];
 let mut size=size_in_bytes as f64;let mut unit=0;
 while size>=1024.0&&unit<UNITS.len()-1{size/=1024.0;unit+=1;}
 let formatted=format!("{size:.1}");
 let formatted=formatted.trim_end_matches('0').trim_end_matches('.');
 format!("{formatted} {}",UNITS[unit])}
pub const HTTP_SESSION_MOUNTS:&[&str]=&["https://","http://"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn humanize(){assert_eq!(humanize_size(1),"1 B");
  assert_eq!(humanize_size(47*1024*1024*1024),"47 GiB");}
 #[test] fn conditional_flow(){
  let dir=std::env::temp_dir().join("scr12_downloader_test");
  std::fs::create_dir_all(&dir).unwrap();let target=dir.join("file.json");
  let provider=MetadataProviderFilesystem::new(dir.clone());
  let mut dl=ConditionalDownloader::new(provider);
  let descr=dl.download_to_file("https://example.org/file.json",&target,"GET",
   |_,headers|{assert!(headers.iter().any(|(k,_)|k=="Accept-Encoding"));
    Ok((200,vec![("Content-Length".into(),"2".into()),("ETag".into(),"abc".into())],
     vec![b"{}".to_vec()]))}).unwrap();
  assert_eq!(std::fs::read_to_string(&target).unwrap(),"{}");
  // Second run: conditional headers sent, 304 -> already downloaded.
  let _=dl.download_to_file("https://example.org/file.json",&target,"GET",
   |_,headers|{assert!(headers.iter().any(|(k,v)|k=="If-None-Match"&&v=="abc"));
    Ok((304,vec![],vec![]))}).unwrap();
  assert_eq!(descr.url,"https://example.org/file.json");}
 #[test] fn queue_sides(){let mut bg=BackgroundDownloader::new();bg.start().unwrap();
  bg.queue_download("https://a",PathBuf::from("/tmp/a"),QueueSide::Back).unwrap();
  bg.queue_download("https://b",PathBuf::from("/tmp/b"),QueueSide::Front).unwrap();
  assert_eq!(bg.num_pending_downloads(),2);bg.shutdown();
  assert!(bg.all_downloads_done());}}
