//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-printers.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 1201 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-printers.h";
pub const ORIGINAL_LINES: u32 = 1201;
pub const STATUS: &str = "written-partial: UniversalPrinter SFINAE printer selection, protobuf/absl printers and FormatForComparison specializations simplified to trait-based printing";

pub trait PrintTo{fn print_to(&self)->String;}
impl PrintTo for bool{fn print_to(&self)->String{self.to_string()}}
impl PrintTo for i64{fn print_to(&self)->String{self.to_string()}}
impl PrintTo for u64{fn print_to(&self)->String{self.to_string()}}
impl PrintTo for f64{fn print_to(&self)->String{
 if self.is_nan(){"NaN".into()}else if self.is_infinite(){
  if *self>0.0{"inf".into()}else{"-inf".into()}}else{format!("{}",self)}}}
impl PrintTo for char{fn print_to(&self)->String{format!("'{}' ({})",self,*self as u32)}}
impl PrintTo for String{fn print_to(&self)->String{format!("{:?}",self)}}
impl<T:PrintTo> PrintTo for Vec<T>{fn print_to(&self)->String{
 format!("{{ {} }}",self.iter().map(|x|x.print_to()).collect::<Vec<_>>().join(", "))}}
impl<T:PrintTo> PrintTo for Option<T>{fn print_to(&self)->String{
 match self{Some(v)=>v.print_to(),None=>"NULL".into()}}}
pub fn print_pointer<T>(p:Option<&T>)->String{
 match p{Some(v)=>format!("{:p}",v),None=>"NULL".into()}}
pub fn print_bytes(bytes:&[u8])->String{
 bytes.iter().map(|b|format!("{:02x}",b)).collect::<Vec<_>>().join(" ")}
pub fn print_string_view(s:&str)->String{format!("{:?}",s)}
/// FormatForComparison: quote strings, leave numbers bare.
pub fn format_for_comparison_str(s:&str)->String{format!("{:?}",s)}
pub fn format_for_comparison_num(n:i64)->String{n.to_string()}
pub fn universal_print<T:std::fmt::Debug>(v:&T)->String{format!("{:?}",v)}
#[cfg(test)] mod tests{use super::*;#[test]fn printers(){
 assert_eq!(vec![1i64,2].print_to(),"{ 1, 2 }");
 assert_eq!(f64::NAN.print_to(),"NaN");assert_eq!(None::<i64>.print_to(),"NULL");
 assert_eq!(print_bytes(&[0xab,0x01]),"ab 01");}}

pub fn print_tuple2<A:PrintTo,B:PrintTo>(a:&A,b:&B)->String{
 format!("({}, {})",a.print_to(),b.print_to())}
impl<K:PrintTo,V:PrintTo> PrintTo for std::collections::BTreeMap<K,V>{
 fn print_to(&self)->String{
  let items:Vec<String>=self.iter().map(|(k,v)|format!("({}, {})",k.print_to(),v.print_to())).collect();
  format!("{{ {} }}",items.join(", "))}}
impl<T:PrintTo> PrintTo for std::collections::BTreeSet<T>{
 fn print_to(&self)->String{
  format!("{{ {} }}",self.iter().map(|x|x.print_to()).collect::<Vec<_>>().join(", "))}}
pub fn print_wide_string(s:&str)->String{format!("L{:?}",s)}
pub fn print_char_array(bytes:&[u8])->String{
 match std::str::from_utf8(bytes){Ok(s)=>format!("{:?}",s),Err(_)=>print_bytes(bytes)}}
pub fn print_enum_value(name:&str,value:i64)->String{format!("{} ({})",name,value)}
