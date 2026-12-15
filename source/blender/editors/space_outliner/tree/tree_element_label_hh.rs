//! Outliner tree element(s): TreeElementLabel.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_label.hh";
pub const ORIGINAL_LINES: u32 = 42;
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

/// Outliner tree element `TreeElementLabel` (element type `TSE_GENERIC_LABEL`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementLabel {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementLabel {
    pub const ELEMENT_TYPE: i32 = 47; // TSE_GENERIC_LABEL
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_GENERIC_LABEL";
    pub const ALLOW_NULL_IDENTITY: bool = true;
    /// A label represents no data; give it a unique index so state is not shared.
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

impl TreeElementLabel {
    pub fn label(name: impl Into<String>, index: i32) -> Self { Self::new(name, None).with_index(index) }
    pub fn label_text(&self) -> &str { &self.name }
}

#[cfg(test)] mod tests { use super::*;
 #[test] fn label_has_no_owner_but_unique_index(){ let a=TreeElementLabel::label("Group",1); let b=TreeElementLabel::label("Group",2);
  assert!(TreeElementLabel::ALLOW_NULL_IDENTITY); assert_ne!(a.persistent_key(),b.persistent_key());
  assert_eq!(a.get_icon(),None); }
}
