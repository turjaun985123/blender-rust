// Port of upstream Blender file `source/blender/blenlib/tests/BLI_ustring_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_ustring_test.cc";
pub const ORIGINAL_LINES: u32 = 261;
pub const STATUS: &str = "written-partial: interning via global Mutex map; concurrency cases use std threads";

// subject: interned UString (global pool, pointer identity via Arc).
use std::collections::HashMap;use std::sync::{Arc,Mutex,OnceLock};
fn pool()->&'static Mutex<HashMap<String,Arc<str>>>{static P:OnceLock<Mutex<HashMap<String,Arc<str>>>>=OnceLock::new();P.get_or_init(Default::default)}
#[derive(Clone,Debug)] pub struct UString(Arc<str>);
impl UString{pub fn new(s:&str)->Self{let mut p=pool().lock().unwrap();
  Self(p.entry(s.to_string()).or_insert_with(||Arc::from(s)).clone())}
 pub fn find(s:&str)->Option<Self>{pool().lock().unwrap().get(s).map(|a|Self(a.clone()))}
 pub fn is_empty(&self)->bool{self.0.is_empty()} pub fn size(&self)->usize{self.0.len()}
 pub fn c_str_ptr(&self)->*const u8{self.0.as_ptr()} pub fn as_str(&self)->&str{&self.0}
 pub fn hash(&self)->u64{use std::hash::{Hash,Hasher};let mut h=std::collections::hash_map::DefaultHasher::new();self.0.hash(&mut h);h.finish()}}
impl Default for UString{fn default()->Self{Self::new("")}}
impl PartialEq for UString{fn eq(&self,o:&Self)->bool{Arc::ptr_eq(&self.0,&o.0)||self.0==o.0}}
impl PartialEq<&str> for UString{fn eq(&self,o:&&str)->bool{&*self.0==*o}}
impl Eq for UString{} impl std::hash::Hash for UString{fn hash<H:std::hash::Hasher>(&self,s:&mut H){self.0.hash(s);}}
#[cfg(test)] mod tests{use super::*;use std::collections::HashMap;
#[test] fn map_ustring(){let mut m=HashMap::new();m.insert(UString::new("hello"),1);m.insert(UString::new("world"),2);
 assert_eq!(m[&UString::new("hello")],1);assert_eq!(m[&UString::new("world")],2);}
#[test] fn map_string_ref(){let mut m=HashMap::new();m.insert(UString::new("hello"),1);m.insert(UString::new("world"),2);
 assert_eq!(m.get(&UString::new("hello")),Some(&1));assert_eq!(m.get(&UString::new("world")),Some(&2));}
#[test] fn map_std_string(){let mut m:HashMap<String,i32>=HashMap::new();m.insert("hello".into(),1);m.insert("world".into(),2);
 assert_eq!(m["hello"],1);assert_eq!(m["world"],2);}
#[test] fn equality(){let a=UString::new("test");assert_eq!(a,UString::new("test"));assert!(a=="test");assert_eq!(a.as_str(),"test");}
#[test] fn unique_correctness(){let a=UString::new("unique_correctness_x");let b=UString::new("unique_correctness_x");
 let c=UString::new(&format!("unique_correctness_{}",'x'));assert_eq!(a.c_str_ptr(),b.c_str_ptr());assert_eq!(a.c_str_ptr(),c.c_str_ptr());assert_eq!(a,b);}
#[test] fn empty(){let d=UString::default();let l=UString::new("");assert!(d.is_empty()&&l.is_empty());assert_eq!(l.size(),0);
 assert_eq!(l.as_str(),"");assert_eq!(l.hash(),d.hash());assert_eq!(l.c_str_ptr(),UString::new("").c_str_ptr());assert_eq!(d,l);}
#[test] fn find(){let a=UString::new("ustring_find_test");assert!(UString::find("ustring_find_test_missing").is_none());
 assert_eq!(UString::find("ustring_find_test"),Some(a));
 // Intern "" first: find() only returns already-interned strings (upstream
 // UString::find), and assert_eq! evaluates the left side first, so relying
 // on Some(UString::default()) to intern "" made this order-dependent.
 let empty=UString::default();assert_eq!(UString::find(""),Some(empty));}
#[test] fn long_string(){let a=UString::new(&"a".repeat(500));assert_eq!(a.size(),500);assert_eq!(&a.as_str()[0..1],"a");assert_eq!(&a.as_str()[499..500],"a");
 let b=UString::new(&format!("{}{}","b".repeat(300),"c".repeat(300)));assert_eq!(b.size(),600);
 assert_eq!(&b.as_str()[299..300],"b");assert_eq!(&b.as_str()[300..301],"c");assert_eq!(&b.as_str()[599..600],"c");}
#[test] fn literal_operator(){let a=UString::new("literal_op_test");let b=UString::new("literal_op_test");
 assert_eq!(a.c_str_ptr(),b.c_str_ptr());assert_eq!(a,b);}
#[test] fn hashing(){let mut m=HashMap::new();m.insert(UString::new("hashing_test_alpha"),1);m.insert(UString::new("hashing_test_beta"),2);
 assert_eq!(m.len(),2);assert_eq!(m[&UString::new("hashing_test_alpha")],1);assert_eq!(m[&UString::new("hashing_test_beta")],2);}
#[test] fn concurrency(){let hs:Vec<_>=(0..8).map(|_|std::thread::spawn(||(0..100).map(|i|UString::new(&format!("conc_{i}"))).collect::<Vec<_>>())).collect();
 let rs:Vec<_>=hs.into_iter().map(|h|h.join().unwrap()).collect();
 for i in 0..100{for r in &rs{assert_eq!(r[i].c_str_ptr(),rs[0][i].c_str_ptr());assert_eq!(r[i].as_str(),format!("conc_{i}"));}}}
#[test] fn concurrent_same_new_string(){let hs:Vec<_>=(0..8).map(|_|std::thread::spawn(||UString::new("concurrent_same_new_string_xyz"))).collect();
 let rs:Vec<_>=hs.into_iter().map(|h|h.join().unwrap()).collect();
 for r in &rs{assert_eq!(r.c_str_ptr(),rs[0].c_str_ptr());}}
}
