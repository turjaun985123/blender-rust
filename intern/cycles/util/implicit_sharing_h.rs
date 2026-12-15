//! Rust equivalent of upstream `intern/cycles/util/implicit_sharing.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/implicit_sharing.h";
pub const ORIGINAL_LINES: u32 = 24;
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
pub fn implicit_sharing_user_add(info:ImplicitSharingInfo){
 if let Some(f)=*G_IMPLICIT_SHARING_USER_ADD_FN.lock().unwrap(){f(info);}}
pub fn implicit_sharing_user_remove(info:ImplicitSharingInfo){
 if let Some(f)=*G_IMPLICIT_SHARING_USER_REMOVE_FN.lock().unwrap(){f(info);}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn unset_is_noop(){implicit_sharing_init(None,None);
  implicit_sharing_user_add(std::ptr::null());}}
