//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-param-test.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 546 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-param-test.h";
pub const ORIGINAL_LINES: u32 = 546;
pub const STATUS: &str = "written-partial: INSTANTIATE_TEST_SUITE_P macro registration and ValuesIn generator templates simplified to value lists";

#[derive(Clone,Debug)] pub struct TestParamInfo<T>{pub param:T,pub index:usize}
impl<T> TestParamInfo<T>{pub fn new(param:T,index:usize)->Self{Self{param,index}}}
pub fn values<T:Clone>(vals:&[T])->Vec<T>{vals.to_vec()}
pub fn range(start:i64,end:i64,step:i64)->Vec<i64>{
 let mut out=Vec::new(); if step<=0{return out;}
 let mut v=start; while v<end{out.push(v);v+=step;} out}
pub fn bool_values()->Vec<bool>{vec![false,true]}
pub fn combine<A:Clone,B:Clone>(a:&[A],b:&[B])->Vec<(A,B)>{
 let mut out=Vec::new(); for x in a{for y in b{out.push((x.clone(),y.clone()));}} out}
#[derive(Clone,Debug)] pub struct ParameterizedSuite<T>{
 pub suite_name:String,pub instantiation_name:String,pub params:Vec<T>,
 pub name_generator:fn(&TestParamInfo<T>)->String }
impl<T:Clone> ParameterizedSuite<T>{
 pub fn test_names(&self)->Vec<String>{
  self.params.iter().enumerate().map(|(i,p)|{
   let info=TestParamInfo::new(p.clone(),i);
   format!("{}/{}.{}",self.instantiation_name,self.suite_name,(self.name_generator)(&info))}).collect()}
 pub fn count(&self)->usize{self.params.len()}}
pub fn default_param_name<T>(info:&TestParamInfo<T>)->String{info.index.to_string()}
#[cfg(test)] mod tests{use super::*;#[test]fn param(){
 assert_eq!(range(0,5,2),vec![0,2,4]);assert_eq!(combine(&[1,2],&['a']).len(),2);
 let s=ParameterizedSuite{suite_name:"Foo".into(),instantiation_name:"Inst".into(),params:vec![10,20],name_generator:default_param_name};
 assert_eq!(s.test_names(),vec!["Inst/Foo.0".to_string(),"Inst/Foo.1".to_string()]);}}

pub fn values_in<T:Clone>(container:&[T])->Vec<T>{container.to_vec()}
pub fn param_name_from_value<T:std::fmt::Display>(info:&TestParamInfo<T>)->String{
 info.param.to_string().chars().filter(|c|c.is_alphanumeric()||*c=='_').collect()}
impl<T:Clone> ParameterizedSuite<T>{
 pub fn params_with_index(&self)->Vec<TestParamInfo<T>>{
  self.params.iter().cloned().enumerate().map(|(i,p)|TestParamInfo::new(p,i)).collect()}
}
pub fn combine3<A:Clone,B:Clone,C:Clone>(a:&[A],b:&[B],c:&[C])->Vec<(A,B,C)>{
 let mut out=Vec::new();
 for x in a{for y in b{for z in c{out.push((x.clone(),y.clone(),z.clone()));}}} out}
