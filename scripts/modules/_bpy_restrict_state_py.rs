//! RestrictBlend context manager.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_restrict_state.py";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial: bpy module swapping omitted; restricted context/data semantics ported over stand-ins";

pub const ALL_EXPORTS:&[&str]=&["RestrictBlend"];
#[derive(Clone,Debug,PartialEq)] pub struct RestrictedContext{
 pub window_manager:String,pub preferences:String}
impl RestrictedContext{
 pub fn window_manager(&self)->&str{&self.window_manager} // data.window_managers[0]
 pub fn preferences(&self)->&str{&self.preferences}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct RestrictedData; // no attributes at all
#[derive(Clone,Debug,PartialEq)] pub enum BpyData{Real(String),Restricted}
#[derive(Clone,Debug,PartialEq)] pub enum BpyContext{Real(String),Restricted(RestrictedContext)}
#[derive(Clone,Debug)] pub struct BpyModule{pub data:BpyData,pub context:BpyContext}
/// Swaps bpy.data/bpy.context for restricted stand-ins on enter, restores on exit.
pub struct RestrictBlend{saved_data:Option<BpyData>,saved_context:Option<BpyContext>,
 pub restricted:RestrictedContext}
impl RestrictBlend{
 pub fn new(window_manager:&str,preferences:&str)->Self{Self{saved_data:None,saved_context:None,
  restricted:RestrictedContext{window_manager:window_manager.into(),preferences:preferences.into()}}}
 pub fn enter(&mut self,bpy:&mut BpyModule){
  self.saved_data=Some(std::mem::replace(&mut bpy.data,BpyData::Restricted));
  self.saved_context=Some(std::mem::replace(&mut bpy.context,
   BpyContext::Restricted(self.restricted.clone())));}
 pub fn exit(&mut self,bpy:&mut BpyModule){
  if let Some(d)=self.saved_data.take(){bpy.data=d;}
  if let Some(c)=self.saved_context.take(){bpy.context=c;}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn swap(){let mut bpy=BpyModule{data:BpyData::Real("data".into()),
   context:BpyContext::Real("ctx".into())};
  let mut r=RestrictBlend::new("wm","pref");r.enter(&mut bpy);
  assert_eq!(bpy.data,BpyData::Restricted);r.exit(&mut bpy);
  assert_eq!(bpy.data,BpyData::Real("data".into()));}}
