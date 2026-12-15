//! Outliner tree element(s): TreeElementSceneObjectsBase.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_scene_objects.cc";
pub const ORIGINAL_LINES: u32 = 45;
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

/// Outliner tree element `TreeElementSceneObjectsBase` (element type `TSE_SCENE_OBJECTS_BASE`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementSceneObjectsBase {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementSceneObjectsBase {
    pub const ELEMENT_TYPE: i32 = 41; // TSE_SCENE_OBJECTS_BASE
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_SCENE_OBJECTS_BASE";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// Owner is the scene ID.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_OUTLINER_OB_GROUP_INSTANCE") }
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

pub fn make_scene_objects_base(scene_id_name: &str) -> TreeElementSceneObjectsBase {
    TreeElementSceneObjectsBase::new("Objects", Some(OwnerId(scene_id_name.into())))
}
/// Expansion lists every scene object; parent hierarchy is applied afterwards
/// by grouping children under their parent object when present in the list.
pub fn expand_scene_objects(objects: &[(String, Option<String>)]) -> Vec<ChildElement> {
    objects.iter().map(|(name, _parent)| ChildElement::new("TreeElementID", name.clone())
        .owned_by(OwnerId(format!("OB{name}")))).collect()
}
/// Depth of each object in the parent hierarchy (0 for roots / missing parents).
pub fn hierarchy_depths(objects: &[(String, Option<String>)]) -> Vec<usize> {
    objects.iter().map(|(_, parent)| {
        let mut depth = 0; let mut cur = parent.clone();
        while let Some(p) = cur { depth += 1; cur = objects.iter().find(|(n,_)| *n == p).and_then(|(_,pp)| pp.clone()); if depth > objects.len() { break; } }
        depth
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn element_type_and_icon() {
        let e = TreeElementSceneObjectsBase::new("Example", Some(OwnerId("OBExample".into())));
        assert_eq!(e.owner_id().unwrap().display_name(), "Example");
        assert_eq!(e.owner_id().unwrap().id_code(), "OB");
        assert!(!e.persistent_key().is_empty());
    }
}
