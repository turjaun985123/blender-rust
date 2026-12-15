//! Rust equivalent of upstream `intern/cycles/util/implicit_sharing.cpp` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/implicit_sharing.cpp";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

use std::sync::Mutex;
pub type ImplicitSharingInfo=*const std::ffi::c_void;
pub type ImplicitSharingUserAddFn=fn(ImplicitSharingInfo);
pub type ImplicitSharingUserRemoveFn=fn(ImplicitSharingInfo);
pub static G_IMPLICIT_SHARING_USER_ADD_FN:Mutex<Option<ImplicitSharingUserAddFn>>=Mutex::new(None);
pub static G_IMPLICIT_SHARING_USER_REMOVE_FN:Mutex<Option<ImplicitSharingUserRemoveFn>>=Mutex::new(None);
pub fn implicit_sharing_init(add:Option<ImplicitSharingUserAddFn>,
 remove:Option<ImplicitSharingUserRemoveFn>){
 *G_IMPLICIT_SHARING_USER_ADD_FN.lock().unwrap()=add;
 *G_IMPLICIT_SHARING_USER_REMOVE_FN.lock().unwrap()=remove;}
#[cfg(test)] mod tests{use super::*;use std::sync::atomic::{AtomicUsize,Ordering};
 static COUNT:AtomicUsize=AtomicUsize::new(0);
 fn bump(_:ImplicitSharingInfo){COUNT.fetch_add(1,Ordering::SeqCst);}
 #[test] fn init_stores_callbacks(){implicit_sharing_init(Some(bump),Some(bump));
  let f=G_IMPLICIT_SHARING_USER_ADD_FN.lock().unwrap().unwrap();
  f(std::ptr::null());assert!(COUNT.load(Ordering::SeqCst)>=1);
  implicit_sharing_init(None,None);}}
