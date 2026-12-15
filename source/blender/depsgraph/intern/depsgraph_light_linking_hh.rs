//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_light_linking.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_light_linking.hh";
pub const ORIGINAL_LINES: usize = 284;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub type ObjectId = u64;
pub type CollectionId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LightLinkingType {
    Receiver,
    Blocker,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CollectionLightLinkingState {
    Include = 0,
    Exclude = 1,
}

/// Set of emitters as seen from one receiver/blocker, expressed as
/// include/exclude masks over light-linking collections.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct LightSet {
    pub include_collection_mask: u64,
    pub exclude_collection_mask: u64,
}
impl LightSet {
    /// Highest usable set identifier; ids become bit positions.
    pub const MAX_ID: u64 = 63;
    /// Set for objects not explicitly linked to anything.
    pub const DEFAULT_ID: u64 = 0;
    pub fn hash64(&self) -> u64 {
        // SplitMix-style mixing of the two masks.
        let mut x = self.include_collection_mask
            .wrapping_add(0x9e37_79b9_7f4a_7c15)
            ^ self.exclude_collection_mask.rotate_left(32);
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    }
    pub fn is_empty(&self) -> bool {
        self.include_collection_mask == 0 && self.exclude_collection_mask == 0
    }
}

/// Which light sets an emitter belongs to, before/after exclusions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct EmitterSetMembership {
    pub included_sets_mask: u64,
    pub excluded_sets_mask: u64,
}
impl EmitterSetMembership {
    pub const SET_MEMBERSHIP_ALL: u64 = u64::MAX;
    /// Final membership: no explicit inclusions means "all sets", then
    /// exclusions are subtracted.
    pub fn get_mask(&self) -> u64 {
        let effective_included = if self.included_sets_mask != 0 {
            self.included_sets_mask
        } else {
            Self::SET_MEMBERSHIP_ALL
        };
        effective_included & !self.excluded_sets_mask
    }
}

/// Packed per-emitter information. An emitter here is one light-linking
/// collection attached to an object.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EmitterData {
    pub collection_mask: u64,
    pub light_membership: EmitterSetMembership,
    pub shadow_membership: EmitterSetMembership,
}
impl EmitterData {
    pub const MAX_COLLECTION_ID: u64 = 63;
    pub fn membership_mut(&mut self, link_type: LightLinkingType) -> &mut EmitterSetMembership {
        match link_type {
            LightLinkingType::Blocker => &mut self.shadow_membership,
            LightLinkingType::Receiver => &mut self.light_membership,
        }
    }
}

/// Per-emitter data keyed by the original light-linking collection.
#[derive(Debug, Clone)]
pub struct EmitterDataMap {
    link_type: LightLinkingType,
    map: HashMap<CollectionId, EmitterData>,
    next_collection_id: u64,
}
impl EmitterDataMap {
    pub fn new(link_type: LightLinkingType) -> Self {
        Self { link_type, map: HashMap::new(), next_collection_id: 0 }
    }
    pub fn link_type(&self) -> LightLinkingType { self.link_type }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn clear(&mut self) {
        self.map.clear();
        self.next_collection_id = 0;
    }
    /// Ensure data for a collection, allocating its mask bit. Returns
    /// `None` once the 64-collection limit is exceeded.
    pub fn ensure_data_if_possible(&mut self, collection: CollectionId) -> Option<EmitterData> {
        if let Some(existing) = self.map.get(&collection) {
            return if existing.collection_mask == 0 { None } else { Some(*existing) };
        }
        let collection_id = self.next_collection_id;
        self.next_collection_id += 1;
        let data = EmitterData {
            collection_mask: if collection_id > EmitterData::MAX_COLLECTION_ID {
                0
            } else {
                1u64 << collection_id
            },
            ..EmitterData::default()
        };
        self.map.insert(collection, data);
        if data.collection_mask == 0 { None } else { Some(data) }
    }
    pub fn get_data(&self, collection: Option<CollectionId>) -> Option<&EmitterData> {
        collection.and_then(|c| self.map.get(&c))
    }
    /// True when this emitter needs no handling: no collection, or its
    /// collection was already processed via another emitter.
    pub fn can_skip_emitter(&self, collection: Option<CollectionId>) -> bool {
        match collection {
            None => true,
            Some(c) => self.map.contains_key(&c),
        }
    }
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut EmitterData> {
        self.map.values_mut()
    }
}

/// Receiver/blocker side of one linking kind.
#[derive(Debug, Clone)]
pub struct LinkingData {
    link_type: LightLinkingType,
    /// Build-time only: per-object light set.
    light_linked_sets: HashMap<ObjectId, LightSet>,
    /// Final: per-object light set identifier.
    object_light_sets: HashMap<ObjectId, u64>,
}
impl LinkingData {
    pub fn new(link_type: LightLinkingType) -> Self {
        Self {
            link_type,
            light_linked_sets: HashMap::new(),
            object_light_sets: HashMap::new(),
        }
    }
    pub fn clear(&mut self) {
        self.light_linked_sets.clear();
        self.object_light_sets.clear();
    }
    pub fn link_object(
        &mut self,
        emitter_data: &EmitterData,
        link_state: CollectionLightLinkingState,
        object: ObjectId,
    ) {
        let light_set = self.light_linked_sets.entry(object).or_default();
        match link_state {
            CollectionLightLinkingState::Include => {
                light_set.include_collection_mask |= emitter_data.collection_mask;
                light_set.exclude_collection_mask &= !emitter_data.collection_mask;
            }
            CollectionLightLinkingState::Exclude => {
                light_set.exclude_collection_mask |= emitter_data.collection_mask;
                light_set.include_collection_mask &= !emitter_data.collection_mask;
            }
        }
    }
    pub fn get_light_set_for(&self, object: ObjectId) -> u64 {
        self.object_light_sets.get(&object).copied().unwrap_or(LightSet::DEFAULT_ID)
    }
    pub fn link_type(&self) -> LightLinkingType { self.link_type }
    pub fn pending_count(&self) -> usize { self.light_linked_sets.len() }
}

/// Runtime light-linking data stamped on an evaluated object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightLinkingRuntime {
    pub light_set_membership: u64,
    pub shadow_set_membership: u64,
    pub receiver_light_set: u64,
    pub blocker_shadow_set: u64,
}
impl LightLinkingRuntime {
    pub const NO_LINKS: Self = Self {
        light_set_membership: EmitterSetMembership::SET_MEMBERSHIP_ALL,
        shadow_set_membership: EmitterSetMembership::SET_MEMBERSHIP_ALL,
        receiver_light_set: 0,
        blocker_shadow_set: 0,
    };
}

/// Cached light-linking evaluation data owned by one depsgraph.
#[derive(Debug, Clone)]
pub struct Cache {
    pub light_emitter_data_map: EmitterDataMap,
    pub shadow_emitter_data_map: EmitterDataMap,
    pub light_linking: LinkingData,
    pub shadow_linking: LinkingData,
}
impl Default for Cache {
    fn default() -> Self { Self::new() }
}
impl Cache {
    pub fn new() -> Self {
        Self {
            light_emitter_data_map: EmitterDataMap::new(LightLinkingType::Receiver),
            shadow_emitter_data_map: EmitterDataMap::new(LightLinkingType::Blocker),
            light_linking: LinkingData::new(LightLinkingType::Receiver),
            shadow_linking: LinkingData::new(LightLinkingType::Blocker),
        }
    }
    pub fn clear(&mut self) {
        self.light_emitter_data_map.clear();
        self.shadow_emitter_data_map.clear();
        self.light_linking.clear();
        self.shadow_linking.clear();
    }
    pub fn has_light_linking(&self) -> bool {
        !self.light_emitter_data_map.is_empty() || !self.shadow_emitter_data_map.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn membership_mask_rules() {
        let m = EmitterSetMembership::default();
        assert_eq!(m.get_mask(), u64::MAX);
        let m = EmitterSetMembership { included_sets_mask: 0b101, excluded_sets_mask: 0b001 };
        assert_eq!(m.get_mask(), 0b100);
        let m = EmitterSetMembership { included_sets_mask: 0, excluded_sets_mask: 0b1 };
        assert_eq!(m.get_mask(), !0b1);
    }
    #[test]
    fn collection_limit() {
        let mut map = EmitterDataMap::new(LightLinkingType::Receiver);
        for i in 0..64u64 {
            assert!(map.ensure_data_if_possible(i).is_some());
        }
        assert!(map.ensure_data_if_possible(64).is_none());
        assert!(map.can_skip_emitter(None));
        assert!(map.can_skip_emitter(Some(0)));
        map.clear();
        assert!(map.is_empty());
    }
}
