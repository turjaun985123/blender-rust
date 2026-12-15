//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_main_idmap.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA ID/Library pointers; name+library, identity and session-uid lookup maps modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_main_idmap.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 68;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::collections::HashMap;
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct Id(pub u64);
#[derive(Clone,Debug,PartialEq)]
pub struct IdEntry { pub id:Id, pub id_type:i16, pub name:String,
    pub library:Option<u64>, pub session_uid:u32 }
/// `IDNameLib_Map` created by `BKE_main_idmap_create`.
#[derive(Clone,Debug,Default)]
pub struct IdNameLibMap { pub main_id:u64, pub idmap_types:i32,
    by_name_lib:HashMap<(Option<u64>,i16,String),Id>,
    by_uid:HashMap<u32,Id>, entries:HashMap<Id,IdEntry> }
impl IdNameLibMap {
    pub fn create(main_id:u64,idmap_types:i32)->Self{ Self{ main_id, idmap_types, ..Default::default() } }
    pub fn clear(&mut self){ self.by_name_lib.clear(); self.by_uid.clear(); self.entries.clear(); }
    pub fn insert_id(&mut self,entry:IdEntry){
        self.by_name_lib.insert((entry.library,entry.id_type,entry.name.clone()),entry.id);
        self.by_uid.insert(entry.session_uid,entry.id);
        self.entries.insert(entry.id,entry); }
    pub fn remove_id(&mut self,id:Id){ if let Some(e)=self.entries.remove(&id){
        self.by_name_lib.remove(&(e.library,e.id_type,e.name));
        self.by_uid.remove(&e.session_uid); } }
    pub fn main_get(&self)->u64{ self.main_id }
    pub fn lookup_name(&self,library:Option<u64>,id_type:i16,name:&str)->Option<Id>{
        self.by_name_lib.get(&(library,id_type,name.to_string())).copied() }
    pub fn lookup_id(&self,id:Id)->Option<&IdEntry>{ self.entries.get(&id) }
    pub fn lookup_uid(&self,session_uid:u32)->Option<Id>{ self.by_uid.get(&session_uid).copied() }
    pub fn len(&self)->usize{ self.entries.len() } pub fn is_empty(&self)->bool{ self.entries.is_empty() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn idmap(){ let mut m=IdNameLibMap::create(1,0);
        m.insert_id(IdEntry{ id:Id(5),id_type:1,name:"Cube".into(),library:None,session_uid:42 });
        assert_eq!(m.lookup_name(None,1,"Cube"),Some(Id(5)));
        assert_eq!(m.lookup_uid(42),Some(Id(5)));
        m.remove_id(Id(5)); assert!(m.is_empty()); } }
