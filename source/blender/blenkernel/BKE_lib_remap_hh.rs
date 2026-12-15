//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_lib_remap.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA ID/Main traversal, user-count and editor callbacks in the .cc bodies; modelled on ID handles and reference slots.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_lib_remap.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 355;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::collections::{HashMap, HashSet};
/// Opaque data-block handle (upstream `ID *`).
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct Id(pub u64);
#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i32)]
pub enum IdRemapType { Remap=0, Cleanup=1 }
pub const ID_REMAP_TYPE_REMAP: IdRemapType = IdRemapType::Remap;
pub const ID_REMAP_TYPE_CLEANUP: IdRemapType = IdRemapType::Cleanup;
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum IdRemapperApplyResult { SourceUnavailable, SourceNotMappable, SourceRemapped, SourceUnassigned }
impl IdRemapperApplyResult {
    pub fn result_to_string(self)->&'static str { match self {
        Self::SourceUnavailable=>"SOURCE_UNAVAILABLE", Self::SourceNotMappable=>"SOURCE_NOT_MAPPABLE",
        Self::SourceRemapped=>"SOURCE_REMAPPED", Self::SourceUnassigned=>"SOURCE_UNASSIGNED" } }
}
/// Bit flags mirroring `IDRemapperApplyOptions`.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct IdRemapperApplyOptions(pub u32);
impl IdRemapperApplyOptions {
    pub const UPDATE_REFCOUNT: Self = Self(1<<0);
    pub const ENSURE_REAL: Self = Self(1<<1);
    pub const UNMAP_WHEN_REMAPPING_TO_SELF: Self = Self(1<<2);
    pub fn contains(self, o:Self)->bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for IdRemapperApplyOptions { type Output=Self;
    fn bitor(self,r:Self)->Self { Self(self.0|r.0) } }
/// `bke::id::IDRemapper`: old -> new (None = unassign) mappings.
#[derive(Clone,Debug,Default)]
pub struct IdRemapper { mappings: HashMap<Id,Option<Id>>, never_null_users: HashSet<Id>,
    pub source_types: u64, pub allow_idtype_mismatch: bool }
impl IdRemapper {
    pub fn new()->Self { Self::default() }
    pub fn clear(&mut self){ self.mappings.clear(); self.never_null_users.clear(); self.source_types=0; }
    pub fn is_empty(&self)->bool { self.mappings.is_empty() }
    pub fn len(&self)->usize { self.mappings.len() }
    /// First mapping for `old_id` wins (upstream `add`).
    pub fn add(&mut self, old_id:Id, new_id:Option<Id>){ self.mappings.entry(old_id).or_insert(new_id); }
    pub fn add_overwrite(&mut self, old_id:Id, new_id:Option<Id>){ self.mappings.insert(old_id,new_id); }
    pub fn never_null_users_add(&mut self, id:Id){ self.never_null_users.insert(id); }
    pub fn never_null_users(&self)->&HashSet<Id>{ &self.never_null_users }
    pub fn get(&self, old_id:Id)->Option<Option<Id>>{ self.mappings.get(&old_id).copied() }
    pub fn iter(&self)->impl Iterator<Item=(Id,Option<Id>)>+'_ { self.mappings.iter().map(|(k,v)|(*k,*v)) }
    /// Apply to one reference slot; returns what happened. A slot whose
    /// owner is in `never_null_users` is left untouched instead of nulled.
    pub fn apply(&self, slot:&mut Option<Id>, owner:Option<Id>, opts:IdRemapperApplyOptions)
        -> IdRemapperApplyResult {
        let Some(old)=*slot else { return IdRemapperApplyResult::SourceNotMappable };
        let Some(&new)=self.mappings.get(&old) else { return IdRemapperApplyResult::SourceUnavailable };
        if new==Some(old) && !opts.contains(IdRemapperApplyOptions::UNMAP_WHEN_REMAPPING_TO_SELF) {
            return IdRemapperApplyResult::SourceUnavailable;
        }
        if new.is_none() && owner.is_some_and(|o| self.never_null_users.contains(&o)) {
            return IdRemapperApplyResult::SourceUnavailable;
        }
        *slot=new;
        if new.is_some() { IdRemapperApplyResult::SourceRemapped } else { IdRemapperApplyResult::SourceUnassigned }
    }
    pub fn print(&self)->String { let mut v:Vec<_>=self.iter().collect(); v.sort_by_key(|(k,_)|k.0);
        v.iter().map(|(k,val)|format!("{:?} -> {:?}",k,val)).collect::<Vec<_>>().join("\n") }
}
/// Remap every slot equal to `old_id` (locked/unlocked differ only in
/// upstream locking, irrelevant to the slot model).
pub fn bke_libblock_remap(slots:&mut [Option<Id>], old_id:Id, new_id:Option<Id>)->usize {
    let mut n=0; for s in slots { if *s==Some(old_id){ *s=new_id; n+=1; } } n }
pub fn bke_libblock_remap_locked(slots:&mut [Option<Id>], old_id:Id, new_id:Option<Id>)->usize {
    bke_libblock_remap(slots,old_id,new_id) }
pub fn bke_libblock_unlink(slots:&mut [Option<Id>], id:Id)->usize { bke_libblock_remap(slots,id,None) }
pub fn bke_libblock_relink_ex(slot:&mut Option<Id>, old_id:Id, new_id:Option<Id>)->bool {
    if *slot==Some(old_id){ *slot=new_id; true } else { false } }
pub type LibraryFreeNotifierReferenceCb = fn(u64);
pub type LibraryRemapEditorIdReferenceCb = fn(&IdRemapper);
#[cfg(test)] mod tests { use super::*;
    #[test] fn remap_apply(){ let mut m=IdRemapper::new(); m.add(Id(1),Some(Id(2))); m.add(Id(1),Some(Id(3)));
        m.add_overwrite(Id(4),None); m.never_null_users_add(Id(9));
        let mut s=Some(Id(1)); assert_eq!(m.apply(&mut s,None,Default::default()),IdRemapperApplyResult::SourceRemapped);
        assert_eq!(s,Some(Id(2)));
        let mut s=Some(Id(4)); assert_eq!(m.apply(&mut s,Some(Id(9)),Default::default()),IdRemapperApplyResult::SourceUnavailable);
        assert_eq!(s,Some(Id(4)));
        let mut slots=[Some(Id(1)),None,Some(Id(1))]; assert_eq!(bke_libblock_remap(&mut slots,Id(1),None),2); } }
