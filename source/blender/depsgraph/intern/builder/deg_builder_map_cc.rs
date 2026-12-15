//! Implementation of the builder tag map (see the header port for
//! the tag constants; duplicated here to stay self-contained).

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_map.cc";
pub const ORIGINAL_LINES: usize = 47;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};

pub const TAG_ANIMATION: i32 = 1 << 0;
pub const TAG_PARAMETERS: i32 = 1 << 1;
pub const TAG_TRANSFORM: i32 = 1 << 2;
pub const TAG_GEOMETRY: i32 = 1 << 3;
pub const TAG_SCENE_COMPOSITOR: i32 = 1 << 4;
pub const TAG_SCENE_SEQUENCER: i32 = 1 << 5;
pub const TAG_SCENE_AUDIO: i32 = 1 << 6;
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

#[derive(Clone, Debug, Default)]
pub struct BuilderMap {
    id_tags: HashMap<u64, i32>,
}

impl BuilderMap {
    pub fn check_is_built(&self, id: u64, tag: i32) -> bool {
        (self.get_id_tag(id) & tag) == tag
    }

    pub fn tag_built(&mut self, id: u64, tag: i32) {
        *self.id_tags.entry(id).or_insert(0) |= tag;
    }

    pub fn check_is_built_and_tag(&mut self, id: u64, tag: i32) -> bool {
        let id_tag = self.id_tags.entry(id).or_insert(0);
        let result = (*id_tag & tag) == tag;
        *id_tag |= tag;
        result
    }

    pub fn get_id_tag(&self, id: u64) -> i32 {
        self.id_tags.get(&id).copied().unwrap_or(0)
    }

    pub fn get_ids(&self) -> HashSet<u64> {
        self.id_tags.keys().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_tag_is_not_complete() {
        let mut map = BuilderMap::default();
        map.tag_built(7, TAG_ANIMATION | TAG_TRANSFORM);
        assert!(map.check_is_built(7, TAG_ANIMATION));
        assert!(!map.check_is_built(7, TAG_ANIMATION | TAG_GEOMETRY));
        assert!(!map.check_is_built(7, TAG_COMPLETE));
    }

    #[test]
    fn check_and_tag_reports_previous_state() {
        let mut map = BuilderMap::default();
        assert!(!map.check_is_built_and_tag(3, TAG_COMPLETE));
        assert!(map.check_is_built_and_tag(3, TAG_COMPLETE));
        assert_eq!(map.get_ids().len(), 1);
    }
}
