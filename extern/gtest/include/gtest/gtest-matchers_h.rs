//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-matchers.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 923 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-matchers.h";
pub const ORIGINAL_LINES: u32 = 923;
pub const STATUS: &str = "written-partial: Matcher<T> type-erasure vtable, PolymorphicMatcher and container matcher templates simplified to a trait + concrete matchers";

pub trait Matcher<T>{fn matches(&self,value:&T)->bool;fn describe(&self)->String;
 fn describe_negation(&self)->String{format!("not ({})",self.describe())}}
pub struct MatchResultListener{pub messages:Vec<String>}
impl MatchResultListener{pub fn new()->Self{Self{messages:vec![]}}
 pub fn stream(&mut self,m:&str){self.messages.push(m.into());}}
#[derive(Clone,Debug)] pub struct EqMatcher<T:PartialEq+std::fmt::Debug>(pub T);
impl<T:PartialEq+std::fmt::Debug> Matcher<T> for EqMatcher<T>{
 fn matches(&self,v:&T)->bool{v==&self.0} fn describe(&self)->String{format!("is equal to {:?}",self.0)}}
macro_rules! cmp_matcher{($name:ident,$op:tt,$desc:expr)=> {
 #[derive(Clone,Debug)] pub struct $name<T>(pub T);
 impl<T:PartialOrd+std::fmt::Debug> Matcher<T> for $name<T>{
  fn matches(&self,v:&T)->bool{v $op &self.0}
  fn describe(&self)->String{format!("{} {:?}",$desc,self.0)}}}}
cmp_matcher!(NeMatcher,!=,"is not equal to");
cmp_matcher!(LtMatcher,<,"is <");
cmp_matcher!(GtMatcher,>,"is >");
cmp_matcher!(LeMatcher,<=,"is <=");
cmp_matcher!(GeMatcher,>=,"is >=");
#[derive(Clone,Debug)] pub struct StrEqMatcher(pub String);
impl Matcher<str> for StrEqMatcher{fn matches(&self,v:&str)->bool{v==self.0}
 fn describe(&self)->String{format!("is equal to {:?}",self.0)}}
#[derive(Clone,Debug)] pub struct HasSubstrMatcher(pub String);
impl Matcher<str> for HasSubstrMatcher{fn matches(&self,v:&str)->bool{v.contains(&self.0)}
 fn describe(&self)->String{format!("has substring {:?}",self.0)}}
#[derive(Clone,Debug)] pub struct StartsWithMatcher(pub String);
impl Matcher<str> for StartsWithMatcher{fn matches(&self,v:&str)->bool{v.starts_with(&self.0)}
 fn describe(&self)->String{format!("starts with {:?}",self.0)}}
#[derive(Clone,Debug)] pub struct EndsWithMatcher(pub String);
impl Matcher<str> for EndsWithMatcher{fn matches(&self,v:&str)->bool{v.ends_with(&self.0)}
 fn describe(&self)->String{format!("ends with {:?}",self.0)}}
#[derive(Clone,Copy,Debug)] pub struct IsEmptyMatcher;
impl<T> Matcher<Vec<T>> for IsEmptyMatcher{fn matches(&self,v:&Vec<T>)->bool{v.is_empty()}
 fn describe(&self)->String{"is empty".into()}}
#[derive(Clone,Copy,Debug)] pub struct SizeIsMatcher(pub usize);
impl<T> Matcher<Vec<T>> for SizeIsMatcher{fn matches(&self,v:&Vec<T>)->bool{v.len()==self.0}
 fn describe(&self)->String{format!("has size {}",self.0)}}
pub struct NotMatcher<M>(pub M);
impl<T,M:Matcher<T>> Matcher<T> for NotMatcher<M>{
 fn matches(&self,v:&T)->bool{!self.0.matches(v)}
 fn describe(&self)->String{self.0.describe_negation()}}
pub struct AllOfMatcher<T>{pub matchers:Vec<Box<dyn Matcher<T>>>}
impl<T> Matcher<T> for AllOfMatcher<T>{
 fn matches(&self,v:&T)->bool{self.matchers.iter().all(|m|m.matches(v))}
 fn describe(&self)->String{self.matchers.iter().map(|m|m.describe()).collect::<Vec<_>>().join(" and ")}}
pub struct AnyOfMatcher<T>{pub matchers:Vec<Box<dyn Matcher<T>>>}
impl<T> Matcher<T> for AnyOfMatcher<T>{
 fn matches(&self,v:&T)->bool{self.matchers.iter().any(|m|m.matches(v))}
 fn describe(&self)->String{self.matchers.iter().map(|m|m.describe()).collect::<Vec<_>>().join(" or ")}}
pub fn eq<T:PartialEq+std::fmt::Debug>(v:T)->EqMatcher<T>{EqMatcher(v)}
pub fn has_substr(s:&str)->HasSubstrMatcher{HasSubstrMatcher(s.into())}
pub fn explain_match<T,M:Matcher<T>>(m:&M,v:&T)->String{
 if m.matches(v){format!("matches: {}",m.describe())}else{format!("does not match: {}",m.describe())}}
#[cfg(test)] mod tests{use super::*;#[test]fn matchers(){
 assert!(eq(3).matches(&3));assert!(LtMatcher(5).matches(&3));
 assert!(has_substr("ell").matches("hello"));assert!(SizeIsMatcher(2).matches(&vec![1,2]));
 assert!(NotMatcher(eq(1)).matches(&2));}}

#[derive(Clone,Copy,Debug)] pub struct IsNullMatcher;
impl<T> Matcher<Option<T>> for IsNullMatcher{
 fn matches(&self,v:&Option<T>)->bool{v.is_none()}
 fn describe(&self)->String{"is NULL".into()}}
#[derive(Clone,Copy,Debug)] pub struct NotNullMatcher;
impl<T> Matcher<Option<T>> for NotNullMatcher{
 fn matches(&self,v:&Option<T>)->bool{v.is_some()}
 fn describe(&self)->String{"is not NULL".into()}}
#[derive(Clone,Copy,Debug)] pub struct DoubleNearMatcher{pub expected:f64,pub abs_error:f64}
impl Matcher<f64> for DoubleNearMatcher{
 fn matches(&self,v:&f64)->bool{(v-self.expected).abs()<=self.abs_error}
 fn describe(&self)->String{format!("is approximately {} (absolute error <= {})",self.expected,self.abs_error)}}
#[derive(Clone,Debug)] pub struct ContainsMatcher<T:PartialEq+std::fmt::Debug>(pub T);
impl<T:PartialEq+std::fmt::Debug> Matcher<Vec<T>> for ContainsMatcher<T>{
 fn matches(&self,v:&Vec<T>)->bool{v.contains(&self.0)}
 fn describe(&self)->String{format!("contains {:?}",self.0)}}
#[derive(Clone,Debug)] pub struct ElementsAreMatcher<T:PartialEq+std::fmt::Debug>(pub Vec<T>);
impl<T:PartialEq+std::fmt::Debug> Matcher<Vec<T>> for ElementsAreMatcher<T>{
 fn matches(&self,v:&Vec<T>)->bool{v==&self.0}
 fn describe(&self)->String{format!("elements are {:?}",self.0)}}
pub fn is_true()->EqMatcher<bool>{EqMatcher(true)}
pub fn is_false()->EqMatcher<bool>{EqMatcher(false)}
