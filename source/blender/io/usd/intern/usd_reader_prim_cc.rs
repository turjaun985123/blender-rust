//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_prim.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_prim.cc";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written-partial: pxr prim access, BKE report list, set_id_props_from_prim application to real IDs";


#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PropertyImportMode{None,User,All}
#[derive(Clone,Debug,Default)] pub struct Prim{pub path:String,pub valid:bool,pub in_prototype:bool}
impl Prim{pub fn name(&self)->&str{self.path.rsplit('/').next().unwrap_or("")}
 pub fn parent_path(&self)->Option<String>{let i=self.path.rfind('/')?;if i==0{None}else{Some(self.path[..i].to_string())}}}
#[derive(Clone,Debug,Default)] pub struct Object{pub name:String,pub has_data:bool,pub props_from:Vec<String>,pub data_props_from:Vec<String>}
#[derive(Clone,Debug)] pub struct UsdPrimReader{pub name:String,pub object:Option<Object>,pub prim:Prim,pub parent:Option<usize>,pub refcount:i32,pub is_in_instancer_proto:bool,pub property_import_mode:PropertyImportMode,pub has_reports:bool}
impl UsdPrimReader{
 pub fn new(prim:Prim,mode:PropertyImportMode)->Self{let name=prim.name().to_string();Self{name,object:None,prim,parent:None,refcount:0,is_in_instancer_proto:false,property_import_mode:mode,has_reports:false}}
 pub fn valid(&self)->bool{self.prim.valid}
 pub fn incref(&mut self){self.refcount+=1;}
 pub fn decref(&mut self){self.refcount-=1;debug_assert!(self.refcount>=0);}
 pub fn is_in_proto(&self)->bool{self.prim.valid&&(self.prim.in_prototype||self.is_in_instancer_proto)}
 /// Route custom properties: merged parent -> object; no data -> object;
 /// with data -> the data ID. Returns (object_sources, data_sources).
 pub fn set_props(&mut self,merge_with_parent:bool){
  if !self.prim.valid||self.object.is_none()||self.property_import_mode==PropertyImportMode::None{return;}
  let prim_path=self.prim.path.clone();let parent=self.prim.parent_path();
  let obj=self.object.as_mut().unwrap();
  if merge_with_parent{if let Some(p)=parent{obj.props_from.push(p);}}
  if !obj.has_data{obj.props_from.push(prim_path.clone());}
  if obj.has_data{obj.data_props_from.push(prim_path);}
 }
}
#[cfg(test)] mod tests{use super::*;#[test] fn props_routing(){let mut r=UsdPrimReader::new(Prim{path:"/a/b".into(),valid:true,..Default::default()},PropertyImportMode::All);r.object=Some(Object{has_data:true,..Default::default()});r.set_props(true);let o=r.object.unwrap();assert_eq!(o.props_from,vec!["/a"]);assert_eq!(o.data_props_from,vec!["/a/b"]);}
#[test] fn none_mode(){let mut r=UsdPrimReader::new(Prim{path:"/b".into(),valid:true,..Default::default()},PropertyImportMode::None);r.object=Some(Object::default());r.set_props(false);assert!(r.object.unwrap().props_from.is_empty());}}
