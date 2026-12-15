//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_string_utils_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_string_utils_test.cc";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written";

// subject: BLI_string_replace, BLI_uniquename_cb.
pub fn string_replace(s:&mut String,from:&str,to:&str){*s=s.replace(from,to);}
pub fn uniquename_cb(check:impl Fn(&str)->bool,sep:char,name:&str)->String{
 if name.is_empty()||!check(name){return name.to_string();}
 // split trailing .NNN
 let (base,mut num)=match name.rfind(sep){
  Some(i)if name[i+1..].chars().all(|c|c.is_ascii_digit())&&i+1<name.len()=>
   (&name[..i],name[i+1..].parse::<u64>().unwrap_or(0)),
  _=>(name,0)};
 loop{num+=1;let candidate=format!("{base}{sep}{num:03}");
  if !check(&candidate){return candidate;}}}
#[cfg(test)] mod tests{use super::*;
#[test] fn bli_string_replace(){let mut s="foo bar baz".to_string();
 string_replace(&mut s,"bar","hello");assert_eq!(s,"foo hello baz");
 let mut s="foo bar baz world bar".to_string();
 string_replace(&mut s,"bar","hello");assert_eq!(s,"foo hello baz world hello");}
#[test] fn bli_uniquename_cb(){let current=["Foo","Bar","Bar.003","Baz.001","Big.999"];
 let check=|name:&str|current.contains(&name);
 // default-name variant: empty name becomes default
 let with_default=|name:&str|if name.is_empty(){"Default Name".to_string()}
  else{uniquename_cb(check,'.',name)};
 assert_eq!(with_default(""),"Default Name");
 assert_eq!(with_default("Baz"),"Baz");
 assert_eq!(with_default("Foo"),"Foo.001");
 assert_eq!(with_default("Baz.001"),"Baz.002");
 assert_eq!(with_default("Bar.003"),"Bar.004");
 assert_eq!(with_default("Big.999"),"Big.1000");
 assert_eq!(uniquename_cb(check,'.',""),"");
 assert_eq!(uniquename_cb(check,'.',"Baz"),"Baz");
 assert_eq!(uniquename_cb(check,'.',"Foo"),"Foo.001");
 assert_eq!(uniquename_cb(check,'.',"Baz.001"),"Baz.002");
 assert_eq!(uniquename_cb(check,'.',"Bar.003"),"Bar.004");
 assert_eq!(uniquename_cb(check,'.',"Big.999"),"Big.1000");}
}
