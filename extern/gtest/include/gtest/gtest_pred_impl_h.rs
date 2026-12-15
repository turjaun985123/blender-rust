//! Port of upstream Blender file `extern/gtest/include/gtest/gtest_pred_impl.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 279 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest_pred_impl.h";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: EXPECT_PRED_FORMAT1..5 macro arity variants simplified to generic predicate helpers";

#[derive(Clone,Debug,PartialEq,Eq)] pub struct PredResult{pub success:bool,pub message:String}
pub fn pred1<T,F:Fn(&T)->bool>(pred:F,expr:&str,value:&T,printed:&str)->PredResult{
 if pred(value){PredResult{success:true,message:String::new()}}
 else{PredResult{success:false,message:format!("{}({}) evaluated to false, where {} evaluates to {}",expr,printed,expr,printed)}}}
pub fn pred2<A,B,F:Fn(&A,&B)->bool>(pred:F,e1:&str,e2:&str,a:&A,b:&B,p1:&str,p2:&str)->PredResult{
 if pred(a,b){PredResult{success:true,message:String::new()}}
 else{PredResult{success:false,message:format!("predicate({}, {}) is false, where {}={}, {}={}",e1,e2,e1,p1,e2,p2)}}}
pub fn eq_pred<T:PartialEq>(a:&T,b:&T)->bool{a==b}
pub fn ne_pred<T:PartialEq>(a:&T,b:&T)->bool{a!=b}
pub fn lt_pred<T:PartialOrd>(a:&T,b:&T)->bool{a<b}
pub fn format_binary_failure(op:&str,left_expr:&str,right_expr:&str,left:&str,right:&str)->String{
 format!("Expected: ({} ) {} ({}), actual: {} vs {}",left_expr,op,right_expr,left,right)}
#[cfg(test)] mod tests{use super::*;#[test]fn pred(){
 assert!(pred2(eq_pred::<i32>,"a","b",&1,&1,"1","1").success);
 assert!(!pred1(|x:&i32|*x>0,"Positive",&-1,"-1").success);}}
