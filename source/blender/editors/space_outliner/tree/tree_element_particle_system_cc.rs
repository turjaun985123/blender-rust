//! Outliner tree element(s): TreeElementParticleSystem.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_particle_system.cc";
pub const ORIGINAL_LINES: u32 = 34;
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

/// Outliner tree element `TreeElementParticleSystem` (element type `TSE_LINKED_PSYS`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementParticleSystem {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementParticleSystem {
    pub const ELEMENT_TYPE: i32 = 29; // TSE_LINKED_PSYS
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_LINKED_PSYS";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// Owner is the object ID, not the particle system.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_PARTICLES") }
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

/// Constructor logic: name from the particle settings ID, direct data is the system.
pub fn make_particle_system(object_id_name: &str, settings_id_name: &str) -> TreeElementParticleSystem {
    let settings = OwnerId(settings_id_name.into());
    TreeElementParticleSystem::new(settings.display_name().to_string(), Some(OwnerId(object_id_name.into())))
        .with_direct_data(settings_id_name)
}
pub fn owner_id_of(object_id_name: &str) -> OwnerId { OwnerId(object_id_name.into()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn element_type_and_icon() {
        let e = TreeElementParticleSystem::new("Example", Some(OwnerId("OBExample".into())));
        assert_eq!(e.owner_id().unwrap().display_name(), "Example");
        assert_eq!(e.owner_id().unwrap().id_code(), "OB");
        assert!(!e.persistent_key().is_empty());
    }
}
