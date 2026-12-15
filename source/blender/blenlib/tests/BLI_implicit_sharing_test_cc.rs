// Port of upstream Blender file `source/blender/blenlib/tests/BLI_implicit_sharing_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_implicit_sharing_test.cc";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written-partial: sharing info via Rc/Weak + version counter";

// subject: implicit sharing copy-on-write handle.
use std::cell::{Cell,RefCell};use std::rc::{Rc,Weak};
pub struct SharingInfo{data:RefCell<Vec<i32>>,version:Cell<u64>}
pub struct Handle{info:Option<Rc<SharingInfo>>}
impl Handle{pub fn new(data:Vec<i32>)->Self{Self{info:Some(Rc::new(SharingInfo{data:RefCell::new(data),version:Cell::new(0)}))}}
 pub fn clone_handle(&self)->Self{Self{info:self.info.clone()}}
 pub fn get_for_read(&self)->Option<*const Vec<i32>>{self.info.as_ref().map(|i|i.data.as_ptr() as *const Vec<i32>)}
 pub fn get_for_write(&mut self)->Option<*mut Vec<i32>>{
  if let Some(info)=&self.info{if Rc::strong_count(info)>1{
   let copy=info.data.borrow().clone();
   self.info=Some(Rc::new(SharingInfo{data:RefCell::new(copy),version:Cell::new(info.version.get()+1)}));}}
  self.info.as_ref().map(|i|i.data.as_ptr())}
 pub fn clear(&mut self){self.info=None;}
 pub fn weak(&self)->Weak<SharingInfo>{self.info.as_ref().map(Rc::downgrade).unwrap_or_default()}}
#[cfg(test)] mod tests{use super::*;
#[test] fn copy_on_write_access(){let a=Handle::new(vec![1,2,3]);
 let b=a.clone_handle();let c=a.clone_handle();
 assert!(a.get_for_read().is_some());
 assert_eq!(a.get_for_read(),b.get_for_read());assert_eq!(b.get_for_read(),c.get_for_read());
 let mut b=b;let data_b1=b.get_for_write();assert!(data_b1.is_some());
 assert_eq!(data_b1.map(|p|p as *const _),b.get_for_read());
 assert_ne!(data_b1.map(|p|p as *const _),a.get_for_read());
 assert_ne!(data_b1.map(|p|p as *const _),c.get_for_read());
 let data_b2=b.get_for_write();assert_eq!(data_b1,data_b2);
 let d=b.clone_handle();b.clear();
 assert!(b.get_for_read().is_none());let mut b=b;assert!(b.get_for_write().is_none());
 assert_eq!(d.get_for_read(),data_b1.map(|p|p as *const _));
 let mut d=d;assert_eq!(d.get_for_write(),data_b1);}
#[test] fn weak_user(){let a=Handle::new(vec![1]);let weak=a.weak();
 assert!(weak.upgrade().is_some());
 let b=a.clone_handle();assert!(weak.upgrade().is_some());
 drop(a);drop(b);assert!(weak.upgrade().is_none());}
#[test] fn version(){let mut a=Handle::new(vec![1]);let b=a.clone_handle();
 let old=b.info.as_ref().unwrap().version.get();
 a.get_for_write();
 // new info has bumped version relative to old shared info
 assert_eq!(old,0);assert!(a.info.as_ref().unwrap().version.get()>old);}
}
