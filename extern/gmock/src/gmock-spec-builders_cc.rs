//! Port of upstream Blender file `extern/gmock/src/gmock-spec-builders.cc` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 792 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/src/gmock-spec-builders.cc";
pub const ORIGINAL_LINES: u32 = 792;
pub const STATUS: &str = "written-partial: typed FunctionMocker/EXPECT_CALL macro machinery and action invocation not ported; expectation state, prerequisites, registry and reactions ported";

use std::collections::HashMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CallReaction { Allow, Warn, Fail }
#[derive(Clone,Debug)] pub struct ExpectationBase {
 pub file:String, pub line:i32, pub call_count:i32,
 pub lo:i32, pub hi:i32, pub retired:bool, pub prerequisites:Vec<usize> }
impl ExpectationBase{
 pub fn new(file:&str,line:i32)->Self{Self{file:file.into(),line,call_count:0,lo:1,hi:1,retired:false,prerequisites:vec![]}}
 pub fn specify_cardinality(&mut self,lo:i32,hi:i32){self.lo=lo;self.hi=hi;}
 pub fn untyped_times(&mut self,lo:i32,hi:i32){self.specify_cardinality(lo,hi);}
 pub fn is_satisfied(&self)->bool{self.call_count>=self.lo}
 pub fn is_saturated(&self)->bool{self.call_count>=self.hi}
 pub fn is_active(&self)->bool{!self.retired && !self.is_saturated()}
 pub fn record_call(&mut self){self.call_count+=1; if self.is_saturated(){self.retire();}}
 pub fn retire(&mut self){self.retired=true;}
 pub fn describe_call_count(&self)->String{format!("called {} time(s), expected {}..={}",self.call_count,self.lo,self.hi)}
 pub fn check_action_count(&self,actions:usize)->bool{actions as i32<=self.hi.max(1)}
}
#[derive(Clone,Debug,Default)] pub struct ExpectationSet{pub expectations:Vec<ExpectationBase>}
impl ExpectationSet{
 pub fn add(&mut self,e:ExpectationBase)->usize{self.expectations.push(e);self.expectations.len()-1}
 pub fn all_prerequisites_satisfied(&self,idx:usize)->bool{
   self.expectations[idx].prerequisites.iter().all(|&p|self.expectations[p].is_satisfied())}
 pub fn find_unsatisfied_prerequisites(&self,idx:usize)->Vec<usize>{
   self.expectations[idx].prerequisites.iter().cloned().filter(|&p|!self.expectations[p].is_satisfied()).collect()}
 pub fn retire_all_prerequisites(&mut self,idx:usize){
   let pres=self.expectations[idx].prerequisites.clone();
   for p in pres{self.expectations[p].retire();}}
 pub fn verify_and_clear(&mut self)->bool{
   let ok=self.expectations.iter().all(|e|e.is_satisfied()); self.expectations.clear(); ok}
}
pub fn report_uninteresting_call(reaction:CallReaction,msg:&str)->Option<String>{
 match reaction{CallReaction::Allow=>None,CallReaction::Warn=>Some(format!("WARNING: {}",msg)),
 CallReaction::Fail=>Some(format!("FAILURE: {}",msg))}}
#[derive(Clone,Debug,Default)] pub struct UntypedFunctionMockerBase{
 pub owner:Option<usize>, pub name:String, pub expectations:ExpectationSet }
impl UntypedFunctionMockerBase{
 pub fn new()->Self{Self::default()}
 pub fn register_owner(&mut self,owner:usize){self.owner=Some(owner);}
 pub fn set_owner_and_name(&mut self,owner:usize,name:&str){self.owner=Some(owner);self.name=name.into();}
 pub fn mock_object(&self)->Option<usize>{self.owner}
 pub fn name(&self)->&str{&self.name}
 pub fn verify_and_clear_expectations(&mut self)->bool{self.expectations.verify_and_clear()}
}
#[derive(Default)] pub struct MockObjectRegistry{
 pub reactions:HashMap<usize,CallReaction>, pub leaked_allowed:Vec<usize>,
 pub mockers:HashMap<usize,Vec<UntypedFunctionMockerBase>> }
impl MockObjectRegistry{
 pub fn new()->Self{Self::default()}
 pub fn set_reaction(&mut self,obj:usize,r:CallReaction){self.reactions.insert(obj,r);}
 pub fn allow_uninteresting_calls(&mut self,obj:usize){self.set_reaction(obj,CallReaction::Allow);}
 pub fn warn_uninteresting_calls(&mut self,obj:usize){self.set_reaction(obj,CallReaction::Warn);}
 pub fn fail_uninteresting_calls(&mut self,obj:usize){self.set_reaction(obj,CallReaction::Fail);}
 pub fn unregister_call_reaction(&mut self,obj:usize){self.reactions.remove(&obj);}
 pub fn reaction(&self,obj:usize)->CallReaction{*self.reactions.get(&obj).unwrap_or(&CallReaction::Warn)}
 pub fn is_naggy(&self,obj:usize)->bool{self.reaction(obj)==CallReaction::Warn}
 pub fn is_nice(&self,obj:usize)->bool{self.reaction(obj)==CallReaction::Allow}
 pub fn is_strict(&self,obj:usize)->bool{self.reaction(obj)==CallReaction::Fail}
 pub fn allow_leak(&mut self,obj:usize){self.leaked_allowed.push(obj);}
 pub fn register(&mut self,obj:usize,m:UntypedFunctionMockerBase){self.mockers.entry(obj).or_default().push(m);}
 pub fn verify_and_clear(&mut self,obj:usize)->bool{
   let mut ok=true; if let Some(ms)=self.mockers.get_mut(&obj){for m in ms{ok&=m.verify_and_clear_expectations();}} ok}
 pub fn leaked_objects(&self)->Vec<usize>{self.mockers.keys().cloned().filter(|o|!self.leaked_allowed.contains(o)).collect()}
}
pub fn log_with_location(file:&str,line:i32,msg:&str)->String{format!("{}:{}: {}",file,line,msg)}
#[cfg(test)] mod tests{use super::*;#[test]fn spec(){
 let mut s=ExpectationSet::default(); let a=s.add(ExpectationBase::new("f",1));
 let mut e=ExpectationBase::new("f",2); e.prerequisites=vec![a]; let b=s.add(e);
 assert!(!s.all_prerequisites_satisfied(b)); s.expectations[a].record_call();
 assert!(s.all_prerequisites_satisfied(b));
 let mut r=MockObjectRegistry::new(); r.fail_uninteresting_calls(7); assert!(r.is_strict(7));}}

impl ExpectationSet{
 pub fn active_count(&self)->usize{self.expectations.iter().filter(|e|e.is_active()).count()}
 pub fn satisfied_count(&self)->usize{self.expectations.iter().filter(|e|e.is_satisfied()).count()}
 pub fn describe_unsatisfied(&self)->Vec<String>{
  self.expectations.iter().filter(|e|!e.is_satisfied())
   .map(|e|format!("{}:{}: {}",e.file,e.line,e.describe_call_count())).collect()}
}
impl MockObjectRegistry{
 pub fn total_mockers(&self)->usize{self.mockers.values().map(|v|v.len()).sum()}
 pub fn clear(&mut self){self.mockers.clear();self.reactions.clear();}
}
#[derive(Clone,Debug)] pub struct Sequence{pub name:String,pub expectation_ids:Vec<usize>}
impl Sequence{
 pub fn new(name:&str)->Self{Self{name:name.into(),expectation_ids:vec![]}}
 pub fn add(&mut self,id:usize){self.expectation_ids.push(id);}
 /// InSequence: each expectation is prerequisite of the next.
 pub fn apply_prerequisites(&self,set:&mut ExpectationSet){
  for w in self.expectation_ids.windows(2){
   set.expectations[w[1]].prerequisites.push(w[0]);}}}
