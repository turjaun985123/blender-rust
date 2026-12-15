//! Builder bookkeeping: which parts of each ID have been built.
//! Tag constants verified against the upstream header.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_map.h";
pub const ORIGINAL_LINES: usize = 80;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};

pub const TAG_ANIMATION: i32 = 1 << 0;
pub const TAG_PARAMETERS: i32 = 1 << 1;
pub const TAG_TRANSFORM: i32 = 1 << 2;
pub const TAG_GEOMETRY: i32 = 1 << 3;
pub const TAG_SCENE_COMPOSITOR: i32 = 1 << 4;
pub const TAG_SCENE_SEQUENCER: i32 = 1 << 5;
pub const TAG_SCENE_AUDIO: i32 = 1 << 6;
/// Deliberately excluded from `TAG_COMPLETE`.
pub const TAG_COLLECTION_CHILDREN_HIERARCHY: i32 = 1 << 7;
pub const TAG_COLLECTION_PROPERTIES: i32 = 1 << 8;
pub const TAG_SCENE_AUDIO_CACHE: i32 = 1 << 9;
pub const TAG_COMPLETE: i32 = TAG_ANIMATION
    | TAG_PARAMETERS
    | TAG_TRANSFORM
    | TAG_GEOMETRY
    | TAG_SCENE_COMPOSITOR
    | TAG_SCENE_SEQUENCER
    | TAG_SCENE_AUDIO
    | TAG_COLLECTION_PROPERTIES
    | TAG_SCENE_AUDIO_CACHE;

/// Anything that carries an ID identity (the C++ template overloads
/// forwarded `&datablock->id`).
pub trait HasId {
    fn id_key(&self) -> u64;
}
impl HasId for u64 {
    fn id_key(&self) -> u64 {
        *self
    }
}

#[derive(Clone, Debug, Default)]
pub struct BuilderMap {
    id_tags: HashMap<u64, i32>,
}

impl BuilderMap {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn check_is_built(&self, id: u64, tag: i32) -> bool {
        (self.get_id_tag(id) & tag) == tag
    }
    pub fn check_is_built_complete(&self, id: u64) -> bool {
        self.check_is_built(id, TAG_COMPLETE)
    }
    pub fn tag_built(&mut self, id: u64, tag: i32) {
        *self.id_tags.entry(id).or_insert(0) |= tag;
    }
    /// Returns whether it was already built, tagging either way.
    pub fn check_is_built_and_tag(&mut self, id: u64, tag: i32) -> bool {
        let entry = self.id_tags.entry(id).or_insert(0);
        let result = (*entry & tag) == tag;
        *entry |= tag;
        result
    }
    pub fn get_id_tag(&self, id: u64) -> i32 {
        self.id_tags.get(&id).copied().unwrap_or(0)
    }
    pub fn get_ids(&self) -> HashSet<u64> {
        self.id_tags.keys().copied().collect()
    }
    // Generic datablock forwarding, mirroring the template overloads.
    pub fn check_datablock_built<T: HasId>(&self, datablock: &T, tag: i32) -> bool {
        self.check_is_built(datablock.id_key(), tag)
    }
    pub fn tag_datablock_built<T: HasId>(&mut self, datablock: &T, tag: i32) {
        self.tag_built(datablock.id_key(), tag);
    }
    pub fn check_datablock_built_and_tag<T: HasId>(&mut self, datablock: &T, tag: i32) -> bool {
        self.check_is_built_and_tag(datablock.id_key(), tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_excludes_collection_hierarchy() {
        assert_eq!(TAG_COMPLETE & TAG_COLLECTION_CHILDREN_HIERARCHY, 0);
        assert_ne!(TAG_COMPLETE & TAG_SCENE_AUDIO_CACHE, 0);
    }

    #[test]
    fn tag_and_check() {
        let mut map = BuilderMap::new();
        assert!(!map.check_is_built(1, TAG_GEOMETRY));
        assert!(!map.check_is_built_and_tag(1, TAG_GEOMETRY));
        assert!(map.check_is_built_and_tag(1, TAG_GEOMETRY));
        assert!(!map.check_is_built_complete(1));
        map.tag_built(1, TAG_COMPLETE);
        assert!(map.check_is_built_complete(1));
        assert_eq!(map.get_ids(), HashSet::from([1]));
        assert_eq!(map.get_id_tag(99), 0);
    }
}
