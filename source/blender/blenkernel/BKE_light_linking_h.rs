//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_light_linking.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA Collection/Object storage and report plumbing; receiver/blocker membership logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_light_linking.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 173;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::collections::HashSet;
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct Id(pub u64);
#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i32)]
pub enum LightLinkingType { Receiver=0, Blocker=1 }
pub const LIGHT_LINKING_RECEIVER: LightLinkingType=LightLinkingType::Receiver;
pub const LIGHT_LINKING_BLOCKER: LightLinkingType=LightLinkingType::Blocker;
/// Link state of a collection member (include/exclude in upstream DNA).
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum CollectionLightLinkingState { Include, Exclude }
#[derive(Clone,Debug,Default)]
pub struct LightLinkingCollection { pub members:Vec<(Id,CollectionLightLinkingState)> }
impl LightLinkingCollection {
    pub fn add(&mut self,id:Id,state:CollectionLightLinkingState){
        if let Some(m)=self.members.iter_mut().find(|m|m.0==id){ m.1=state; }
        else { self.members.push((id,state)); } }
    pub fn remove(&mut self,id:Id)->bool{ let n=self.members.len();
        self.members.retain(|m|m.0!=id); self.members.len()!=n }
    pub fn state_of(&self,id:Id)->Option<CollectionLightLinkingState>{
        self.members.iter().find(|m|m.0==id).map(|m|m.1) }
    pub fn is_empty(&self)->bool{ self.members.is_empty() }
    pub fn included(&self)->HashSet<Id>{ self.members.iter()
        .filter(|m|m.1==CollectionLightLinkingState::Include).map(|m|m.0).collect() }
}
/// Per-object light linking (`Object.light_linking`): optional receiver
/// and blocker collections.
#[derive(Clone,Debug,Default)]
pub struct ObjectLightLinking { pub receiver:Option<LightLinkingCollection>,
    pub blocker:Option<LightLinkingCollection> }
impl ObjectLightLinking {
    fn slot(&mut self,t:LightLinkingType)->&mut Option<LightLinkingCollection>{
        match t{ LightLinkingType::Receiver=>&mut self.receiver, LightLinkingType::Blocker=>&mut self.blocker } }
    fn slot_ref(&self,t:LightLinkingType)->&Option<LightLinkingCollection>{
        match t{ LightLinkingType::Receiver=>&self.receiver, LightLinkingType::Blocker=>&self.blocker } }
    /// `BKE_light_linking_ensure`
    pub fn ensure(&mut self){ if self.receiver.is_none(){ self.receiver=Some(Default::default()); }
        if self.blocker.is_none(){ self.blocker=Some(Default::default()); } }
    /// `BKE_light_linking_delete`
    pub fn delete(&mut self){ self.receiver=None; self.blocker=None; }
    /// `BKE_light_linking_free_if_empty`
    pub fn free_if_empty(&mut self){ for t in [LightLinkingType::Receiver,LightLinkingType::Blocker]{
        if self.slot_ref(t).as_ref().is_some_and(|c|c.is_empty()){ *self.slot(t)=None; } } }
    pub fn collection_get(&self,t:LightLinkingType)->Option<&LightLinkingCollection>{ self.slot_ref(t).as_ref() }
    /// `BKE_light_linking_collection_new` + assign.
    pub fn collection_new(&mut self,t:LightLinkingType)->&mut LightLinkingCollection{
        *self.slot(t)=Some(Default::default()); self.slot(t).as_mut().unwrap() }
    pub fn collection_assign(&mut self,t:LightLinkingType,c:LightLinkingCollection){ *self.slot(t)=Some(c); }
    /// Assign a collection holding only `id` (`..._assign_only`).
    pub fn collection_assign_only(&mut self,t:LightLinkingType,id:Id){
        let mut c=LightLinkingCollection::default();
        c.add(id,CollectionLightLinkingState::Include); self.collection_assign(t,c); }
    pub fn add_receiver(&mut self,id:Id,state:CollectionLightLinkingState){
        self.ensure(); self.receiver.as_mut().unwrap().add(id,state); }
    /// `BKE_light_linking_unlink_id_from_collection`
    pub fn unlink_id(&mut self,t:LightLinkingType,id:Id)->bool{
        self.slot(t).as_mut().is_some_and(|c|c.remove(id)) }
    pub fn copy_from(&mut self,src:&ObjectLightLinking){ *self=src.clone(); }
}
/// Receivers selected for an emitter: included minus excluded.
pub fn select_receivers(linking:&ObjectLightLinking)->HashSet<Id>{
    linking.receiver.as_ref().map(|c|c.included()).unwrap_or_default() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn linking(){ let mut o=ObjectLightLinking::default(); o.ensure();
        o.add_receiver(Id(1),CollectionLightLinkingState::Include);
        o.add_receiver(Id(2),CollectionLightLinkingState::Exclude);
        assert_eq!(select_receivers(&o),HashSet::from([Id(1)]));
        assert!(o.unlink_id(LightLinkingType::Receiver,Id(1)));
        o.free_if_empty(); assert!(o.blocker.is_none()); assert!(o.receiver.is_some()); } }
