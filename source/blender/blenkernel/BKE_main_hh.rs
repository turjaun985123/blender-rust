//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_main.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA listbases per ID type, relations graph storage and thumbnail image conversion; Main state, version checks, iteration and merge accounting modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_main.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 987;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::collections::HashMap;
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct Id(pub u64);
pub const BLEN_THUMB_SIZE: i32=128;
pub fn blen_thumb_memsize(w:i32,h:i32)->usize{ (w.max(0)*h.max(0)*4) as usize }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct BlendThumbnail { pub width:i32, pub height:i32, pub rect:Vec<u8> }
impl BlendThumbnail { pub fn is_valid(&self)->bool{
    self.rect.len()==blen_thumb_memsize(self.width,self.height) && self.width>0 } }
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct MainIdRelationsEntryTags(pub u32);
impl MainIdRelationsEntryTags {
    pub const DOIT:Self=Self(1<<0); pub const PROCESSED_TO:Self=Self(1<<1);
    pub const PROCESSED_FROM:Self=Self(1<<2); pub const INPROGRESS_TO:Self=Self(1<<3);
    pub const INPROGRESS_FROM:Self=Self(1<<4);
    pub fn contains(self,o:Self)->bool{ self.0&o.0==o.0 } }
#[derive(Clone,Debug,Default)]
pub struct MainIdRelationsEntry { pub from_ids:Vec<Id>, pub to_ids:Vec<Id>,
    pub session_uid:u32, pub tags:MainIdRelationsEntryTags }
#[derive(Clone,Debug,Default)]
pub struct MainColorspace { pub scene_linear_name:String,
    pub is_missing_opencolorio_config:bool, pub is_failed_opencolorio_config:bool }
impl MainColorspace { pub fn zero(&mut self){ *self=Self::default(); } }
/// One data-block in the modelled Main.
#[derive(Clone,Debug,PartialEq)]
pub struct IdBlock { pub id:Id, pub id_type:i16, pub name:String, pub library:Option<u64>,
    pub users:i32, pub session_uid:u32 }
/// `Main`: file state plus data-blocks grouped by type (listbases).
#[derive(Clone,Debug,Default)]
pub struct Main { pub filepath:String, pub versionfile:i16, pub subversionfile:i16,
    pub minversionfile:i16, pub minsubversionfile:i16,
    pub has_forward_compatibility_issues:bool, pub is_asset_edit_file:bool,
    pub build_commit_timestamp:u64, pub build_hash:String, pub recovered:bool,
    pub is_locked_for_linking:bool, pub is_read_invalid:bool, pub is_global_main:bool,
    pub need_preview_render_restart:bool, pub is_updating_node_trees:bool,
    pub blen_thumb:Option<BlendThumbnail>, pub curlib:Option<u64>,
    pub colorspace:MainColorspace, pub is_part_of_project:bool,
    pub blocks:Vec<IdBlock>, lock_count:u32 }
impl Main {
    pub fn new()->Self{ Self{ is_part_of_project:true, ..Default::default() } }
    pub fn clear(&mut self){ self.blocks.clear(); self.blen_thumb=None; self.curlib=None; }
    pub fn is_empty(&self)->bool{ self.blocks.is_empty() }
    pub fn has_issues(&self)->bool{ self.is_read_invalid||self.has_forward_compatibility_issues }
    pub fn needs_overwrite_confirm(&self)->bool{ self.has_forward_compatibility_issues }
    pub fn lock(&mut self){ self.lock_count+=1; self.is_locked_for_linking=true; }
    pub fn unlock(&mut self){ self.lock_count=self.lock_count.saturating_sub(1);
        self.is_locked_for_linking=self.lock_count>0; }
    /// `MAIN_VERSION_FILE_ATLEAST` and friends.
    pub fn version_file_atleast(&self,version:i16,subversion:i16)->bool{
        (self.versionfile,self.subversionfile)>=(version,subversion) }
    pub fn version_file_older(&self,version:i16,subversion:i16)->bool{
        !self.version_file_atleast(version,subversion) }
    pub fn lists_get(&self,id_type:i16)->Vec<&IdBlock>{
        self.blocks.iter().filter(|b|b.id_type==id_type).collect() }
    /// All IDs, optionally with ID types in reverse order
    /// (`MainAllIDsIterator` / FOREACH_MAIN_ID).
    pub fn all_ids(&self,reverse_id_type_order:bool)->Vec<&IdBlock>{
        let mut types:Vec<i16>=self.blocks.iter().map(|b|b.id_type).collect();
        types.sort_unstable(); types.dedup(); if reverse_id_type_order{ types.reverse(); }
        types.iter().flat_map(|t|self.lists_get(*t)).collect() }
    pub fn thumbnail_create(&mut self,width:i32,height:i32){
        self.blen_thumb=Some(BlendThumbnail{ width, height,
            rect:vec![0;blen_thumb_memsize(width,height)] }); }
    pub fn blendfile_path(&self)->&str{ &self.filepath }
    /// Relations entries keyed by ID (`BKE_main_relations_create` model).
    pub fn relations_create(&self,uses:&HashMap<Id,Vec<Id>>)->HashMap<Id,MainIdRelationsEntry>{
        let mut out:HashMap<Id,MainIdRelationsEntry>=HashMap::new();
        for b in &self.blocks{ out.entry(b.id).or_default().session_uid=b.session_uid; }
        for (from,tos) in uses{ for to in tos{
            out.entry(*from).or_default().to_ids.push(*to);
            out.entry(*to).or_default().from_ids.push(*from); } }
        out }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MainMergeReport { pub num_merged_ids:i32, pub num_unknown_ids:i32,
    pub num_remapped_ids:i32, pub num_remapped_libraries:i32 }
/// Merge `other` blocks into `main`, remapping colliding IDs
/// (`BKE_main_merge` accounting).
pub fn bke_main_merge(main:&mut Main,other:&Main)->MainMergeReport{
    let mut report=MainMergeReport::default();
    let mut next=main.blocks.iter().map(|b|b.id.0).max().unwrap_or(0)+1;
    for b in &other.blocks{ let mut nb=b.clone();
        if main.blocks.iter().any(|x|x.id==b.id){ nb.id=Id(next); next+=1; report.num_remapped_ids+=1; }
        if nb.library.is_some(){ report.num_remapped_libraries+=1; }
        main.blocks.push(nb); report.num_merged_ids+=1; }
    report }
#[cfg(test)] mod tests { use super::*;
    #[test] fn main_ops(){ let mut m=Main::new(); m.versionfile=405; m.subversionfile=1;
        assert!(m.version_file_atleast(404,0)); assert!(m.version_file_older(406,0));
        m.blocks.push(IdBlock{ id:Id(1),id_type:1,name:"A".into(),library:None,users:1,session_uid:7 });
        m.lock(); assert!(m.is_locked_for_linking); m.unlock(); assert!(!m.is_locked_for_linking);
        let other=m.clone(); let r=bke_main_merge(&mut m,&other);
        assert_eq!((r.num_merged_ids,r.num_remapped_ids),(1,1)); assert_eq!(m.all_ids(false).len(),2); } }
