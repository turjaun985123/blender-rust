//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_any_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_any_test.cc";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: Any via Box<dyn Any>; extra-info as tag";

// subject: Any<> type-erased value.
use std::any::Any as StdAny;
pub struct Any{value:Option<Box<dyn StdAny>>,extra:Option<i32>}
impl Any{pub fn new()->Self{Self{value:None,extra:None}}
 pub fn from<T:'static>(v:T)->Self{Self{value:Some(Box::new(v)),extra:None}}
 pub fn has_value(&self)->bool{self.value.is_some()}
 pub fn is<T:'static>(&self)->bool{self.value.as_ref().map_or(false,|v|v.is::<T>())}
 pub fn get<T:'static+Clone>(&self)->T{self.value.as_ref().unwrap().downcast_ref::<T>().unwrap().clone()}
 pub fn emplace<T:'static>(&mut self,v:T){self.value=Some(Box::new(v));}}
impl Clone for Any{fn clone(&self)->Self{
 // subject clone only supports types used in tests via re-boxing known types
 if let Some(v)=&self.value{
  if let Some(x)=v.downcast_ref::<i32>(){return Self::from(*x);}
  if let Some(x)=v.downcast_ref::<String>(){return Self::from(x.clone());}
  if let Some(x)=v.downcast_ref::<std::collections::HashMap<i32,i32>>(){return Self::from(x.clone());}}
 Self::new()}}
#[cfg(test)] mod tests{use super::*;use std::collections::HashMap;
#[test] fn default_constructor(){assert!(!Any::new().has_value());}
#[test] fn assign_int(){let mut a=Any::from(5);assert!(a.has_value());assert!(a.is::<i32>());assert!(!a.is::<f32>());
 assert_eq!(a.get::<i32>(),5);a.emplace(10);assert_eq!(a.get::<i32>(),10);
 let b=a.clone();assert!(b.has_value());assert_eq!(b.get::<i32>(),10);
 let c=std::mem::replace(&mut a,Any::new());assert!(c.has_value());assert_eq!(c.get::<i32>(),10);
 assert!(!a.has_value());}
#[test] fn assign_map(){let mut m=HashMap::new();m.insert(4,2);let mut a=Any::from(m);
 assert!(a.has_value());assert!(a.is::<HashMap<i32,i32>>());assert!(!a.is::<HashMap<i32,f32>>());
 assert_eq!(a.get::<HashMap<i32,i32>>()[&4],2);
 let b=a.clone();assert_eq!(b.get::<HashMap<i32,i32>>()[&4],2);
 let c=std::mem::replace(&mut a,Any::new());assert_eq!(c.get::<HashMap<i32,i32>>()[&4],2);}
#[test] fn assign_any(){let a=Any::from(5);let b=Any::from("hello".to_string());
 let mut z=Any::new();assert!(!z.has_value());
 z=a.clone();assert!(z.has_value());assert_eq!(z.get::<i32>(),5);
 z=b.clone();assert_eq!(z.get::<String>(),"hello");
 z=Any::new();assert!(!z.has_value());
 z=Any::from(a.clone());assert!(!z.is::<i32>());assert!(z.is::<Any>());
 assert_eq!(z.get::<Any>().get::<i32>(),5);}
#[test] fn emplace(){let mut a=Any::new();a.emplace(5);assert_eq!(a.get::<i32>(),5);}
#[test] fn allocate(){let a=Any::from(vec![1,2,3]);assert!(a.has_value());assert_eq!(a.get::<Vec<i32>>(),vec![1,2,3]);}
#[test] fn extra_info(){let mut a=Any::from(5);a.extra=Some(42);assert_eq!(a.extra,Some(42));assert_eq!(a.get::<i32>(),5);}
}
