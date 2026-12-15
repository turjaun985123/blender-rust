//! Rust conversion of upstream Blender file `intern/cycles/util/progress.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/progress.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 355;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc,Mutex};
use std::time::{Instant,UNIX_EPOCH,SystemTime};
fn now_dt()->f64{SystemTime::now().duration_since(UNIX_EPOCH).map(|d|d.as_secs_f64()).unwrap_or(0.0)}
#[derive(Default)] struct Inner{
 status:String,substatus:String,sync_status:String,sync_substatus:String,
 cancel:bool,cancel_message:String,error:bool,error_message:String,
 start_time:f64,render_start_time:f64,end_time:f64,time_limit:f64,skip_time:f64,
 pixel_samples:u64,total_pixel_samples:u64,current_tile_sample:i32,
 rendered_tiles:i32,denoised_tiles:i32}
/// Thread-safe progress/cancel communication between render job and UI.
#[derive(Clone,Default)] pub struct Progress{
 inner:Arc<Mutex<Inner>>,
 update_cb:Arc<Mutex<Option<Box<dyn Fn()+Send+Sync>>>>,
 cancel_cb:Arc<Mutex<Option<Box<dyn Fn()+Send+Sync>>>>}
impl Progress{
 pub fn new()->Self{Self::default()}
 pub fn reset(&self){*self.inner.lock().unwrap()=Inner::default();}
 fn set_update(&self){if let Some(cb)=self.update_cb.lock().unwrap().as_ref(){cb();}}
 pub fn set_update_callback<F:Fn()+Send+Sync+'static>(&self,f:F){*self.update_cb.lock().unwrap()=Some(Box::new(f));}
 pub fn set_cancel_callback<F:Fn()+Send+Sync+'static>(&self,f:F){*self.cancel_cb.lock().unwrap()=Some(Box::new(f));}
 pub fn set_cancel(&self,msg:&str){let mut i=self.inner.lock().unwrap();i.cancel_message=msg.into();i.cancel=true;}
 pub fn get_cancel(&self)->bool{
  if !self.inner.lock().unwrap().cancel{
   if let Some(cb)=self.cancel_cb.lock().unwrap().as_ref(){cb();}}
  self.inner.lock().unwrap().cancel}
 pub fn get_cancel_message(&self)->String{self.inner.lock().unwrap().cancel_message.clone()}
 pub fn set_error(&self,msg:&str){let mut i=self.inner.lock().unwrap();i.error_message=msg.into();i.error=true;i.cancel=true;}
 pub fn get_error(&self)->bool{self.inner.lock().unwrap().error}
 pub fn get_error_message(&self)->String{self.inner.lock().unwrap().error_message.clone()}
 pub fn set_start_time(&self){self.inner.lock().unwrap().start_time=now_dt();}
 pub fn set_render_start_time(&self){self.inner.lock().unwrap().render_start_time=now_dt();}
 pub fn set_end_time(&self){self.inner.lock().unwrap().end_time=now_dt();}
 pub fn set_time_limit(&self,t:f64){self.inner.lock().unwrap().time_limit=t;}
 pub fn add_skip_time(&self,seconds:f64){self.inner.lock().unwrap().skip_time+=seconds;}
 pub fn get_time(&self)->(f64,f64){let i=self.inner.lock().unwrap();
  let end=if i.end_time>0.0{i.end_time}else{now_dt()};
  ((end-i.start_time-i.skip_time).max(0.0),(end-i.render_start_time).max(0.0))}
 pub fn reset_sample(&self){let mut i=self.inner.lock().unwrap();i.pixel_samples=0;i.current_tile_sample=0;}
 pub fn set_total_pixel_samples(&self,n:u64){self.inner.lock().unwrap().total_pixel_samples=n;}
 pub fn get_progress(&self)->f64{let i=self.inner.lock().unwrap();
  if i.total_pixel_samples>0{return (i.pixel_samples as f64/i.total_pixel_samples as f64).clamp(0.0,1.0);}
  if i.time_limit>0.0&&i.render_start_time>0.0{
   return ((now_dt()-i.render_start_time)/i.time_limit).clamp(0.0,1.0);} 0.0}
 pub fn add_samples(&self,n:u64,tile_sample:i32){let mut i=self.inner.lock().unwrap();
  i.pixel_samples+=n;i.current_tile_sample=tile_sample;}
 pub fn add_samples_update(&self,n:u64,tile_sample:i32){self.add_samples(n,tile_sample);self.set_update();}
 pub fn add_finished_tile(&self,denoised:bool){let mut i=self.inner.lock().unwrap();
  i.rendered_tiles+=1;if denoised{i.denoised_tiles+=1;}}
 pub fn get_current_sample(&self)->i32{self.inner.lock().unwrap().current_tile_sample}
 pub fn get_rendered_tiles(&self)->i32{self.inner.lock().unwrap().rendered_tiles}
 pub fn get_denoised_tiles(&self)->i32{self.inner.lock().unwrap().denoised_tiles}
 pub fn set_status(&self,s:&str,sub:&str){let mut i=self.inner.lock().unwrap();
  i.status=s.into();i.substatus=sub.into();drop(i);self.set_update();}
 pub fn set_substatus(&self,sub:&str){self.inner.lock().unwrap().substatus=sub.into();self.set_update();}
 pub fn set_sync_status(&self,s:&str,sub:&str){let mut i=self.inner.lock().unwrap();
  i.sync_status=s.into();i.sync_substatus=sub.into();drop(i);self.set_update();}
 pub fn set_sync_substatus(&self,sub:&str){self.inner.lock().unwrap().sync_substatus=sub.into();self.set_update();}
 pub fn get_status(&self)->(String,String){let i=self.inner.lock().unwrap();
  if !i.sync_status.is_empty(){(i.sync_status.clone(),i.sync_substatus.clone())}
  else{(i.status.clone(),i.substatus.clone())}}
}
pub fn scoped_timer_start()->Instant{Instant::now()}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let p=Progress::new();
 p.set_total_pixel_samples(100);p.add_samples(25,1);assert!((p.get_progress()-0.25).abs()<1e-9);
 p.set_cancel("stop");assert!(p.get_cancel());}}
