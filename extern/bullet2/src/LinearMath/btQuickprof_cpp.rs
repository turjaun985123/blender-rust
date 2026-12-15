//! Rust port of Bullet LinearMath `btQuickprof.cpp` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btQuickprof.cpp";
pub const ORIGINAL_LINES: u32 = 802;
pub const STATUS: &str = "written-partial: platform cycle-counter timers, btEnterProfileZoneFunc hooks and global singleton unported; profile tree/clock implemented";

use std::time::{Duration,Instant};
/// btClock: monotonic timer.
#[derive(Clone,Copy,Debug)]
pub struct BtClock{start:Instant}
impl BtClock{
 pub fn new()->Self{Self{start:Instant::now()}}
 pub fn reset(&mut self){self.start=Instant::now();}
 pub fn elapsed(&self)->Duration{self.start.elapsed()}
 pub fn elapsed_micros(&self)->u64{self.elapsed().as_micros() as u64}
 pub fn elapsed_millis(&self)->f64{self.elapsed().as_secs_f64()*1000.0}
}
impl Default for BtClock{fn default()->Self{Self::new()}}
#[derive(Clone,Debug,Default)]
pub struct ProfileNode{
 pub name:String,pub total:Duration,pub self_time:Duration,
 pub calls:u64,pub children:Vec<ProfileNode>}
impl ProfileNode{
 pub fn new(name:&str)->Self{Self{name:name.to_owned(),..Self::default()}}
 pub fn child_mut(&mut self,name:&str)->&mut ProfileNode{
  if let Some(i)=self.children.iter().position(|c|c.name==name){
   &mut self.children[i]}
  else{self.children.push(ProfileNode::new(name));
   self.children.last_mut().unwrap()}}
 pub fn find(&self,name:&str)->Option<&ProfileNode>{
  if self.name==name{return Some(self);}
  self.children.iter().find_map(|c|c.find(name))}
 pub fn reset(&mut self){
  self.total=Duration::ZERO;self.self_time=Duration::ZERO;self.calls=0;
  for c in &mut self.children{c.reset();}}
 pub fn report(&self,indent:usize,out:&mut String){
  out.push_str(&format!("{}{} calls={} total={:.3}ms self={:.3}ms\n",
   " ".repeat(indent),self.name,self.calls,
   self.total.as_secs_f64()*1000.0,self.self_time.as_secs_f64()*1000.0));
  for c in &self.children{c.report(indent+2,out);}}
}
/// CProfileManager: stack of open zones over a node tree. Explicit
/// enter/leave (RAII sample below) instead of the original globals.
#[derive(Debug)]
pub struct ProfileManager{
 pub root:ProfileNode,stack:Vec<(Vec<String>,Instant,Duration)>}
impl ProfileManager{
 pub fn new()->Self{Self{root:ProfileNode::new("root"),stack:vec![]}}
 pub fn enter(&mut self,name:&str){
  let mut path:Vec<String>=self.stack.last().map(|(p,_,_)|p.clone()).unwrap_or_default();
  path.push(name.to_owned());
  self.stack.push((path,Instant::now(),Duration::ZERO));}
 pub fn leave(&mut self){
  if let Some((path,start,child_time))=self.stack.pop(){
   let elapsed=start.elapsed();
   let mut node=&mut self.root;
   for name in &path{node=node.child_mut(name);}
   node.total+=elapsed;node.calls+=1;
   node.self_time+=elapsed.saturating_sub(child_time);
   if let Some(parent)=self.stack.last_mut(){parent.2+=elapsed;}}}
 pub fn depth(&self)->usize{self.stack.len()}
 pub fn reset(&mut self){self.root.reset();self.stack.clear();}
 pub fn report(&self)->String{let mut s=String::new();
  self.root.report(0,&mut s);s}
 /// Flat iterator over (path,node) like CProfileIterator walks.
 pub fn iter_nodes(&self)->Vec<(String,&ProfileNode)>{
  fn walk<'a>(node:&'a ProfileNode,prefix:&str,out:&mut Vec<(String,&'a ProfileNode)>){
   for c in &node.children{
    let path=if prefix.is_empty(){c.name.clone()}else{format!("{}/{}",prefix,c.name)};
    out.push((path.clone(),c));walk(c,&path,out);}}
  let mut out=Vec::new();walk(&self.root,"",&mut out);out}
}
impl Default for ProfileManager{fn default()->Self{Self::new()}}
/// CProfileSample RAII guard borrowing the manager.
pub struct ProfileSample<'a>{manager:&'a mut ProfileManager}
impl<'a> ProfileSample<'a>{
 pub fn new(manager:&'a mut ProfileManager,name:&str)->Self{
  manager.enter(name);Self{manager}}
 pub fn manager(&mut self)->&mut ProfileManager{self.manager}
}
impl Drop for ProfileSample<'_>{fn drop(&mut self){self.manager.leave();}}

#[cfg(test)]
mod tests{use super::*;
 #[test]fn nested_zones(){
  let mut m=ProfileManager::new();
  m.enter("frame");m.enter("physics");m.leave();m.enter("render");m.leave();m.leave();
  assert_eq!(m.depth(),0);
  let frame=m.root.find("frame").unwrap();
  assert_eq!(frame.calls,1);assert_eq!(frame.children.len(),2);
  assert!(m.report().contains("physics"));
  {let _s=ProfileSample::new(&mut m,"scoped");}
  assert_eq!(m.root.find("scoped").unwrap().calls,1);
  m.reset();assert_eq!(m.root.find("frame").unwrap().calls,0);}}
