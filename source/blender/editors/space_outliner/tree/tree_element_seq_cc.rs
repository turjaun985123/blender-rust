//! Outliner tree element(s): TreeElementStrip, TreeElementStripData, TreeElementStripDuplicate.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_seq.cc";
pub const ORIGINAL_LINES: u32 = 131;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripType { Scene, MovieClip, Mask, Movie, Sound, Image, Color, Adjustment, Text,
    Add, Subtract, Multiply, AlphaOver, AlphaUnder, ColorMix, Multicam, Speed, Glow, GaussianBlur,
    Cross, GammaCross, Wipe, Compositor, Meta, Other }
impl StripType { pub fn is_effect(self) -> bool { matches!(self, Self::Add|Self::Subtract|Self::Multiply|
    Self::AlphaOver|Self::AlphaUnder|Self::ColorMix|Self::Multicam|Self::Speed|Self::Glow|
    Self::GaussianBlur|Self::Cross|Self::GammaCross|Self::Wipe|Self::Compositor) } }
/// Effects cannot be expanded; other strips can.
pub fn expand_poll(strip_type: StripType) -> bool { !strip_type.is_effect() }
/// Meta strips expand to their children; others to a single strip-data element.
pub fn expand_strip(strip_type: StripType, meta_children: &[&str]) -> Vec<ChildElement> {
    if strip_type == StripType::Meta {
        meta_children.iter().map(|n| ChildElement::new("TreeElementStrip", *n)).collect()
    } else { vec![ChildElement::new("TreeElementStripData", "")] }
}
pub fn strip_icon(strip_type: StripType) -> IconId {
    use StripType::*;
    match strip_type {
        Scene => "ICON_SCENE_DATA", MovieClip => "ICON_TRACKER", Mask => "ICON_MOD_MASK",
        Movie => "ICON_FILE_MOVIE", Sound => "ICON_SOUND", Image => "ICON_FILE_IMAGE",
        Color | Adjustment => "ICON_COLOR", Text => "ICON_FONT_DATA",
        Add|Subtract|Multiply|AlphaOver|AlphaUnder|ColorMix|Multicam|Speed|Glow|GaussianBlur => "ICON_SHADERFX",
        Cross|GammaCross|Wipe|Compositor => "ICON_ARROW_LEFTRIGHT",
        Meta => "ICON_SEQ_STRIP_META", Other => "ICON_DOT",
    }
}
/// Strip-data label: directory path when set, otherwise a placeholder.
pub fn strip_data_name(dirpath: &str) -> &str { if dirpath.is_empty() { "Strip None" } else { dirpath } }
pub fn make_strip(strip_name: &str) -> TreeElementStrip {
    TreeElementStrip::new(strip_name.get(2..).unwrap_or(strip_name), None)
}
pub fn make_strip_duplicate(filename: &str) -> TreeElementStripDuplicate {
    TreeElementStripDuplicate::new(filename, None)
}

#[cfg(test)] mod tests { use super::*;
 #[test] fn icons_and_expand(){ assert_eq!(strip_icon(StripType::Movie),"ICON_FILE_MOVIE");
  assert!(!expand_poll(StripType::Cross)); assert!(expand_poll(StripType::Meta));
  assert_eq!(expand_strip(StripType::Meta,&["A","B"]).len(),2);
  assert_eq!(strip_data_name(""),"Strip None"); }
}
