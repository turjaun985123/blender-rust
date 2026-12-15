//! Rust port of upstream `source/blender/blenkernel/intern/asset_edit.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/asset_edit.cc";
pub const ORIGINAL_LINES: u32 = 667;
pub const STATUS: &str = "written-partial: blend-file write/link/reload and asset-system library IO modelled as in-memory Main/library records, not real .blend serialization";

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetMetaData { pub catalog_id: [u8;16], pub catalog_simple_name: String, pub author: String, pub description: String, pub tags: Vec<String> }
impl Default for AssetMetaData { fn default()->Self{Self{catalog_id:[0;16],catalog_simple_name:String::new(),author:String::new(),description:String::new(),tags:Vec::new()}} }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeakReference { pub library_type: LibraryType, pub library_identifier: String, pub relative_asset_path: String }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryType { Local, User, Essentials, OnlineEssentials }

#[derive(Clone, Debug)]
pub struct Id { pub id_type: String, pub name: String, pub library_path: Option<String>, pub is_asset: bool, pub asset_data: Option<AssetMetaData>, pub preview: bool, pub users: u32, pub fake_user: bool }
impl Id {
    pub fn new(id_type:&str,name:&str)->Self{Self{id_type:id_type.into(),name:name.into(),library_path:None,is_asset:false,asset_data:None,preview:false,users:0,fake_user:false}}
    pub fn is_linked(&self)->bool{self.library_path.is_some()}
    /// Name stored inside its library file: asset catalog name if set, else ID name.
    pub fn asset_name_in_library(&self)->&str{
        if let Some(m)=&self.asset_data { if !m.catalog_simple_name.is_empty() { /* catalog name is not asset name; fall through */ } }
        &self.name
    }
    pub fn asset_name_in_library_set(&mut self,name:&str){ self.name=name.to_string(); }
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub ids: Vec<Id>, pub filepath: String }
impl Main {
    pub fn find(&self,id_type:&str,name:&str)->Option<usize>{self.ids.iter().position(|i|i.id_type==id_type&&i.name==name)}
    pub fn find_linked(&self,id_type:&str,name:&str,lib:&str)->Option<usize>{self.ids.iter().position(|i|i.id_type==id_type&&i.name==name&&i.library_path.as_deref()==Some(lib))}
    pub fn unique_name(&self,id_type:&str,base:&str)->String{
        if self.find(id_type,base).is_none(){return base.into();}
        for n in 1..1000 { let c=format!("{base}.{n:03}"); if self.find(id_type,&c).is_none(){return c;} }
        format!("{base}.999")
    }
}
#[derive(Clone, Debug)]
pub struct UserAssetLibrary { pub name:String, pub dirpath:String, pub import_method:String }
#[derive(Default, Debug)]
pub struct Reports(pub Vec<String>);
impl Reports{ pub fn error(&mut self,m:impl Into<String>){self.0.push(m.into());} }

pub fn asset_root_path_for_save(lib:&UserAssetLibrary, _id:&Id)->PathBuf{ Path::new(&lib.dirpath).to_path_buf() }
pub fn asset_blendfile_path_for_save(lib:&UserAssetLibrary,id:&Id)->PathBuf{
    // One .blend per asset, named after the asset, under the library root.
    let safe: String = id.name.chars().map(|c| if c.is_alphanumeric()||matches!(c,'-'|'_'|'.') {c} else {'_'}).collect();
    asset_root_path_for_save(lib,id).join(format!("{safe}.blend"))
}
/// Write `id` into `lib` (modelled): marks it an asset, records library path,
/// returns the file it would be written to. Fails on empty library path.
pub fn asset_write_in_library(main:&mut Main, idx:usize, lib:&UserAssetLibrary, reports:&mut Reports)->Option<PathBuf>{
    if lib.dirpath.is_empty(){ reports.error("asset library has no directory"); return None; }
    let path=asset_blendfile_path_for_save(lib,&main.ids[idx]);
    let id=&mut main.ids[idx];
    id.is_asset=true; if id.asset_data.is_none(){id.asset_data=Some(AssetMetaData::default());}
    id.library_path=Some(path.to_string_lossy().into_owned());
    Some(path)
}
/// Link (or find already-linked) copy of an asset described by `weak`.
pub fn asset_link_id(main:&mut Main, weak:&WeakReference, id_type:&str)->usize{
    let name=Path::new(&weak.relative_asset_path).file_stem().map(|s|s.to_string_lossy().into_owned()).unwrap_or_else(||weak.relative_asset_path.clone());
    let lib=format!("{}/{}",weak.library_identifier.trim_end_matches('/'),weak.relative_asset_path);
    if let Some(i)=main.find_linked(id_type,&name,&lib){return i;}
    let mut id=Id::new(id_type,&name); id.library_path=Some(lib); id.is_asset=true; id.asset_data=Some(AssetMetaData::default());
    main.ids.push(id); main.ids.len()-1
}
pub fn asset_reload(main:&mut Main, idx:usize, reports:&mut Reports)->Option<usize>{
    if !main.ids[idx].is_linked(){ reports.error("cannot reload a local asset"); return None; }
    // Modelled reload: identity preserved, preview regenerated flag set.
    main.ids[idx].preview=true; Some(idx)
}
pub fn weak_reference_for_user_library(lib:&UserAssetLibrary,id:&Id)->WeakReference{
    WeakReference{library_type:LibraryType::User,library_identifier:lib.name.clone(),
        relative_asset_path:format!("{}.blend/{}",id.name,id.name)}
}
pub fn weak_reference_for_essentials(id_type:&str,name:&str)->WeakReference{
    WeakReference{library_type:LibraryType::Essentials,library_identifier:"essentials".into(),
        relative_asset_path:format!("{id_type}/{name}")}
}
pub fn weak_reference_for_online_essentials(id_type:&str,name:&str)->WeakReference{
    WeakReference{library_type:LibraryType::OnlineEssentials,library_identifier:"online_essentials".into(),
        relative_asset_path:format!("{id_type}/{name}")}
}
pub fn asset_edit_id_save_as(main:&mut Main,idx:usize,lib:&UserAssetLibrary,new_name:&str,reports:&mut Reports)->Option<String>{
    if new_name.trim().is_empty(){reports.error("empty asset name");return None;}
    let old=main.ids[idx].name.clone();
    main.ids[idx].asset_name_in_library_set(new_name);
    match asset_write_in_library(main,idx,lib,reports){
        Some(p)=>Some(p.to_string_lossy().into_owned()),
        None=>{main.ids[idx].name=old;None}
    }
}
pub fn asset_edit_id_save(main:&mut Main,idx:usize,lib:&UserAssetLibrary,reports:&mut Reports)->bool{
    asset_write_in_library(main,idx,lib,reports).is_some()
}
pub fn asset_edit_id_rename(main:&mut Main,idx:usize,new_name:&str,reports:&mut Reports)->bool{
    if new_name.trim().is_empty(){reports.error("empty name");return false;}
    let ty=main.ids[idx].id_type.clone();
    if let Some(other)=main.find(&ty,new_name){ if other!=idx{reports.error("name already in use");return false;} }
    main.ids[idx].name=new_name.into(); true
}
pub fn asset_edit_id_revert(main:&mut Main,idx:usize,reports:&mut Reports)->Option<usize>{ asset_reload(main,idx,reports) }
pub fn asset_edit_id_delete(main:&mut Main,idx:usize,reports:&mut Reports)->bool{
    if main.ids[idx].users>0 && !main.ids[idx].fake_user { reports.error("asset still has users"); return false; }
    main.ids.remove(idx); true
}
pub fn asset_edit_id_from_weak_reference(main:&mut Main,weak:&WeakReference,id_type:&str)->usize{ asset_link_id(main,weak,id_type) }
pub fn asset_edit_weak_reference_from_id(id:&Id,lib:Option<&UserAssetLibrary>)->Option<WeakReference>{
    if !id.is_asset && id.asset_data.is_none(){return None;}
    Some(match lib{ Some(l)=>weak_reference_for_user_library(l,id), None=>WeakReference{library_type:LibraryType::Local,library_identifier:String::new(),relative_asset_path:id.name.clone()} })
}
pub fn asset_edit_id_is_editable(id:&Id)->bool{ id.is_asset || id.asset_data.is_some() }
pub fn asset_edit_id_is_writable(id:&Id)->bool{ asset_edit_id_is_editable(id) && !id.is_linked() }
pub fn asset_edit_id_find_local(main:&Main,idx:usize)->Option<usize>{
    let src=&main.ids[idx];
    main.ids.iter().position(|i|i.id_type==src.id_type&&i.name==src.name&&!i.is_linked())
}
/// Ensure a local (unlinked) copy exists; duplicates the linked ID if needed.
pub fn asset_edit_id_ensure_local(main:&mut Main,idx:usize)->usize{
    if !main.ids[idx].is_linked(){return idx;}
    if let Some(i)=asset_edit_id_find_local(main,idx){return i;}
    let mut copy=main.ids[idx].clone(); copy.library_path=None;
    copy.name=main.unique_name(&copy.id_type.clone(),&copy.name.clone());
    main.ids.push(copy); main.ids.len()-1
}
pub type LibraryCatalog = BTreeMap<String,Vec<String>>;
#[cfg(test)] mod tests{ use super::*;
 #[test] fn save_rename_ensure_local(){ let mut m=Main::default(); m.ids.push(Id::new("OB","Chair"));
   let lib=UserAssetLibrary{name:"Mine".into(),dirpath:"/assets".into(),import_method:"LINK".into()};
   let mut r=Reports::default(); assert!(asset_edit_id_save(&mut m,0,&lib,&mut r));
   assert!(asset_edit_id_is_editable(&m.ids[0])); assert!(!asset_edit_id_is_writable(&m.ids[0]));
   let local=asset_edit_id_ensure_local(&mut m,0); assert!(!m.ids[local].is_linked());
   assert!(asset_edit_id_rename(&mut m,local,"Table",&mut r)); }
}
