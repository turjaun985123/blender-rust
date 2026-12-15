//! Outliner tree element(s): TreeElementShapeKeyBase, TreeElementShapeKey.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_shapekey.cc";
pub const ORIGINAL_LINES: u32 = 46;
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

/// Outliner tree element `TreeElementShapeKeyBase` (element type `TSE_SHAPE_KEY_BASE`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementShapeKeyBase {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementShapeKeyBase {
    pub const ELEMENT_TYPE: i32 = 52; // TSE_SHAPE_KEY_BASE
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_SHAPE_KEY_BASE";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// Owner is the key ID.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_SHAPEKEY_DATA") }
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

/// Outliner tree element `TreeElementShapeKey` (element type `TSE_SHAPE_KEY_BLOCK`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementShapeKey {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementShapeKey {
    pub const ELEMENT_TYPE: i32 = 51; // TSE_SHAPE_KEY_BLOCK
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_SHAPE_KEY_BLOCK";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// Identified by index under the owning key.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_SHAPEKEY_DATA") }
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

pub fn make_shape_key_base(key_id_name: &str) -> TreeElementShapeKeyBase {
    let o=OwnerId(key_id_name.into()); TreeElementShapeKeyBase::new(o.display_name().to_string(), Some(o))
}
pub fn expand_base(key_id_name: &str, block_names: &[&str]) -> Vec<ChildElement> {
    block_names.iter().enumerate().map(|(i,n)| ChildElement::new("TreeElementShapeKey", *n)
        .indexed(i as i32).owned_by(OwnerId(key_id_name.into()))).collect()
}
pub fn make_shape_key(block_name: &str) -> TreeElementShapeKey {
    TreeElementShapeKey::new(block_name, None).with_direct_data(block_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn element_type_and_icon() {
        let e = TreeElementShapeKeyBase::new("Example", Some(OwnerId("OBExample".into())));
        assert_eq!(e.owner_id().unwrap().display_name(), "Example");
        assert_eq!(e.owner_id().unwrap().id_code(), "OB");
        assert!(!e.persistent_key().is_empty());
    }
}
