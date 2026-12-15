//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_main_namemap.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA ID name storage (fixed-size name buffers); unique-name generation and validation modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_main_namemap.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 94;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::collections::{HashMap, HashSet};
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct Id(pub u64);
/// Maximum ID name length incl. type prefix space (DNA `MAX_ID_NAME` family).
pub const MAX_ID_NAME: usize=66;
#[derive(Clone,Debug,PartialEq)]
pub struct NamedId { pub id:Id, pub id_type:i16, pub name:String, pub library:Option<u64> }
/// `UniqueName_Map`: names in use per (library, ID type).
#[derive(Clone,Debug,Default)]
pub struct UniqueNameMap { pub blocks:Vec<NamedId> }
impl UniqueNameMap {
    pub fn clear(&mut self){ self.blocks.clear(); }
    pub fn contain_name(&self,library:Option<u64>,id_type:i16,name:&str)->bool{
        self.blocks.iter().any(|b|b.library==library&&b.id_type==id_type&&b.name==name) }
    pub fn global_contain_name(&self,id_type:i16,name:&str)->bool{
        self.blocks.iter().any(|b|b.id_type==id_type&&b.name==name) }
    /// `..._get_unique_name`: append `.001`, `.002`, ... until free,
    /// truncating the base so the result fits `MAX_ID_NAME`.
    pub fn get_unique_name(&self,library:Option<u64>,id_type:i16,desired:&str)->String{
        if !self.contain_name(library,id_type,desired){ return truncate(desired,MAX_ID_NAME); }
        for n in 1..1000{ let suffix=format!(".{n:03}");
            let cand=format!("{}{}",truncate(desired,MAX_ID_NAME-suffix.len()),suffix);
            if !self.contain_name(library,id_type,&cand){ return cand; } }
        truncate(desired,MAX_ID_NAME) }
    pub fn global_get_unique_name(&self,id_type:i16,desired:&str)->String{
        // Global scope ignores library, so check against all blocks.
        if !self.global_contain_name(id_type,desired){ return truncate(desired,MAX_ID_NAME); }
        for n in 1..1000{ let suffix=format!(".{n:03}");
            let cand=format!("{}{}",truncate(desired,MAX_ID_NAME-suffix.len()),suffix);
            if !self.global_contain_name(id_type,&cand){ return cand; } }
        truncate(desired,MAX_ID_NAME) }
    pub fn remove_id(&mut self,id:Id){ self.blocks.retain(|b|b.id!=id); }
    /// `BKE_main_namemap_validate`: no duplicate (library,type,name).
    pub fn validate(&self)->bool{ let mut seen=HashSet::new();
        self.blocks.iter().all(|b|seen.insert((b.library,b.id_type,b.name.clone()))) }
    /// Rename later duplicates to unique names; true if already valid.
    pub fn validate_and_fix(&mut self)->bool{ if self.validate(){ return true; }
        let mut seen:HashMap<(Option<u64>,i16),HashSet<String>>=HashMap::new();
        for i in 0..self.blocks.len(){ let b=self.blocks[i].clone();
            let names=seen.entry((b.library,b.id_type)).or_default();
            if names.contains(&b.name){
                let mut probe=UniqueNameMap{ blocks:self.blocks[..i].to_vec() };
                probe.blocks.retain(|x|x.library==b.library&&x.id_type==b.id_type);
                let new_name=probe.get_unique_name(b.library,b.id_type,&b.name);
                self.blocks[i].name=new_name.clone(); names.insert(new_name);
            } else { names.insert(b.name); } }
        false }
}
fn truncate(s:&str,max:usize)->String{ s.chars().take(max).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn unique_names(){ let mut m=UniqueNameMap::default();
        m.blocks.push(NamedId{ id:Id(1),id_type:1,name:"Cube".into(),library:None });
        assert_eq!(m.get_unique_name(None,1,"Cube"),"Cube.001");
        assert_eq!(m.get_unique_name(Some(9),1,"Cube"),"Cube");
        m.blocks.push(NamedId{ id:Id(2),id_type:1,name:"Cube".into(),library:None });
        assert!(!m.validate()); assert!(!m.validate_and_fix()); assert!(m.validate());
        assert_eq!(m.blocks[1].name,"Cube.001"); } }
