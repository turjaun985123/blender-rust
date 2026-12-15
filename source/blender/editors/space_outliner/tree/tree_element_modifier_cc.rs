//! Outliner tree element(s): TreeElementModifierBase, TreeElementModifier.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_modifier.cc";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";

/// Icon identifier stand-in (upstream `BIFIconID` name).
pub type IconId = &'static str;
/// Identity of the owning data-block, by its two-character-prefixed ID name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OwnerId(pub String);
impl OwnerId {
    /// Display name: ID names carry a two-character type prefix.
    pub fn display_name(&self) -> &str { self.0.get(2..).unwrap_or(&self.0) }
    pub fn id_code(&self) -> &str { self.0.get(..2).unwrap_or("") }
}
/// Child element produced by expansion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChildElement { pub kind: &'static str, pub name: String, pub index: Option<i32>, pub owner: Option<OwnerId> }
impl ChildElement {
    pub fn new(kind: &'static str, name: impl Into<String>) -> Self { Self{kind,name:name.into(),index:None,owner:None} }
    pub fn indexed(mut self, index: i32) -> Self { self.index=Some(index); self }
    pub fn owned_by(mut self, owner: OwnerId) -> Self { self.owner=Some(owner); self }
}

/// Outliner tree element `TreeElementModifierBase` (element type `TSE_MODIFIER_BASE`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementModifierBase {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementModifierBase {
    pub const ELEMENT_TYPE: i32 = 9; // TSE_MODIFIER_BASE
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_MODIFIER_BASE";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// Owner is the object ID.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_MODIFIER_DATA") }
    }
    pub fn with_index(mut self, index: i32) -> Self { self.index = Some(index); self }
    pub fn with_direct_data(mut self, data: impl Into<String>) -> Self { self.direct_data = Some(data.into()); self }
    pub fn get_icon(&self) -> Option<IconId> { self.icon }
    pub fn set_icon(&mut self, icon: Option<IconId>) { self.icon = icon; }
    pub fn owner_id(&self) -> Option<&OwnerId> { self.owner.as_ref() }
    /// Persistent identity: owner when present, otherwise the element name/index pair.
    pub fn persistent_key(&self) -> String {
        match &self.owner { Some(o) => format!("{}:{}", Self::ELEMENT_TYPE_NAME, o.0),
            None => format!("{}:{}:{:?}", Self::ELEMENT_TYPE_NAME, self.name, self.index) }
    }
}

/// Outliner tree element `TreeElementModifier` (element type `TSE_MODIFIER`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementModifier {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementModifier {
    pub const ELEMENT_TYPE: i32 = 10; // TSE_MODIFIER
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_MODIFIER";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// Owner is the object ID (modifier does not change identity).
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: None }
    }
    pub fn with_index(mut self, index: i32) -> Self { self.index = Some(index); self }
    pub fn with_direct_data(mut self, data: impl Into<String>) -> Self { self.direct_data = Some(data.into()); self }
    pub fn get_icon(&self) -> Option<IconId> { self.icon }
    pub fn set_icon(&mut self, icon: Option<IconId>) { self.icon = icon; }
    pub fn owner_id(&self) -> Option<&OwnerId> { self.owner.as_ref() }
    /// Persistent identity: owner when present, otherwise the element name/index pair.
    pub fn persistent_key(&self) -> String {
        match &self.owner { Some(o) => format!("{}:{}", Self::ELEMENT_TYPE_NAME, o.0),
            None => format!("{}:{}:{:?}", Self::ELEMENT_TYPE_NAME, self.name, self.index) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierReference { LinkedObject, ParticleSystem, LinkedNodeTree, Other }
/// One pointer property of a modifier (stand-in for an RNA pointer property).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModifierPointer { pub reference: ModifierReference, pub target_name: Option<String> }
pub fn make_modifier_base(object_id_name: &str) -> TreeElementModifierBase {
    TreeElementModifierBase::new("Modifiers", Some(OwnerId(object_id_name.into())))
}
pub fn make_modifier(object_id_name: &str, modifier_name: &str) -> TreeElementModifier {
    TreeElementModifier::new(modifier_name, Some(OwnerId(object_id_name.into()))).with_direct_data(modifier_name)
}
/// Expansion of the base: one child per modifier, indexed in stack order.
pub fn expand_base(modifier_names: &[&str]) -> Vec<ChildElement> {
    modifier_names.iter().enumerate().map(|(i,n)| ChildElement::new("TreeElementModifier", *n).indexed(i as i32)).collect()
}
/// Expansion of a modifier: only non-null object / particle-system / node-tree
/// pointer properties become children; other pointer types are skipped.
pub fn expand_modifier(pointers: &[ModifierPointer]) -> Vec<ChildElement> {
    pointers.iter().filter_map(|p| {
        let target = p.target_name.as_ref()?;
        let kind = match p.reference {
            ModifierReference::LinkedObject => "TreeElementLinkedObject",
            ModifierReference::ParticleSystem => "TreeElementParticleSystem",
            ModifierReference::LinkedNodeTree => "TreeElementLinkedNodeTree",
            ModifierReference::Other => return None,
        };
        Some(ChildElement::new(kind, target.clone()))
    }).collect()
}
/// Icon from the modifier type info, falling back to a dot for unknown types.
pub fn modifier_icon(type_icon: Option<IconId>) -> IconId { type_icon.unwrap_or("ICON_DOT") }

#[cfg(test)] mod tests { use super::*;
 #[test] fn expand_skips_null_and_other(){ let ps=vec![
   ModifierPointer{reference:ModifierReference::LinkedObject,target_name:Some("Cube".into())},
   ModifierPointer{reference:ModifierReference::LinkedObject,target_name:None},
   ModifierPointer{reference:ModifierReference::Other,target_name:Some("Mat".into())}];
  let kids=expand_modifier(&ps); assert_eq!(kids.len(),1); assert_eq!(kids[0].kind,"TreeElementLinkedObject"); }
 #[test] fn base_children_indexed(){ assert_eq!(expand_base(&["A","B"])[1].index,Some(1)); assert_eq!(modifier_icon(None),"ICON_DOT"); }
}
