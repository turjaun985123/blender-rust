// Rust port of upstream Blender file `source/blender/blenkernel/BKE_library.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Omission: linked-library file IO, hierarchy rebuild and packing bodies; runtime state and path/tag logic modelled.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_library.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 154;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::collections::{HashMap, HashSet};
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct Id(pub u64);
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug,Default)] pub struct LibraryId(pub u64);
/// `eLibrary_Tag` bit flags.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct LibraryTag(pub u16);
impl LibraryTag {
    pub const RESYNC_REQUIRED: Self=Self(1<<0); pub const ASSET_EDITABLE: Self=Self(1<<1);
    pub const ASSET_FILE_WRITABLE: Self=Self(1<<2); pub const IS_ASSET_EDIT_FILE: Self=Self(1<<3);
    pub fn contains(self,o:Self)->bool{ self.0&o.0==o.0 }
    pub fn insert(&mut self,o:Self){ self.0|=o.0; } pub fn remove(&mut self,o:Self){ self.0&=!o.0; }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MainColorspace { pub scene_linear_name:String, pub is_missing_opencolorio_config:bool,
    pub is_failed_opencolorio_config:bool }
/// `LibraryRuntime` (name map / file data become owned collections).
#[derive(Clone,Debug,Default)]
pub struct LibraryRuntime { pub name_map: HashMap<(i16,String),Id>, pub has_filedata:bool,
    pub is_filedata_owner:bool, pub filepath_abs:String, pub parent:Option<LibraryId>,
    pub archived_libraries:Vec<LibraryId>, pub tag:LibraryTag, pub temp_index:i32,
    pub versionfile:i16, pub subversionfile:i16, pub colorspace:MainColorspace,
    pub unused_ids_on_undo:HashSet<Id> }
impl LibraryRuntime {
    pub fn is_editable(&self)->bool{ self.tag.contains(LibraryTag::ASSET_EDITABLE) }
    pub fn needs_resync(&self)->bool{ self.tag.contains(LibraryTag::RESYNC_REQUIRED) }
}
#[derive(Clone,Debug,Default)]
pub struct Library { pub id:LibraryId, pub filepath:String, pub runtime:LibraryRuntime }
/// `BKE_library_filepath_set`: store path and its absolute form.
pub fn bke_library_filepath_set(lib:&mut Library, filepath:&str, base_dir:&str){
    lib.filepath=filepath.to_string();
    lib.runtime.filepath_abs=if filepath.starts_with('/') || filepath.is_empty() {
        filepath.to_string() } else { format!("{}/{}",base_dir.trim_end_matches('/'),filepath) };
}
/// `library::search_filepath_abs`.
pub fn search_filepath_abs<'a>(libraries:&'a [Library], filepath_abs:&str)->Option<&'a Library>{
    libraries.iter().find(|l| l.runtime.filepath_abs==filepath_abs) }
/// IDs reachable from `root_id` through `uses` edges (`pack_linked_id_hierarchy` set).
pub fn pack_linked_id_hierarchy(root_id:Id, uses:&HashMap<Id,Vec<Id>>)->HashSet<Id>{
    let mut seen=HashSet::new(); let mut stack=vec![root_id];
    while let Some(id)=stack.pop(){ if seen.insert(id){ if let Some(v)=uses.get(&id){ stack.extend(v.iter().copied()); } } }
    seen }
/// Drop archived libraries whose parent archive no longer exists
/// (`main_cleanup_parent_archives` over the modelled list).
pub fn main_cleanup_parent_archives(libraries:&mut Vec<Library>){
    let ids:HashSet<LibraryId>=libraries.iter().map(|l|l.id).collect();
    for l in libraries.iter_mut(){ if let Some(p)=l.runtime.parent{ if !ids.contains(&p){ l.runtime.parent=None; } }
        l.runtime.archived_libraries.retain(|a| ids.contains(a)); }
}
/// Recompute parent links from filepath containment (`BKE_library_main_rebuild_hierarchy`):
/// a library whose absolute path lives under another's directory is its child.
pub fn bke_library_main_rebuild_hierarchy(libraries:&mut [Library]){
    let paths:Vec<(LibraryId,String)>=libraries.iter().map(|l|(l.id,l.runtime.filepath_abs.clone())).collect();
    for l in libraries.iter_mut(){ l.runtime.archived_libraries.clear(); }
    for i in 0..libraries.len(){ let mut best:Option<(LibraryId,usize)>=None;
        for (id,p) in &paths{ if *id!=libraries[i].id && !p.is_empty() {
            let dir=p.rsplit_once('/').map(|(d,_)|d).unwrap_or("");
            if !dir.is_empty() && libraries[i].runtime.filepath_abs.starts_with(dir)
                && best.is_none_or(|(_,n)| dir.len()>n){ best=Some((*id,dir.len())); } } }
        libraries[i].runtime.parent=best.map(|(id,_)|id); }
    let links:Vec<(LibraryId,LibraryId)>=libraries.iter().filter_map(|l|l.runtime.parent.map(|p|(p,l.id))).collect();
    for (p,c) in links{ if let Some(l)=libraries.iter_mut().find(|l|l.id==p){ l.runtime.archived_libraries.push(c); } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn paths_and_hierarchy(){ let mut a=Library{id:LibraryId(1),..Default::default()};
        bke_library_filepath_set(&mut a,"lib/a.blend","/home/u");
        assert_eq!(a.runtime.filepath_abs,"/home/u/lib/a.blend");
        let mut b=Library{id:LibraryId(2),..Default::default()};
        bke_library_filepath_set(&mut b,"lib/sub/b.blend","/home/u");
        let mut libs=vec![a,b]; bke_library_main_rebuild_hierarchy(&mut libs);
        assert_eq!(libs[1].runtime.parent,Some(LibraryId(1)));
        assert!(search_filepath_abs(&libs,"/home/u/lib/a.blend").is_some()); } }
