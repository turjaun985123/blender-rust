//! Error/assertion tests: disable, text suppression, custom handler.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/error_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/error_test.cc";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written-partial: compile-time LEMON_ASSERT enable/disable macros and abort-on-failure omitted; runtime disable, text suppression and custom-handler semantics ported";
/// LEMON assertion/error handling (lemon/error.h, assert.h) as tested:
/// assertions can be disabled, given custom handlers, and their text
/// suppressed; failures raise instead of aborting in this port.
use std::cell::Cell;
thread_local!{
    static ENABLED:Cell<bool>=const{Cell::new(true)};
    static TEXT_ENABLED:Cell<bool>=const{Cell::new(true)};
    static CUSTOM_HANDLER:Cell<bool>=const{Cell::new(false)};
    static HANDLER_CALLS:Cell<u32>=const{Cell::new(0)};}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct AssertionError{pub file:&'static str,pub line:u32,pub text:String}
impl std::fmt::Display for AssertionError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        if TEXT_ENABLED.with(|t|t.get()){
            write!(f,"Assertion failed: {} ({}:{})",self.text,self.file,self.line)}
        else{write!(f,"Assertion failed ({}:{})",self.file,self.line)}}}
impl std::error::Error for AssertionError{}
pub fn set_assertions_enabled(on:bool){ENABLED.with(|e|e.set(on));}
pub fn assertions_enabled()->bool{ENABLED.with(|e|e.get())}
pub fn set_assertion_text_enabled(on:bool){TEXT_ENABLED.with(|t|t.set(on));}
pub fn assertion_text_enabled()->bool{TEXT_ENABLED.with(|t|t.get())}
/// Install (or remove) the custom assertion handler.
pub fn set_custom_handler(on:bool){CUSTOM_HANDLER.with(|c|c.set(on));}
pub fn handler_calls()->u32{HANDLER_CALLS.with(|c|c.get())}
pub fn reset_handler_calls(){HANDLER_CALLS.with(|c|c.set(0));}
/// LEMON_ASSERT(cond, text): Ok when disabled or cond holds; on failure
/// the custom handler runs if installed, else an error is returned.
pub fn lemon_assert(cond:bool,text:&str,file:&'static str,line:u32)
    ->Result<(),AssertionError>{
    if !assertions_enabled()||cond{return Ok(());}
    if CUSTOM_HANDLER.with(|c|c.get()){
        HANDLER_CALLS.with(|c|c.set(c.get()+1));return Ok(());}
    Err(AssertionError{file,line,text:text.to_string()})}
macro_rules! lemon_assert{($cond:expr,$text:expr)=>
    {lemon_assert($cond,$text,file!(),line!())}}
pub fn no_assertion_text_disable()->bool{
    set_assertion_text_enabled(true);set_assertions_enabled(false);
    let r=lemon_assert!(false,"must not fire");
    set_assertions_enabled(true);r.is_ok()}
pub fn assertion_text_disable()->bool{
    set_assertions_enabled(true);set_assertion_text_enabled(false);
    let r=lemon_assert!(false,"hidden text");
    set_assertion_text_enabled(true);
    match r{Err(e)=>!format!("{}",e).contains("hidden text"),Ok(())=>false}}
pub fn check_assertion_disable()->bool{
    no_assertion_text_disable()&&assertion_text_disable()
    &&lemon_assert!(true,"fine").is_ok()
    &&lemon_assert!(false,"boom").is_err()}
pub fn my_assert_handler()->bool{
    // the custom handler: counts invocations, swallows the failure
    reset_handler_calls();set_custom_handler(true);
    let r=lemon_assert!(false,"handled");
    set_custom_handler(false);
    r.is_ok()&&handler_calls()==1}
pub fn no_assertion_text_custom()->bool{
    set_assertion_text_enabled(true);my_assert_handler()}
pub fn assertion_text_custom()->bool{
    set_assertion_text_enabled(false);
    let ok=my_assert_handler();
    set_assertion_text_enabled(true);ok}
pub fn check_assertion_custom()->bool{
    no_assertion_text_custom()&&assertion_text_custom()
    &&lemon_assert!(false,"unhandled again").is_err()}
pub fn main()->i32{
    if check_assertion_disable()&&check_assertion_custom(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn error(){assert_eq!(main(),0);}}
