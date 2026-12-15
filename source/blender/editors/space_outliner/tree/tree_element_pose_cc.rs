//! Outliner tree element(s): TreeElementPoseBase, TreeElementPoseChannel.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_pose.cc";
pub const ORIGINAL_LINES: u32 = 103;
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

/// Outliner tree element `TreeElementPoseBase` (element type `TSE_POSE_BASE`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementPoseBase {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementPoseBase {
    pub const ELEMENT_TYPE: i32 = 13; // TSE_POSE_BASE
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_POSE_BASE";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// Owner is the object ID.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_ARMATURE_DATA") }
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

/// Outliner tree element `TreeElementPoseChannel` (element type `TSE_POSE_CHANNEL`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElementPoseChannel {
    pub name: String,
    pub index: Option<i32>,
    pub owner: Option<OwnerId>,
    pub direct_data: Option<String>,
    icon: Option<IconId>,
}
impl TreeElementPoseChannel {
    pub const ELEMENT_TYPE: i32 = 14; // TSE_POSE_CHANNEL
    pub const ELEMENT_TYPE_NAME: &'static str = "TSE_POSE_CHANNEL";
    pub const ALLOW_NULL_IDENTITY: bool = false;
    /// Owner is the object ID.
    pub fn new(name: impl Into<String>, owner: Option<OwnerId>) -> Self {
        Self { name: name.into(), index: None, owner, direct_data: None, icon: Some("ICON_BONE_DATA") }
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

/// Pose channel stand-in. `parent` is the index of the parent channel, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoseChannelInfo { pub name: String, pub parent: Option<usize>, pub constraints: Vec<String> }
/// Result of pose expansion: channel elements re-parented into a bone hierarchy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoseNode { pub name: String, pub index: usize, pub children: Vec<PoseNode>, pub constraint_base: Option<Vec<ChildElement>> }
pub const OB_MODE_POSE: u32 = 1 << 2;
/// Channels are only shown outside edit mode and in pose mode.
pub fn pose_channels_visible(has_edit_bones: bool, object_mode: u32) -> bool {
    !has_edit_bones && (object_mode & OB_MODE_POSE) != 0
}
/// Build the hierarchy: roots keep channel order, children nest under parents.
/// Constraint children get indices starting at 1000 per channel with constraints,
/// matching the unique-index scheme for bone constraints.
pub fn expand_pose(channels: &[PoseChannelInfo]) -> Vec<PoseNode> {
    fn build(channels: &[PoseChannelInfo], parent: Option<usize>, counter: &mut i32) -> Vec<PoseNode> {
        let mut out = Vec::new();
        for (i, ch) in channels.iter().enumerate() {
            if ch.parent != parent { continue; }
            let constraint_base = if ch.constraints.is_empty() { None } else {
                let base = *counter; *counter += 1;
                Some(ch.constraints.iter().map(|c| ChildElement::new("TreeElementConstraint", c.clone()).indexed(base)).collect())
            };
            out.push(PoseNode { name: ch.name.clone(), index: i, children: build(channels, Some(i), counter), constraint_base });
        }
        out
    }
    build(channels, None, &mut 1000)
}

#[cfg(test)] mod tests { use super::*;
 #[test] fn hierarchy_and_visibility(){
  assert!(pose_channels_visible(false, OB_MODE_POSE)); assert!(!pose_channels_visible(true, OB_MODE_POSE));
  let ch=vec![PoseChannelInfo{name:"Root".into(),parent:None,constraints:vec!["IK".into()]},
              PoseChannelInfo{name:"Tip".into(),parent:Some(0),constraints:vec![]}];
  let roots=expand_pose(&ch); assert_eq!(roots.len(),1); assert_eq!(roots[0].children[0].name,"Tip");
  assert_eq!(roots[0].constraint_base.as_ref().unwrap()[0].index,Some(1000)); }
}
