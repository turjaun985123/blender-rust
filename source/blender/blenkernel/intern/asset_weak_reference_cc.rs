//! Rust port of upstream `source/blender/blenkernel/intern/asset_weak_reference.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/asset_weak_reference.cc";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str = "written-partial: blend DNA read/write modelled as explicit field encode/decode; Main traversal over modelled ID list";

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash,Hasher};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssetLibraryType { Local=0, User=1, Essentials=2, OnlineEssentials=3 }
impl AssetLibraryType{ pub fn from_i32(v:i32)->Self{match v{1=>Self::User,2=>Self::Essentials,3=>Self::OnlineEssentials,_=>Self::Local}} }
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct AssetWeakReference {
    pub library_type: Option<AssetLibraryType>,
    pub library_identifier: String,
    pub relative_asset_path: String,
}
impl AssetWeakReference{
    pub fn new()->Self{Self::default()}
    pub fn make_reference(library_type:AssetLibraryType,library_identifier:&str,relative_asset_path:&str)->Self{
        Self{library_type:Some(library_type),library_identifier:library_identifier.into(),relative_asset_path:relative_asset_path.into()}
    }
    pub fn is_valid(&self)->bool{ self.library_type.is_some() && !self.relative_asset_path.is_empty() }
    pub fn hash64(&self)->u64{ let mut h=DefaultHasher::new(); self.hash(&mut h); h.finish() }
    /// Blend-write model: (type, identifier, path) fields in order.
    pub fn blend_write(&self)->(i32,String,String){
        (self.library_type.map(|t|t as i32).unwrap_or(0),self.library_identifier.clone(),self.relative_asset_path.clone())
    }
    pub fn blend_read(data:(i32,String,String))->Self{
        Self{library_type:Some(AssetLibraryType::from_i32(data.0)),library_identifier:data.1,relative_asset_path:data.2}
    }
}
#[derive(Clone, Debug, Default)]
pub struct IdWithWeakRefs { pub name:String, pub weak_references: Vec<AssetWeakReference> }
pub fn weak_reference_foreach_main(ids:&mut [IdWithWeakRefs], mut f:impl FnMut(&mut AssetWeakReference)){
    for id in ids { for r in &mut id.weak_references { f(r); } }
}
// Catalog path list (linked list upstream; Vec here, same order semantics).
pub type CatalogPathList = Vec<String>;
pub fn catalog_path_list_free(list:&mut CatalogPathList){ list.clear(); }
pub fn catalog_path_list_duplicate(list:&CatalogPathList)->CatalogPathList{ list.clone() }
pub fn catalog_path_list_blend_write(list:&CatalogPathList)->Vec<String>{ list.clone() }
pub fn catalog_path_list_blend_read(data:Vec<String>)->CatalogPathList{ data }
pub fn catalog_path_list_has_path(list:&CatalogPathList,path:&str)->bool{ list.iter().any(|p|p==path) }
pub fn catalog_path_list_add_path(list:&mut CatalogPathList,path:&str){
    if !catalog_path_list_has_path(list,path){ list.push(path.into()); }
}
pub fn catalog_path_list_remove_path(list:&mut CatalogPathList,path:&str)->bool{
    if let Some(i)=list.iter().position(|p|p==path){ list.remove(i); true } else { false }
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn weak_ref_and_paths(){
   let r=AssetWeakReference::make_reference(AssetLibraryType::User,"Mine","chair.blend/Object/Chair");
   assert!(r.is_valid()); assert_eq!(r,AssetWeakReference::blend_read(r.blend_write()));
   let mut l=CatalogPathList::new();
   catalog_path_list_add_path(&mut l,"Furniture/Chairs");
   catalog_path_list_add_path(&mut l,"Furniture/Chairs");
   assert_eq!(l.len(),1); assert!(catalog_path_list_has_path(&l,"Furniture/Chairs"));
   assert!(catalog_path_list_remove_path(&mut l,"Furniture/Chairs")); assert!(l.is_empty());
 }
}
