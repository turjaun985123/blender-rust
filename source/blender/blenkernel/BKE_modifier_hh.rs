//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_modifier.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA ModifierData subtypes, depsgraph integration and evaluation; type registry and stack logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_modifier.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 665;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
pub const MODIFIER_TYPE_PANEL_PREFIX: &str="MOD_PT_";
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum ModifierTypeType { None, OnlyDeform, Constructive, Nonconstructive,
    DeformOrConstruct, NonGeometrical }
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct ModifierTypeFlag(pub u32);
impl ModifierTypeFlag {
    pub const ACCEPTS_MESH:Self=Self(1<<0); pub const ACCEPTS_CVS:Self=Self(1<<1);
    pub const SUPPORTS_MAPPING:Self=Self(1<<2); pub const SUPPORTS_EDITMODE:Self=Self(1<<3);
    pub const ENABLE_IN_EDITMODE:Self=Self(1<<4); pub const REQUIRES_ORIGINAL_DATA:Self=Self(1<<5);
    pub const USES_POINT_CACHE:Self=Self(1<<6); pub const SINGLE:Self=Self(1<<7);
    pub const NO_USER_ADD:Self=Self(1<<8); pub const ACCEPTS_VERTEX_COS_ONLY:Self=Self(1<<9);
    pub const ACCEPTS_BMESH:Self=Self(1<<10); pub const ACCEPTS_GREASE_PENCIL:Self=Self(1<<11);
    pub fn contains(self,o:Self)->bool{ self.0&o.0==o.0 } }
impl std::ops::BitOr for ModifierTypeFlag{ type Output=Self;
    fn bitor(self,r:Self)->Self{ Self(self.0|r.0) } }
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct ModifierApplyFlag(pub u32);
impl ModifierApplyFlag {
    pub const RENDER:Self=Self(1<<0); pub const USECACHE:Self=Self(1<<1);
    pub const ORCO:Self=Self(1<<2); pub const IGNORE_SIMPLIFY:Self=Self(1<<3);
    pub const TO_ORIGINAL:Self=Self(1<<4);
    pub fn contains(self,o:Self)->bool{ self.0&o.0==o.0 } }
#[derive(Clone,Debug,PartialEq)]
pub struct ModifierTypeInfo { pub idname:String, pub name:String, pub struct_name:String,
    pub struct_size:i32, pub type_:ModifierTypeType, pub flags:ModifierTypeFlag, pub icon:i32 }
impl ModifierTypeInfo {
    pub fn panel_id(&self)->String{ format!("{MODIFIER_TYPE_PANEL_PREFIX}{}",self.idname) }
    pub fn supports_mapping(&self)->bool{ self.flags.contains(ModifierTypeFlag::SUPPORTS_MAPPING) }
    pub fn is_non_geometrical(&self)->bool{ self.type_==ModifierTypeType::NonGeometrical }
    pub fn is_same_topology(&self)->bool{ matches!(self.type_,
        ModifierTypeType::OnlyDeform|ModifierTypeType::Nonconstructive) }
}
#[derive(Clone,Debug,PartialEq)]
pub struct ModifierData { pub name:String, pub type_idname:String, pub persistent_uid:u64,
    pub mode:u32, pub error:Option<String>, pub depends_on_time:bool }
pub const MODIFIER_MODE_REALTIME: u32=1<<0;
pub const MODIFIER_MODE_RENDER: u32=1<<1;
pub const MODIFIER_MODE_EDITMODE: u32=1<<2;
pub const MODIFIER_MODE_ON_CAGE: u32=1<<3;
impl ModifierData {
    pub fn is_enabled(&self,apply:ModifierApplyFlag)->bool{
        if apply.contains(ModifierApplyFlag::RENDER){ self.mode&MODIFIER_MODE_RENDER!=0 }
        else { self.mode&MODIFIER_MODE_REALTIME!=0 } }
    pub fn could_be_cage(&self,info:&ModifierTypeInfo)->bool{ info.supports_mapping() }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ModifierStack { pub modifiers:Vec<ModifierData> }
impl ModifierStack {
    pub fn find_by_type(&self,type_idname:&str)->Option<&ModifierData>{
        self.modifiers.iter().find(|m|m.type_idname==type_idname) }
    pub fn find_by_name(&self,name:&str)->Option<&ModifierData>{
        self.modifiers.iter().find(|m|m.name==name) }
    pub fn find_by_persistent_uid(&self,uid:u64)->Option<&ModifierData>{
        self.modifiers.iter().find(|m|m.persistent_uid==uid) }
    pub fn unique_name(&self,desired:&str)->String{
        if self.find_by_name(desired).is_none(){ return desired.to_string(); }
        for n in 1..1000{ let c=format!("{desired}.{n:03}");
            if self.find_by_name(&c).is_none(){ return c; } }
        desired.to_string() }
    pub fn new_modifier(&mut self,type_idname:&str,display_name:&str)->&mut ModifierData{
        let name=self.unique_name(display_name);
        let uid=self.modifiers.iter().map(|m|m.persistent_uid).max().unwrap_or(0)+1;
        self.modifiers.push(ModifierData{ name, type_idname:type_idname.to_string(),
            persistent_uid:uid, mode:MODIFIER_MODE_REALTIME|MODIFIER_MODE_RENDER,
            error:None, depends_on_time:false });
        self.modifiers.last_mut().unwrap() }
    pub fn remove_from_list(&mut self,name:&str)->bool{
        let n=self.modifiers.len(); self.modifiers.retain(|m|m.name!=name);
        self.modifiers.len()!=n }
    pub fn clear_errors(&mut self){ for m in &mut self.modifiers{ m.error=None; } }
    pub fn persistent_uids_are_valid(&self)->bool{
        let mut seen=std::collections::HashSet::new();
        self.modifiers.iter().all(|m|m.persistent_uid!=0&&seen.insert(m.persistent_uid)) }
    pub fn persistent_uid_init(&mut self){
        let mut next=self.modifiers.iter().map(|m|m.persistent_uid).max().unwrap_or(0)+1;
        let mut seen=std::collections::HashSet::new();
        for m in &mut self.modifiers{
            if m.persistent_uid==0||!seen.insert(m.persistent_uid){
                m.persistent_uid=next; seen.insert(next); next+=1; } } }
    pub fn uses_type(&self,type_idname:&str)->bool{ self.find_by_type(type_idname).is_some() }
    pub fn is_deformed_by(&self,type_idname:&str)->bool{ self.uses_type(type_idname) }
    pub fn depends_on_time(&self)->bool{ self.modifiers.iter().any(|m|m.depends_on_time) }
    pub fn add_at_end_if_possible(&mut self,modifier:ModifierData)->bool{
        if self.find_by_name(&modifier.name).is_some(){ return false; }
        self.modifiers.push(modifier); true }
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ModifierEvalContext { pub object_id:u64, pub flag:ModifierApplyFlag }
#[cfg(test)] mod tests { use super::*;
    #[test] fn stack(){ let mut s=ModifierStack::default();
        s.new_modifier("SUBSURF","Subdivision"); s.new_modifier("SUBSURF","Subdivision");
        assert_eq!(s.modifiers[1].name,"Subdivision.001");
        assert!(s.persistent_uids_are_valid()); assert!(s.uses_type("SUBSURF"));
        assert!(s.remove_from_list("Subdivision")); assert_eq!(s.modifiers.len(),1);
        let info=ModifierTypeInfo{ idname:"SUBSURF".into(),name:"Subdivision".into(),
            struct_name:"SubsurfModifierData".into(),struct_size:0,
            type_:ModifierTypeType::Constructive,
            flags:ModifierTypeFlag::ACCEPTS_MESH|ModifierTypeFlag::SUPPORTS_MAPPING,icon:0 };
        assert_eq!(info.panel_id(),"MOD_PT_SUBSURF"); assert!(info.supports_mapping()); } }
