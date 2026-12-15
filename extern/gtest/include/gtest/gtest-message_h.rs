//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-message.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 251 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-message.h";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: Message ostream repeater overload set (pointers, wchar) simplified to Display appends";

#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct Message{buf:String}
impl Message{
 pub fn new()->Self{Self::default()}
 pub fn from_str(s:&str)->Self{Self{buf:s.into()}}
 pub fn append(&mut self,s:&str)->&mut Self{self.buf.push_str(s);self}
 pub fn append_display<T:std::fmt::Display>(&mut self,v:&T)->&mut Self{
   self.buf.push_str(&v.to_string());self}
 pub fn append_bool(&mut self,b:bool)->&mut Self{self.append(if b{"true"}else{"false"})}
 pub fn append_null(&mut self)->&mut Self{self.append("(null)")}
 pub fn get_string(&self)->&str{&self.buf}
 pub fn is_empty(&self)->bool{self.buf.is_empty()}
}
impl std::fmt::Display for Message{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{}",self.buf)}}
impl From<&str> for Message{fn from(s:&str)->Self{Self::from_str(s)}}
#[cfg(test)] mod tests{use super::*;#[test]fn msg(){
 let mut m=Message::new();m.append("x=").append_display(&42).append_bool(true);
 assert_eq!(m.get_string(),"x=42true");}}
