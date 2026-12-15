//! Cache file operators: open, reload, layer add/remove/move.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_cache.cc";
pub const ORIGINAL_LINES: u32 = 322;
pub const STATUS: &str = "written-partial: CacheFile DNA/archive reload, file-select UI, notifiers";

pub mod opflag{pub const REGISTER:u32=1<<0;pub const UNDO:u32=1<<1;}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum OpStatus{Finished,Cancelled}
#[derive(Clone,Debug)] pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub flag:u32,pub props:&'static [&'static str]}
pub fn operator_table()->Vec<OperatorDef>{vec![
 OperatorDef{idname:"CACHEFILE_OT_open",name:"Open Cache File",description:"Load a cache file",
  flag:0,props:&["filepath","directory","files","filter_glob"]},
 OperatorDef{idname:"CACHEFILE_OT_reload",name:"Refresh Archive",
  description:"Update objects paths list with new data from the archive",
  flag:opflag::REGISTER|opflag::UNDO,props:&[]},
 OperatorDef{idname:"CACHEFILE_OT_layer_add",name:"Add layer",
  description:"Add an override layer to the archive",flag:0,
  props:&["filepath","directory","files","filter_glob"]},
 // Upstream name for remove is also "Add layer" (kept faithful).
 OperatorDef{idname:"CACHEFILE_OT_layer_remove",name:"Add layer",
  description:"Remove an override layer from the archive",
  flag:opflag::REGISTER|opflag::UNDO,props:&[]},
 OperatorDef{idname:"CACHEFILE_OT_layer_move",name:"Move layer",
  description:"Move layer in the list, layers further down the list will overwrite data from the layers higher up",
  flag:opflag::REGISTER|opflag::UNDO,props:&["direction"]},
]}
pub const LAYER_MOVE_ITEMS:&[(i32,&str,&str)]=&[(-1,"UP","Up"),(1,"DOWN","Down")];
#[derive(Clone,Debug)] pub struct CacheFileLayer{pub filepath:String}
#[derive(Clone,Debug,Default)] pub struct CacheFile{pub name:String,pub filepath:String,
 pub layers:Vec<CacheFileLayer>,pub active_layer:usize,pub object_paths:Vec<String>}
impl CacheFile{
 pub fn open(filepath:&str)->Result<Self,String>{
  if filepath.is_empty(){return Err("No filepath given".into());}
  let name=filepath.rsplit('/').next().unwrap_or(filepath).to_string();
  Ok(Self{name,filepath:filepath.into(),layers:Vec::new(),active_layer:0,object_paths:Vec::new()})}
 pub fn reload(&mut self,paths:Vec<String>)->OpStatus{
  self.object_paths=paths;OpStatus::Finished}
 pub fn add_layer(&mut self,filepath:&str)->Result<usize,String>{
  if filepath.is_empty(){return Err("No filepath given".into());}
  self.layers.push(CacheFileLayer{filepath:filepath.into()});
  self.active_layer=self.layers.len();Ok(self.active_layer)}
 pub fn active_layer_ref(&self)->Option<&CacheFileLayer>{
  if self.active_layer==0{None}else{self.layers.get(self.active_layer-1)}}
 pub fn remove_active_layer(&mut self)->OpStatus{
  if self.active_layer==0||self.active_layer>self.layers.len(){return OpStatus::Cancelled;}
  self.layers.remove(self.active_layer-1);
  if self.active_layer>self.layers.len(){self.active_layer=self.layers.len();}
  OpStatus::Finished}
 pub fn move_active_layer(&mut self,direction:i32)->OpStatus{
  if self.active_layer==0{return OpStatus::Cancelled;}
  let idx=self.active_layer-1;
  let target=idx as i32+direction.signum();
  if target<0||target as usize>=self.layers.len(){return OpStatus::Cancelled;}
  self.layers.swap(idx,target as usize);
  self.active_layer=target as usize+1;OpStatus::Finished}
 /// Later layers overwrite earlier ones: effective path resolution order.
 pub fn effective_filepaths(&self)->Vec<&str>{
  std::iter::once(self.filepath.as_str())
   .chain(self.layers.iter().map(|l|l.filepath.as_str())).collect()}
}
pub fn cachefile_init(filepath:Option<&str>,blend_dir:&str)->String{
 // Invoke seeds filepath from the blend file directory when unset.
 filepath.map(|s|s.to_string()).unwrap_or_else(||blend_dir.to_string())}
#[cfg(test)] mod tests{use super::*;
 #[test] fn open_and_layers(){let mut c=CacheFile::open("/tmp/sim.abc").unwrap();
  assert_eq!(c.name,"sim.abc");c.add_layer("/tmp/over.abc").unwrap();
  assert_eq!(c.effective_filepaths().len(),2);}
 #[test] fn move_layer(){let mut c=CacheFile::open("/tmp/a.abc").unwrap();
  c.add_layer("l1").unwrap();c.add_layer("l2").unwrap();c.active_layer=1;
  assert_eq!(c.move_active_layer(1),OpStatus::Finished);
  assert_eq!(c.layers[1].filepath,"l1");assert_eq!(c.active_layer,2);
  assert_eq!(c.move_active_layer(1),OpStatus::Cancelled);}
 #[test] fn remove_layer(){let mut c=CacheFile::open("/tmp/a.abc").unwrap();
  c.add_layer("l1").unwrap();
  assert_eq!(c.remove_active_layer(),OpStatus::Finished);assert!(c.layers.is_empty());}
 #[test] fn table(){assert_eq!(operator_table().len(),5);
  assert_eq!(LAYER_MOVE_ITEMS[0].1,"UP");}}
