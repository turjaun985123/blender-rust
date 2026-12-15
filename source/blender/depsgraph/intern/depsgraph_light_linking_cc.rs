//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_light_linking.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_light_linking.cc";
pub const ORIGINAL_LINES: usize = 494;
pub const STATUS: &str = "written-partial: scene/object/collection traversal supplied as plain ids and member lists; runtime allocation/freeing modelled as Option";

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

/// One collection member reached during traversal, with its link state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollectionMember {
    pub object: ObjectId,
    pub link_state: CollectionLightLinkingState,
}
/// A light-linking collection flattened by the caller: members of nested
/// child collections carry the child collection's link state, matching
/// the upstream recursive walk.
#[derive(Debug, Clone, Default)]
pub struct LightLinkingCollection {
    pub id: CollectionId,
    pub members: Vec<CollectionMember>,
}

/// Assigns small integer ids to distinct light sets. Id 0 is reserved
/// for the default (unlinked) set, so allocation starts at 1.
#[derive(Debug, Default)]
pub struct LightSetIdManager {
    next_id: u64,
    map: HashMap<LightSet, u64>,
    pub limit_exceeded: bool,
}
impl LightSetIdManager {
    pub fn new() -> Self {
        Self { next_id: LightSet::DEFAULT_ID + 1, map: HashMap::new(), limit_exceeded: false }
    }
    /// Id for a set, allocating on first sight. `None` past the limit.
    pub fn get(&mut self, light_set: &LightSet) -> Option<u64> {
        if let Some(id) = self.map.get(light_set) {
            return if *id <= LightSet::MAX_ID { Some(*id) } else { None };
        }
        let id = self.next_id;
        self.next_id += 1;
        if id == LightSet::MAX_ID + 1 {
            self.limit_exceeded = true;
        }
        self.map.insert(*light_set, id);
        if id <= LightSet::MAX_ID { Some(id) } else { None }
    }
}

#[derive(Debug, Clone)]
pub struct EmitterDataMap {
    link_type: LightLinkingType,
    map: HashMap<CollectionId, EmitterData>,
    next_collection_id: u64,
    pub limit_exceeded: bool,
}
impl EmitterDataMap {
    pub fn new(link_type: LightLinkingType) -> Self {
        Self { link_type, map: HashMap::new(), next_collection_id: 0, limit_exceeded: false }
    }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn clear(&mut self) {
        self.map.clear();
        self.next_collection_id = 0;
        self.limit_exceeded = false;
    }
    pub fn ensure_data_if_possible(&mut self, collection: CollectionId) -> Option<EmitterData> {
        if let Some(existing) = self.map.get(&collection) {
            return if existing.collection_mask == 0 { None } else { Some(*existing) };
        }
        let collection_id = self.next_collection_id;
        self.next_collection_id += 1;
        let collection_mask = if collection_id > EmitterData::MAX_COLLECTION_ID {
            if collection_id == EmitterData::MAX_COLLECTION_ID + 1 {
                self.limit_exceeded = true;
            }
            0
        } else {
            1u64 << collection_id
        };
        let data = EmitterData { collection_mask, ..EmitterData::default() };
        self.map.insert(collection, data);
        if collection_mask == 0 { None } else { Some(data) }
    }
    pub fn get_data(&self, collection: Option<CollectionId>) -> Option<&EmitterData> {
        collection.and_then(|c| self.map.get(&c))
    }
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

#[derive(Debug, Clone)]
pub struct LinkingData {
    link_type: LightLinkingType,
    light_linked_sets: HashMap<ObjectId, LightSet>,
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
    fn clear_after_build(&mut self) { self.light_linked_sets.clear(); }

    /// Assign set ids to receivers/blockers and fold them back into the
    /// emitters' membership masks.
    pub fn end_build(&mut self, emitter_data_map: &mut EmitterDataMap) {
        let mut manager = LightSetIdManager::new();
        // Deterministic order (by object id) where upstream iterates a map.
        let mut pending: Vec<(ObjectId, LightSet)> =
            self.light_linked_sets.iter().map(|(k, v)| (*k, *v)).collect();
        pending.sort_by_key(|(object, _)| *object);
        for (receiver, light_set) in pending {
            let Some(light_set_id) = manager.get(&light_set) else { continue };
            let light_set_mask = 1u64 << light_set_id;
            self.object_light_sets.insert(receiver, light_set_id);
            self.update_emitters_membership(emitter_data_map, &light_set, light_set_mask);
        }
        self.clear_after_build();
    }
    fn update_emitters_membership(
        &self,
        emitter_data_map: &mut EmitterDataMap,
        light_set: &LightSet,
        light_set_mask: u64,
    ) {
        for emitter_data in emitter_data_map.values_mut() {
            let collection_mask = emitter_data.collection_mask;
            let membership = emitter_data.membership_mut(self.link_type);
            if collection_mask & light_set.include_collection_mask != 0 {
                membership.included_sets_mask |= light_set_mask;
            }
            if collection_mask & light_set.exclude_collection_mask != 0 {
                membership.excluded_sets_mask |= light_set_mask;
            }
        }
    }
    pub fn get_light_set_for(&self, object: ObjectId) -> u64 {
        self.object_light_sets.get(&object).copied().unwrap_or(LightSet::DEFAULT_ID)
    }
}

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

/// Evaluated object slice the cache stamps runtime data onto.
#[derive(Debug, Clone, Copy)]
pub struct EvaluatedObject {
    pub original: ObjectId,
    pub light_collection: Option<CollectionId>,
    pub shadow_collection: Option<CollectionId>,
    pub runtime: Option<LightLinkingRuntime>,
}

#[derive(Debug, Clone)]
pub struct Cache {
    light_emitter_data_map: EmitterDataMap,
    shadow_emitter_data_map: EmitterDataMap,
    light_linking: LinkingData,
    shadow_linking: LinkingData,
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
    /// Register an emitter's light and shadow collections (either may be
    /// absent). Already-seen collections are skipped.
    pub fn add_emitter(
        &mut self,
        light_collection: Option<&LightLinkingCollection>,
        shadow_collection: Option<&LightLinkingCollection>,
    ) {
        self.add_light_linking_emitter(light_collection);
        self.add_shadow_linking_emitter(shadow_collection);
    }
    fn add_light_linking_emitter(&mut self, collection: Option<&LightLinkingCollection>) {
        let Some(collection) = collection else { return };
        if self.light_emitter_data_map.can_skip_emitter(Some(collection.id)) { return; }
        if let Some(data) = self.light_emitter_data_map.ensure_data_if_possible(collection.id) {
            for member in &collection.members {
                self.light_linking.link_object(&data, member.link_state, member.object);
            }
        }
    }
    fn add_shadow_linking_emitter(&mut self, collection: Option<&LightLinkingCollection>) {
        let Some(collection) = collection else { return };
        if self.shadow_emitter_data_map.can_skip_emitter(Some(collection.id)) { return; }
        if let Some(data) = self.shadow_emitter_data_map.ensure_data_if_possible(collection.id) {
            for member in &collection.members {
                self.shadow_linking.link_object(&data, member.link_state, member.object);
            }
        }
    }
    pub fn end_build(&mut self) {
        if !self.has_light_linking() { return; }
        self.light_linking.end_build(&mut self.light_emitter_data_map);
        self.shadow_linking.end_build(&mut self.shadow_emitter_data_map);
    }
    /// Stamp runtime data on an evaluated object, allocating it only
    /// when it differs from the no-links default and freeing an existing
    /// allocation that became empty.
    pub fn eval_runtime_data(&self, object_eval: &mut EvaluatedObject) {
        if !self.has_light_linking() {
            if object_eval.runtime.is_some() {
                object_eval.runtime = Some(LightLinkingRuntime::NO_LINKS);
            }
            return;
        }
        let runtime = LightLinkingRuntime {
            receiver_light_set: self.light_linking.get_light_set_for(object_eval.original),
            blocker_shadow_set: self.shadow_linking.get_light_set_for(object_eval.original),
            light_set_membership: self.light_emitter_data_map
                .get_data(object_eval.light_collection)
                .map(|d| d.light_membership.get_mask())
                .unwrap_or(EmitterSetMembership::SET_MEMBERSHIP_ALL),
            shadow_set_membership: self.shadow_emitter_data_map
                .get_data(object_eval.shadow_collection)
                .map(|d| d.shadow_membership.get_mask())
                .unwrap_or(EmitterSetMembership::SET_MEMBERSHIP_ALL),
        };
        let need_runtime = runtime != LightLinkingRuntime::NO_LINKS;
        if object_eval.runtime.is_some() {
            object_eval.runtime = if need_runtime { Some(runtime) } else { None };
        } else if need_runtime {
            object_eval.runtime = Some(runtime);
        }
    }
}

/// Free-function form used by evaluation.
pub fn eval_runtime_data(cache: &Cache, object_eval: &mut EvaluatedObject) {
    cache.eval_runtime_data(object_eval);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn member(object: u64, state: CollectionLightLinkingState) -> CollectionMember {
        CollectionMember { object, link_state: state }
    }
    #[test]
    fn include_exclude_sets_and_runtime() {
        let mut cache = Cache::new();
        let light = LightLinkingCollection {
            id: 100,
            members: vec![
                member(1, CollectionLightLinkingState::Include),
                member(2, CollectionLightLinkingState::Exclude),
            ],
        };
        cache.add_emitter(Some(&light), None);
        cache.end_build();
        // Receiver 1 gets set 1, excluded object 2 gets set 2.
        let mut receiver = EvaluatedObject {
            original: 1, light_collection: None, shadow_collection: None, runtime: None,
        };
        cache.eval_runtime_data(&mut receiver);
        assert_eq!(receiver.runtime.unwrap().receiver_light_set, 1);
        // The emitter belongs to set 1 only.
        let mut emitter = EvaluatedObject {
            original: 9, light_collection: Some(100), shadow_collection: None, runtime: None,
        };
        cache.eval_runtime_data(&mut emitter);
        assert_eq!(emitter.runtime.unwrap().light_set_membership, 0b10);
        // Unlinked object needs no runtime allocation.
        let mut plain = EvaluatedObject {
            original: 3, light_collection: None, shadow_collection: None, runtime: None,
        };
        cache.eval_runtime_data(&mut plain);
        assert_eq!(plain.runtime, None);
    }
    #[test]
    fn later_link_state_wins() {
        let mut linking = LinkingData::new(LightLinkingType::Receiver);
        let data = EmitterData { collection_mask: 0b1, ..EmitterData::default() };
        linking.link_object(&data, CollectionLightLinkingState::Include, 5);
        linking.link_object(&data, CollectionLightLinkingState::Exclude, 5);
        let set = linking.light_linked_sets[&5];
        assert_eq!(set.include_collection_mask, 0);
        assert_eq!(set.exclude_collection_mask, 0b1);
    }
}
