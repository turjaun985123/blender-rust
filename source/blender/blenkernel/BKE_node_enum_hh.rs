//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_enum.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_enum.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct NodeSocketValueMenuRuntimeFlag(pub u32);
impl NodeSocketValueMenuRuntimeFlag { pub const ITEMS_CONFLICT:Self=Self(1<<0);
    pub fn has_conflict(self)->bool{ self.0&1!=0 } }
/// `RuntimeNodeEnumItem`: one runtime menu item.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct RuntimeNodeEnumItem { pub name:String, pub description:String,
    pub identifier:i32, pub icon:i32 }
/// `RuntimeNodeEnumItems`: shared item list with lookup by identifier.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct RuntimeNodeEnumItems { pub items:Vec<RuntimeNodeEnumItem>,
    pub flag:NodeSocketValueMenuRuntimeFlag }
impl RuntimeNodeEnumItems {
    pub fn new(items:Vec<RuntimeNodeEnumItem>)->Self{ Self{ items, flag:Default::default() } }
    pub fn find_item_by_identifier(&self,identifier:i32)->Option<&RuntimeNodeEnumItem>{
        self.items.iter().find(|i|i.identifier==identifier) }
    pub fn find_item_by_name(&self,name:&str)->Option<&RuntimeNodeEnumItem>{
        self.items.iter().find(|i|i.name==name) }
    pub fn len(&self)->usize{ self.items.len() }
    pub fn is_empty(&self)->bool{ self.items.is_empty() }
    /// Conflicting identifiers mark the menu as conflicted.
    pub fn validate(&mut self)->bool{ let mut seen=std::collections::HashSet::new();
        let ok=self.items.iter().all(|i|seen.insert(i.identifier));
        if !ok{ self.flag.0|=NodeSocketValueMenuRuntimeFlag::ITEMS_CONFLICT.0; }
        ok }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn enum_items(){ let mut items=RuntimeNodeEnumItems::new(vec![
        RuntimeNodeEnumItem{ name:"A".into(),description:String::new(),identifier:1,icon:0 },
        RuntimeNodeEnumItem{ name:"B".into(),description:String::new(),identifier:2,icon:0 }]);
        assert_eq!(items.find_item_by_identifier(2).unwrap().name,"B");
        assert!(items.validate()); assert!(!items.flag.has_conflict()); } }
