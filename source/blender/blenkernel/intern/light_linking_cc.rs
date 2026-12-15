//! Rust port of `light_linking.cc`: per-emitter receiver/blocker
//! collections for light and shadow linking.
//!
//! Collections and objects are identified by handles held in a [`Store`]
//! that also tracks collection user counts, replacing the ID refcounting
//! of the original. Depsgraph tagging is returned as effect data; the
//! geometry-component queries the original asks the depsgraph are inputs
//! on [`ReceiverInfo`].

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/light_linking.cc";
pub const ORIGINAL_LINES: usize = 592;
pub const STATUS: &str = "written-partial: depsgraph tagging/relations updates are returned as effects, view-layer synchronisation and recursive collection-geometry queries are caller inputs; all linking, ordering, naming and refcount logic is implemented";

pub type IdHandle = u64;

pub const OB_EMPTY: i16 = 0;
pub const BASE_SELECTED: i32 = 1 << 0;
/// `LIB_ID_CREATE_NO_USER_REFCOUNT` from `BKE_lib_id.hh`.
pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 1;

/// Depsgraph recalc tags used here (`DNA_ID.h`).
pub mod recalc {
    pub const ID_RECALC_SELECT: u32 = 1 << 9;
    pub const ID_RECALC_SYNC_TO_EVAL: u32 = 1 << 13;
    pub const ID_RECALC_SHADING: u32 = 1 << 7;
    pub const ID_RECALC_HIERARCHY: u32 = 1 << 26;
}

/// Which of the two linking collections an operation targets
/// (`LightLinkingType` in `BKE_light_linking.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightLinkingType {
    Receiver,
    Blocker,
}

/// `eCollectionLightLinkingState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkState {
    Include = 0,
    Exclude = 1,
}

/// One object entry in a collection, with its linking state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollectionObjectEntry {
    pub object: IdHandle,
    pub link_state: LinkState,
}

/// One child-collection entry, with its linking state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollectionChildEntry {
    pub collection: IdHandle,
    pub link_state: LinkState,
}

/// A collection as light linking sees it: separate ordered object and
/// child lists, exactly like the DNA `gobject` / `children` listbases.
#[derive(Clone, Debug, PartialEq)]
pub struct Collection {
    pub handle: IdHandle,
    pub name: String,
    pub objects: Vec<CollectionObjectEntry>,
    pub children: Vec<CollectionChildEntry>,
}

impl Collection {
    pub fn new(handle: IdHandle, name: &str) -> Self {
        Collection {
            handle,
            name: name.to_string(),
            objects: Vec::new(),
            children: Vec::new(),
        }
    }

    fn find_object_mut(&mut self, object: IdHandle) -> Option<&mut CollectionObjectEntry> {
        self.objects.iter_mut().find(|e| e.object == object)
    }
    fn find_child_mut(&mut self, child: IdHandle) -> Option<&mut CollectionChildEntry> {
        self.children.iter_mut().find(|e| e.collection == child)
    }
}

/// The emitter-side linking state (`LightLinking` DNA struct).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LightLinking {
    pub receiver_collection: Option<IdHandle>,
    pub blocker_collection: Option<IdHandle>,
}

impl LightLinking {
    pub fn collection(&self, link_type: LightLinkingType) -> Option<IdHandle> {
        match link_type {
            LightLinkingType::Receiver => self.receiver_collection,
            LightLinkingType::Blocker => self.blocker_collection,
        }
    }
    fn set_collection(&mut self, link_type: LightLinkingType, value: Option<IdHandle>) {
        match link_type {
            LightLinkingType::Receiver => self.receiver_collection = value,
            LightLinkingType::Blocker => self.blocker_collection = value,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.receiver_collection.is_none() && self.blocker_collection.is_none()
    }
}

/// An emitter object: identity plus optional linking state.
#[derive(Clone, Debug, PartialEq)]
pub struct EmitterObject {
    pub handle: IdHandle,
    pub name: String,
    pub light_linking: Option<LightLinking>,
}

impl EmitterObject {
    pub fn new(handle: IdHandle, name: &str) -> Self {
        EmitterObject { handle, name: name.to_string(), light_linking: None }
    }
}

/// What kind of ID a receiver is, plus the geometry facts the original
/// queries from the depsgraph / collection recursion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiverKind {
    Object,
    Collection,
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReceiverInfo {
    pub handle: IdHandle,
    pub kind: ReceiverKind,
    /// Object type (`OB_EMPTY` etc.); only meaningful for objects.
    pub object_type: i16,
    /// Empty instancing a collection, if any.
    pub instance_collection: Option<IdHandle>,
    /// `DEG_object_has_geometry_component`.
    pub has_geometry_component: bool,
    /// `BKE_collection_contains_geometry_recursive` on the instance.
    pub instance_contains_geometry: bool,
}

impl ReceiverInfo {
    pub fn object(handle: IdHandle) -> Self {
        ReceiverInfo {
            handle,
            kind: ReceiverKind::Object,
            object_type: 1,
            instance_collection: None,
            has_geometry_component: true,
            instance_contains_geometry: false,
        }
    }
    pub fn collection(handle: IdHandle) -> Self {
        ReceiverInfo {
            handle,
            kind: ReceiverKind::Collection,
            object_type: 0,
            instance_collection: None,
            has_geometry_component: false,
            instance_contains_geometry: false,
        }
    }

    /// The eligibility gate shared by the add/link entry points: empties
    /// instancing geometry-less collections and geometry-less objects
    /// cannot receive light.
    fn can_receive(&self) -> bool {
        if self.kind != ReceiverKind::Object {
            return true;
        }
        if self.object_type == OB_EMPTY && self.instance_collection.is_some() {
            self.instance_contains_geometry || self.has_geometry_component
        } else {
            self.has_geometry_component
        }
    }
}

/// Collection storage plus user counts (the ID refcounts).
#[derive(Clone, Debug, Default)]
pub struct Store {
    pub collections: HashMap<IdHandle, Collection>,
    user_counts: HashMap<IdHandle, i32>,
    next_handle: IdHandle,
}

impl Store {
    pub fn new() -> Self {
        Store { collections: HashMap::new(), user_counts: HashMap::new(), next_handle: 1 }
    }

    pub fn add_collection(&mut self, name: &str) -> IdHandle {
        let handle = self.next_handle;
        self.next_handle += 1;
        self.collections.insert(handle, Collection::new(handle, name));
        self.user_counts.insert(handle, 0);
        handle
    }

    pub fn insert_collection(&mut self, collection: Collection) {
        self.user_counts.entry(collection.handle).or_insert(0);
        self.next_handle = self.next_handle.max(collection.handle + 1);
        self.collections.insert(collection.handle, collection);
    }

    pub fn user_count(&self, collection: IdHandle) -> i32 {
        self.user_counts.get(&collection).copied().unwrap_or(0)
    }

    fn user_plus(&mut self, collection: Option<IdHandle>) {
        if let Some(handle) = collection {
            *self.user_counts.entry(handle).or_insert(0) += 1;
        }
    }
    fn user_min(&mut self, collection: Option<IdHandle>) {
        if let Some(handle) = collection {
            *self.user_counts.entry(handle).or_insert(0) -= 1;
        }
    }
}

/// Depsgraph effects an operation would cause.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkingEffects {
    /// (id, recalc flags) tags.
    pub tags: Vec<(IdHandle, u32)>,
    pub relations_update: bool,
}

impl LinkingEffects {
    fn tag(&mut self, id: IdHandle, recalc: u32) {
        self.tags.push((id, recalc));
    }
    fn emitter_changed(&mut self, emitter: IdHandle) {
        self.tag(emitter, recalc::ID_RECALC_SYNC_TO_EVAL | recalc::ID_RECALC_SHADING);
        self.relations_update = true;
    }
}

/// `BKE_light_linking_ensure`.
pub fn ensure(object: &mut EmitterObject) {
    if object.light_linking.is_none() {
        object.light_linking = Some(LightLinking::default());
    }
}

/// `BKE_light_linking_collection_get`.
pub fn collection_get(object: &EmitterObject, link_type: LightLinkingType) -> Option<IdHandle> {
    object.light_linking.and_then(|ll| ll.collection(link_type))
}

/// `BKE_light_linking_copy`. Destination must not already have linking
/// state of its own (asserted upstream).
pub fn copy(store: &mut Store, dst: &mut EmitterObject, src: &EmitterObject, copy_flags: i32) {
    debug_assert!(dst.light_linking.is_none() || dst.light_linking == src.light_linking);
    if let Some(linking) = src.light_linking {
        dst.light_linking = Some(linking);
        if copy_flags & LIB_ID_CREATE_NO_USER_REFCOUNT == 0 {
            store.user_plus(linking.receiver_collection);
            store.user_plus(linking.blocker_collection);
        }
    }
}

/// `BKE_light_linking_delete`.
pub fn delete(store: &mut Store, object: &mut EmitterObject, delete_flags: i32) {
    if let Some(linking) = object.light_linking.take() {
        if delete_flags & LIB_ID_CREATE_NO_USER_REFCOUNT == 0 {
            store.user_min(linking.receiver_collection);
            store.user_min(linking.blocker_collection);
        }
    }
}

/// `BKE_light_linking_free_if_empty`. Note upstream dereferences the
/// linking state unconditionally; here a missing state is a no-op.
pub fn free_if_empty(store: &mut Store, object: &mut EmitterObject) {
    if let Some(linking) = object.light_linking {
        if linking.is_empty() {
            delete(store, object, LIB_ID_CREATE_NO_USER_REFCOUNT);
        }
    }
}

/// Default collection name for an emitter, per link type. The emitter
/// name is the ID name without its two-letter type prefix.
pub fn default_collection_name(object_name: &str, link_type: LightLinkingType) -> String {
    match link_type {
        LightLinkingType::Receiver => format!("Light Linking for {object_name}"),
        LightLinkingType::Blocker => format!("Shadow Linking for {object_name}"),
    }
}

/// `BKE_light_linking_collection_assign_only`: refcount juggling and
/// on-demand allocation/freeing, without depsgraph tagging.
pub fn collection_assign_only(
    store: &mut Store,
    object: &mut EmitterObject,
    new_collection: Option<IdHandle>,
    link_type: LightLinkingType,
) {
    let old = collection_get(object, link_type);
    store.user_min(old);
    if new_collection.is_some() {
        ensure(object);
    }
    if let Some(linking) = &mut object.light_linking {
        linking.set_collection(link_type, new_collection);
        store.user_plus(new_collection);
        free_if_empty(store, object);
    }
}

/// `BKE_light_linking_collection_assign`.
pub fn collection_assign(
    store: &mut Store,
    object: &mut EmitterObject,
    new_collection: Option<IdHandle>,
    link_type: LightLinkingType,
) -> LinkingEffects {
    collection_assign_only(store, object, new_collection, link_type);
    let mut fx = LinkingEffects::default();
    fx.emitter_changed(object.handle);
    fx
}

/// `BKE_light_linking_collection_new`.
pub fn collection_new(
    store: &mut Store,
    object: &mut EmitterObject,
    link_type: LightLinkingType,
) -> (IdHandle, LinkingEffects) {
    let name = default_collection_name(&object.name, link_type);
    let handle = store.add_collection(&name);
    let fx = collection_assign(store, object, Some(handle), link_type);
    (handle, fx)
}

/// `BKE_light_linking_copy_collection` and its receiver/blocker wrappers.
pub fn copy_collection(
    store: &mut Store,
    dst: &mut EmitterObject,
    src: &EmitterObject,
    link_type: LightLinkingType,
) -> LinkingEffects {
    let collection = collection_get(src, link_type);
    collection_assign(store, dst, collection, link_type)
}

pub fn copy_receiver_collection(
    store: &mut Store,
    dst: &mut EmitterObject,
    src: &EmitterObject,
) -> LinkingEffects {
    copy_collection(store, dst, src, LightLinkingType::Receiver)
}

pub fn copy_blocker_collection(
    store: &mut Store,
    dst: &mut EmitterObject,
    src: &EmitterObject,
) -> LinkingEffects {
    copy_collection(store, dst, src, LightLinkingType::Blocker)
}

/// Add (or find) a receiver entry and set its link state. Returns false
/// when the receiver was rejected (unsupported ID or no geometry).
fn add_receiver_inner(
    store: &mut Store,
    collection: IdHandle,
    receiver: &ReceiverInfo,
    link_state: LinkState,
    allow_all_objects: bool,
) -> Option<LinkingEffects> {
    if !allow_all_objects && !receiver.can_receive() {
        return None;
    }
    let coll = store.collections.get_mut(&collection)?;
    match receiver.kind {
        ReceiverKind::Object => {
            if let Some(entry) = coll.find_object_mut(receiver.handle) {
                entry.link_state = link_state;
            } else {
                coll.objects.push(CollectionObjectEntry {
                    object: receiver.handle,
                    link_state,
                });
            }
        }
        ReceiverKind::Collection => {
            if let Some(entry) = coll.find_child_mut(receiver.handle) {
                entry.link_state = link_state;
            } else {
                coll.children.push(CollectionChildEntry {
                    collection: receiver.handle,
                    link_state,
                });
            }
        }
        ReceiverKind::Unsupported => return None,
    }
    let mut fx = LinkingEffects::default();
    fx.tag(collection, recalc::ID_RECALC_HIERARCHY);
    fx.tag(receiver.handle, recalc::ID_RECALC_SHADING);
    fx.relations_update = true;
    Some(fx)
}

/// `BKE_light_linking_add_receiver_to_collection`.
pub fn add_receiver_to_collection(
    store: &mut Store,
    collection: IdHandle,
    receiver: &ReceiverInfo,
    link_state: LinkState,
) -> Option<LinkingEffects> {
    add_receiver_inner(store, collection, receiver, link_state, false)
}

fn move_entry<T>(list: &mut Vec<T>, from: usize, to: usize) {
    if from == to {
        return;
    }
    let entry = list.remove(from);
    list.insert(to, entry);
}

/// Ordering helpers. The flattened outliner list shows child collections
/// and objects in separate runs, so "before an object" for a collection
/// (and vice versa) degrades to the end/start of its own run — the same
/// compromises the original makes.
fn order_receiver(
    store: &mut Store,
    collection: IdHandle,
    receiver: &ReceiverInfo,
    anchor: &ReceiverInfo,
    after: bool,
) {
    let Some(coll) = store.collections.get_mut(&collection) else {
        return;
    };
    match receiver.kind {
        ReceiverKind::Collection => {
            let Some(from) = coll.children.iter().position(|e| e.collection == receiver.handle)
            else {
                return;
            };
            if anchor.kind != ReceiverKind::Collection {
                let last = coll.children.len() - 1;
                move_entry(&mut coll.children, from, last);
                return;
            }
            let Some(anchor_pos) =
                coll.children.iter().position(|e| e.collection == anchor.handle)
            else {
                return;
            };
            // Removing `from` shifts the anchor when it sat after it.
            let mut target = if after { anchor_pos + 1 } else { anchor_pos };
            if from < target {
                target -= 1;
            }
            move_entry(&mut coll.children, from, target);
        }
        ReceiverKind::Object => {
            let Some(from) = coll.objects.iter().position(|e| e.object == receiver.handle)
            else {
                return;
            };
            if anchor.kind != ReceiverKind::Object {
                move_entry(&mut coll.objects, from, 0);
                return;
            }
            let Some(anchor_pos) = coll.objects.iter().position(|e| e.object == anchor.handle)
            else {
                return;
            };
            let mut target = if after { anchor_pos + 1 } else { anchor_pos };
            if from < target {
                target -= 1;
            }
            move_entry(&mut coll.objects, from, target);
        }
        ReceiverKind::Unsupported => {}
    }
}

/// `BKE_light_linking_add_receiver_to_collection_before`. Unlike the plain
/// add, ordering variants accept all objects (no geometry gate).
pub fn add_receiver_to_collection_before(
    store: &mut Store,
    collection: IdHandle,
    receiver: &ReceiverInfo,
    before: &ReceiverInfo,
    link_state: LinkState,
) -> Option<LinkingEffects> {
    let fx = add_receiver_inner(store, collection, receiver, link_state, true);
    order_receiver(store, collection, receiver, before, false);
    fx
}

/// `BKE_light_linking_add_receiver_to_collection_after`.
pub fn add_receiver_to_collection_after(
    store: &mut Store,
    collection: IdHandle,
    receiver: &ReceiverInfo,
    after: &ReceiverInfo,
    link_state: LinkState,
) -> Option<LinkingEffects> {
    let fx = add_receiver_inner(store, collection, receiver, link_state, true);
    order_receiver(store, collection, receiver, after, true);
    fx
}

/// `BKE_light_linking_unlink_id_from_collection`. On unsupported IDs the
/// original reports an error naming both IDs; that message is the `Err`.
pub fn unlink_id_from_collection(
    store: &mut Store,
    collection: IdHandle,
    id: &ReceiverInfo,
    id_name: &str,
) -> Result<LinkingEffects, String> {
    let coll_name = store
        .collections
        .get(&collection)
        .map(|c| c.name.clone())
        .unwrap_or_default();
    let coll = store
        .collections
        .get_mut(&collection)
        .ok_or_else(|| format!("unknown collection {collection}"))?;
    match id.kind {
        ReceiverKind::Object => {
            coll.objects.retain(|e| e.object != id.handle);
        }
        ReceiverKind::Collection => {
            coll.children.retain(|e| e.collection != id.handle);
        }
        ReceiverKind::Unsupported => {
            return Err(format!(
                "Cannot unlink unsupported '{id_name}' from light linking collection '{coll_name}'"
            ));
        }
    }
    let mut fx = LinkingEffects::default();
    fx.tag(collection, recalc::ID_RECALC_HIERARCHY);
    if id.kind == ReceiverKind::Object {
        fx.tag(collection, recalc::ID_RECALC_SYNC_TO_EVAL);
    }
    fx.relations_update = true;
    Ok(fx)
}

/// `BKE_light_linking_link_receiver_to_emitter`: create the linking
/// collection on first use, then add the receiver.
pub fn link_receiver_to_emitter(
    store: &mut Store,
    emitter: &mut EmitterObject,
    receiver: &ReceiverInfo,
    link_type: LightLinkingType,
    link_state: LinkState,
) -> Option<LinkingEffects> {
    if !receiver.can_receive() {
        return None;
    }
    let mut fx = LinkingEffects::default();
    let collection = match collection_get(emitter, link_type) {
        Some(existing) => existing,
        None => {
            let (handle, new_fx) = collection_new(store, emitter, link_type);
            fx.tags.extend(new_fx.tags);
            fx.relations_update |= new_fx.relations_update;
            handle
        }
    };
    if let Some(add_fx) = add_receiver_to_collection(store, collection, receiver, link_state) {
        fx.tags.extend(add_fx.tags);
        fx.relations_update |= add_fx.relations_update;
    }
    Some(fx)
}

/// A view-layer base: an object plus its selection flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Base {
    pub object: IdHandle,
    pub flag: i32,
}

/// `BKE_light_linking_select_receivers_of_emitter`: deselect everything
/// except the emitter, then select direct object receivers that have a
/// base in the view layer. Returns the scene tag effect, if any.
pub fn select_receivers_of_emitter(
    store: &Store,
    scene: IdHandle,
    bases: &mut [Base],
    emitter: &EmitterObject,
    link_type: LightLinkingType,
) -> Option<LinkingEffects> {
    let collection = collection_get(emitter, link_type)?;
    for base in bases.iter_mut() {
        if base.object != emitter.handle {
            base.flag &= !BASE_SELECTED;
        }
    }
    if let Some(coll) = store.collections.get(&collection) {
        for entry in &coll.objects {
            if let Some(base) = bases.iter_mut().find(|b| b.object == entry.object) {
                base.flag |= BASE_SELECTED;
            }
        }
    }
    let mut fx = LinkingEffects::default();
    fx.tag(scene, recalc::ID_RECALC_SELECT);
    Some(fx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign_refcounts_and_frees_when_empty() {
        let mut store = Store::new();
        let coll = store.add_collection("Receivers");
        let mut emitter = EmitterObject::new(100, "Lamp");
        collection_assign(&mut store, &mut emitter, Some(coll), LightLinkingType::Receiver);
        assert_eq!(store.user_count(coll), 1);
        assert!(emitter.light_linking.is_some());
        collection_assign(&mut store, &mut emitter, None, LightLinkingType::Receiver);
        assert_eq!(store.user_count(coll), 0);
        // Both slots empty: linking state freed.
        assert!(emitter.light_linking.is_none());
    }

    #[test]
    fn copy_and_delete_refcounts() {
        let mut store = Store::new();
        let mut src = EmitterObject::new(1, "Src");
        let (coll, _) = collection_new(&mut store, &mut src, LightLinkingType::Blocker);
        assert_eq!(store.collections[&coll].name, "Shadow Linking for Src");
        assert_eq!(store.user_count(coll), 1);
        let mut dst = EmitterObject::new(2, "Dst");
        copy(&mut store, &mut dst, &src, 0);
        assert_eq!(store.user_count(coll), 2);
        delete(&mut store, &mut dst, 0);
        assert_eq!(store.user_count(coll), 1);
        assert!(dst.light_linking.is_none());
        // No-refcount copy/delete leaves counts alone.
        let mut dst2 = EmitterObject::new(3, "Dst2");
        copy(&mut store, &mut dst2, &src, LIB_ID_CREATE_NO_USER_REFCOUNT);
        delete(&mut store, &mut dst2, LIB_ID_CREATE_NO_USER_REFCOUNT);
        assert_eq!(store.user_count(coll), 1);
    }

    #[test]
    fn add_receiver_gates_and_state_updates() {
        let mut store = Store::new();
        let coll = store.add_collection("C");
        let mut no_geom = ReceiverInfo::object(10);
        no_geom.has_geometry_component = false;
        assert!(add_receiver_to_collection(&mut store, coll, &no_geom, LinkState::Include).is_none());
        let ob = ReceiverInfo::object(11);
        assert!(add_receiver_to_collection(&mut store, coll, &ob, LinkState::Include).is_some());
        // Re-adding updates the state in place, no duplicate entry.
        add_receiver_to_collection(&mut store, coll, &ob, LinkState::Exclude);
        let entries = &store.collections[&coll].objects;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].link_state, LinkState::Exclude);
        // Empty instancing a geometry-less collection is rejected...
        let mut empty = ReceiverInfo::object(12);
        empty.object_type = OB_EMPTY;
        empty.instance_collection = Some(99);
        empty.has_geometry_component = false;
        empty.instance_contains_geometry = false;
        assert!(add_receiver_to_collection(&mut store, coll, &empty, LinkState::Include).is_none());
        // ...but accepted once the instanced collection has geometry.
        empty.instance_contains_geometry = true;
        assert!(add_receiver_to_collection(&mut store, coll, &empty, LinkState::Include).is_some());
    }

    #[test]
    fn ordering_before_after_and_cross_kind() {
        let mut store = Store::new();
        let coll = store.add_collection("C");
        for h in [1, 2, 3] {
            add_receiver_to_collection(&mut store, coll, &ReceiverInfo::object(h), LinkState::Include);
        }
        let order = |store: &Store| {
            store.collections[&coll].objects.iter().map(|e| e.object).collect::<Vec<_>>()
        };
        add_receiver_to_collection_before(
            &mut store, coll, &ReceiverInfo::object(3), &ReceiverInfo::object(1), LinkState::Include,
        );
        assert_eq!(order(&store), vec![3, 1, 2]);
        add_receiver_to_collection_after(
            &mut store, coll, &ReceiverInfo::object(3), &ReceiverInfo::object(2), LinkState::Include,
        );
        assert_eq!(order(&store), vec![1, 2, 3]);
        // Object before a collection anchor goes to the head of objects.
        add_receiver_to_collection_before(
            &mut store, coll, &ReceiverInfo::object(2), &ReceiverInfo::collection(50), LinkState::Include,
        );
        assert_eq!(order(&store), vec![2, 1, 3]);
        // Collection after an object anchor goes to the tail of children.
        for h in [50, 51] {
            add_receiver_to_collection(&mut store, coll, &ReceiverInfo::collection(h), LinkState::Include);
        }
        add_receiver_to_collection_after(
            &mut store, coll, &ReceiverInfo::collection(50), &ReceiverInfo::object(1), LinkState::Include,
        );
        let children: Vec<_> =
            store.collections[&coll].children.iter().map(|e| e.collection).collect();
        assert_eq!(children, vec![51, 50]);
    }

    #[test]
    fn link_receiver_creates_collection_once() {
        let mut store = Store::new();
        let mut emitter = EmitterObject::new(7, "Sun");
        link_receiver_to_emitter(
            &mut store, &mut emitter, &ReceiverInfo::object(8),
            LightLinkingType::Receiver, LinkState::Include,
        )
        .unwrap();
        let coll = collection_get(&emitter, LightLinkingType::Receiver).unwrap();
        assert_eq!(store.collections[&coll].name, "Light Linking for Sun");
        link_receiver_to_emitter(
            &mut store, &mut emitter, &ReceiverInfo::object(9),
            LightLinkingType::Receiver, LinkState::Exclude,
        )
        .unwrap();
        assert_eq!(collection_get(&emitter, LightLinkingType::Receiver), Some(coll));
        assert_eq!(store.collections[&coll].objects.len(), 2);
    }

    #[test]
    fn unlink_and_select_receivers() {
        let mut store = Store::new();
        let mut emitter = EmitterObject::new(7, "Sun");
        link_receiver_to_emitter(
            &mut store, &mut emitter, &ReceiverInfo::object(8),
            LightLinkingType::Receiver, LinkState::Include,
        )
        .unwrap();
        let coll = collection_get(&emitter, LightLinkingType::Receiver).unwrap();
        let mut bases = vec![
            Base { object: 7, flag: BASE_SELECTED },
            Base { object: 8, flag: 0 },
            Base { object: 9, flag: BASE_SELECTED },
        ];
        select_receivers_of_emitter(&store, 42, &mut bases, &emitter, LightLinkingType::Receiver);
        // Emitter stays selected, receiver selected, other deselected.
        assert_eq!(
            bases.iter().map(|b| b.flag & BASE_SELECTED != 0).collect::<Vec<_>>(),
            vec![true, true, false]
        );
        let fx = unlink_id_from_collection(&mut store, coll, &ReceiverInfo::object(8), "Cube")
            .unwrap();
        assert!(store.collections[&coll].objects.is_empty());
        assert!(fx.relations_update);
        let mut unsupported = ReceiverInfo::object(8);
        unsupported.kind = ReceiverKind::Unsupported;
        assert!(unlink_id_from_collection(&mut store, coll, &unsupported, "Mat").is_err());
    }
}
