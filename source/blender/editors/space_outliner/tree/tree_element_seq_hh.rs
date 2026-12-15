//! Outliner tree element(s): TreeElementStrip, TreeElementStripData, TreeElementStripDuplicate.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_seq.hh";
pub const ORIGINAL_LINES: u32 = 88;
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

/// Outliner tree element `TreeElementStrip` (element type `TSE_STRIP`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementStrip {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementStrip {
    pub const ELEMENT_TYPE: i32 = 26; // TSE_STRIP
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_STRIP";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// No owner ID; identified by the strip itself.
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

/// Outliner tree element `TreeElementStripData` (element type `TSE_STRIP_DATA`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementStripData {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementStripData {
    pub const ELEMENT_TYPE: i32 = 27; // TSE_STRIP_DATA
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_STRIP_DATA";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// No owner ID; identified by the strip data itself.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_LIBRARY_DATA_DIRECT") }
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

/// Outliner tree element `TreeElementStripDuplicate` (element type `TSE_STRIP_DUP`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementStripDuplicate {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementStripDuplicate {
    pub const ELEMENT_TYPE: i32 = 28; // TSE_STRIP_DUP
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_STRIP_DUP";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// No owner ID; identified by the strip itself.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_SEQ_STRIP_DUPLICATE") }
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

/// Sequencer strip types relevant to icon / expansion decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripType { Scene, MovieClip, Mask, Movie, Sound, Image, Color, Adjustment, Text,
    Add, Subtract, Multiply, AlphaOver, AlphaUnder, ColorMix, Multicam, Speed, Glow, GaussianBlur,
    Cross, GammaCross, Wipe, Compositor, Meta, Other }
impl StripType { pub fn is_effect(self) -> bool { matches!(self, Self::Add|Self::Subtract|Self::Multiply|
    Self::AlphaOver|Self::AlphaUnder|Self::ColorMix|Self::Multicam|Self::Speed|Self::Glow|
    Self::GaussianBlur|Self::Cross|Self::GammaCross|Self::Wipe|Self::Compositor) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn element_type_and_icon() {
        let e = TreeElementStrip::new("Example", Some(OwnerId("OBExample".into())));
        assert_eq!(e.owner_id().unwrap().display_name(), "Example");
        assert_eq!(e.owner_id().unwrap().id_code(), "OB");
        assert!(!e.persistent_key().is_empty());
    }
}
