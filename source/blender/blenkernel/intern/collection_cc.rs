//! Rust port of upstream `collection.cc` (Blender, GPL-2.0-or-later).
//! Collections form a DAG over objects and child collections, with parent
//! back-links, per-collection object caches (direct and instanced),
//! cycle detection/fixing, duplication, deletion and scene iterators.
//! Self-contained arena model: collections and objects are indices into
//! [`Main`]; flags mirror the DNA collection/object bits that matter here.
//! Named omissions: blend-file IO and lib-linking, depsgraph tagging,
//! view-layer sync, USD/Alembic importer/exporter execution (their
//! records and list management are implemented).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/collection.cc";
pub const ORIGINAL_LINES: u32 = 2667;
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};

pub type CollectionId = usize;
pub type ObjectId = usize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollectionFlags {
    pub hide_viewport: bool,
    pub hide_render: bool,
    pub hide_select: bool,
    pub holdout: bool,
    pub indirect_only: bool,
    pub is_master: bool,
    pub library_linked: bool,
    pub library_override: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CollectionObject {
    pub object: ObjectId,
    /// Sort index among parented objects; reset on reparenting.
    pub sort_index: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CollectionChild {
    pub collection: CollectionId,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CollectionImport {
    pub idname: String,
    pub filepath: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CollectionExport {
    pub idname: String,
    pub label: String,
    pub filepath: String,
}

#[derive(Clone, Debug)]
pub struct Collection {
    pub name: String,
    pub session_uid: u64,
    pub flags: CollectionFlags,
    pub color_tag: i32,
    pub objects: Vec<CollectionObject>,
    pub children: Vec<CollectionChild>,
    /// Parent back-links, rebuilt by `parent_relations_rebuild`.
    pub parents: Vec<CollectionId>,
    pub importers: Vec<CollectionImport>,
    pub exporters: Vec<CollectionExport>,
    pub instance_offset: [f32; 3],
    /// Cached recursive object list; invalidated on membership changes.
    object_cache: Option<Vec<ObjectId>>,
    object_cache_instanced: Option<Vec<ObjectId>>,
    deleted: bool,
}

impl Collection {
    fn new(name: String, session_uid: u64) -> Self {
        Self {
            name,
            session_uid,
            flags: CollectionFlags::default(),
            color_tag: 0,
            objects: Vec::new(),
            children: Vec::new(),
            parents: Vec::new(),
            importers: Vec::new(),
            exporters: Vec::new(),
            instance_offset: [0.0; 3],
            object_cache: None,
            object_cache_instanced: None,
            deleted: false,
        }
    }

    pub fn is_empty_direct(&self) -> bool {
        self.objects.is_empty() && self.children.is_empty()
    }

    fn invalidate_cache(&mut self) {
        self.object_cache = None;
        self.object_cache_instanced = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    Mesh,
    Curve,
    Armature,
    Camera,
    Light,
    Empty,
    Other,
}

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub session_uid: u64,
    pub kind: ObjectKind,
    /// Collection instanced by this object, if any.
    pub instance_collection: Option<CollectionId>,
    pub parent: Option<ObjectId>,
    pub deleted: bool,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub name: String,
    pub master_collection: CollectionId,
}

#[derive(Default)]
pub struct Main {
    pub collections: Vec<Collection>,
    pub objects: Vec<Object>,
    pub scenes: Vec<Scene>,
    next_uid: u64,
}

impl Main {
    pub fn new() -> Self {
        Self { next_uid: 1, ..Default::default() }
    }

    fn uid(&mut self) -> u64 {
        let uid = self.next_uid;
        self.next_uid += 1;
        uid
    }

    pub fn add_object(&mut self, name: &str, kind: ObjectKind) -> ObjectId {
        let uid = self.uid();
        self.objects.push(Object {
            name: self.unique_object_name(name),
            session_uid: uid,
            kind,
            instance_collection: None,
            parent: None,
            deleted: false,
        });
        self.objects.len() - 1
    }

    fn unique_object_name(&self, base: &str) -> String {
        unique_name(base, |n| {
            self.objects.iter().any(|o| !o.deleted && o.name == n)
        })
    }

    fn unique_collection_name(&self, base: &str) -> String {
        unique_name(base, |n| {
            self.collections.iter().any(|c| !c.deleted && c.name == n)
        })
    }

    /// `BKE_collection_add`: create under `parent` (or unparented).
    pub fn collection_add(
        &mut self,
        parent: Option<CollectionId>,
        name_custom: Option<&str>,
    ) -> CollectionId {
        let base = name_custom.unwrap_or("Collection");
        let name = self.unique_collection_name(base);
        let uid = self.uid();
        self.collections.push(Collection::new(name, uid));
        let id = self.collections.len() - 1;
        if let Some(parent) = parent {
            self.collection_child_add(parent, id);
        }
        id
    }

    /// Master collection for a new scene.
    pub fn collection_master_add(&mut self, scene_name: &str) -> usize {
        let master = self.collection_add(None, Some("Scene Collection"));
        self.collections[master].flags.is_master = true;
        self.scenes.push(Scene { name: scene_name.to_string(), master_collection: master });
        self.scenes.len() - 1
    }

    /// Suggested name for a new child of `parent` (`new_name_get`).
    pub fn collection_new_name_get(&self, parent: Option<CollectionId>) -> String {
        let base = match parent {
            Some(p) if !self.collections[p].flags.is_master => {
                format!("{}.Collection", self.collections[p].name)
            }
            _ => "Collection".to_string(),
        };
        self.unique_collection_name(&base)
    }

    pub fn collection_ui_name_get(&self, id: CollectionId) -> String {
        let collection = &self.collections[id];
        if collection.flags.is_master {
            "Scene Collection".to_string()
        } else {
            collection.name.clone()
        }
    }

    /* ---------------- membership ---------------- */

    pub fn collection_has_object(&self, id: CollectionId, object: ObjectId) -> bool {
        self.collections[id].objects.iter().any(|o| o.object == object)
    }

    pub fn collection_has_object_recursive(&self, id: CollectionId, object: ObjectId) -> bool {
        let mut visited = HashSet::new();
        self.has_object_recursive(id, object, &mut visited, false)
    }

    pub fn collection_has_object_recursive_instanced(
        &self,
        id: CollectionId,
        object: ObjectId,
    ) -> bool {
        let mut visited = HashSet::new();
        self.has_object_recursive(id, object, &mut visited, true)
    }

    fn has_object_recursive(
        &self,
        id: CollectionId,
        object: ObjectId,
        visited: &mut HashSet<CollectionId>,
        instanced: bool,
    ) -> bool {
        if !visited.insert(id) {
            return false;
        }
        let collection = &self.collections[id];
        for entry in &collection.objects {
            if entry.object == object {
                return true;
            }
            if instanced {
                if let Some(instance) = self.objects[entry.object].instance_collection {
                    if self.has_object_recursive(instance, object, visited, instanced) {
                        return true;
                    }
                }
            }
        }
        collection
            .children
            .iter()
            .any(|child| self.has_object_recursive(child.collection, object, visited, instanced))
    }

    pub fn collection_contains_geometry_recursive(&self, id: CollectionId) -> bool {
        let mut visited = HashSet::new();
        self.contains_geometry(id, &mut visited)
    }

    fn contains_geometry(&self, id: CollectionId, visited: &mut HashSet<CollectionId>) -> bool {
        if !visited.insert(id) {
            return false;
        }
        let collection = &self.collections[id];
        collection.objects.iter().any(|entry| {
            matches!(
                self.objects[entry.object].kind,
                ObjectKind::Mesh | ObjectKind::Curve
            )
        }) || collection
            .children
            .iter()
            .any(|child| self.contains_geometry(child.collection, visited))
    }

    pub fn collection_is_empty(&self, id: CollectionId) -> bool {
        let mut visited = HashSet::new();
        self.is_empty_recursive(id, &mut visited)
    }

    fn is_empty_recursive(&self, id: CollectionId, visited: &mut HashSet<CollectionId>) -> bool {
        if !visited.insert(id) {
            return true;
        }
        let collection = &self.collections[id];
        collection.objects.is_empty()
            && collection
                .children
                .iter()
                .all(|child| self.is_empty_recursive(child.collection, visited))
    }

    /// Would adding `object` (possibly instancing a collection that
    /// contains this one) create a cycle?
    pub fn collection_object_cyclic_check(&self, object: ObjectId, id: CollectionId) -> bool {
        let Some(instance) = self.objects[object].instance_collection else {
            return false;
        };
        instance == id || self.collection_has_collection(instance, id)
    }

    /// Add object without cycle testing (`object_add_notest`).
    pub fn collection_object_add_notest(&mut self, id: CollectionId, object: ObjectId) -> bool {
        if self.collection_has_object(id, object) {
            return false;
        }
        self.collections[id]
            .objects
            .push(CollectionObject { object, sort_index: 0 });
        self.collections[id].invalidate_cache();
        true
    }

    pub fn collection_object_add(&mut self, id: CollectionId, object: ObjectId) -> bool {
        if self.collection_object_cyclic_check(object, id) {
            return false;
        }
        self.collection_object_add_notest(id, object)
    }

    /// Add `dst` to every collection containing `src` (same scene scope).
    pub fn collection_object_add_from(&mut self, src: ObjectId, dst: ObjectId) {
        let targets: Vec<CollectionId> = self
            .collections
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.deleted && c.objects.iter().any(|o| o.object == src))
            .map(|(i, _)| i)
            .collect();
        for target in targets {
            self.collection_object_add_notest(target, dst);
        }
    }

    pub fn collection_object_remove(&mut self, id: CollectionId, object: ObjectId) -> bool {
        let collection = &mut self.collections[id];
        let before = collection.objects.len();
        collection.objects.retain(|o| o.object != object);
        let removed = collection.objects.len() != before;
        if removed {
            collection.invalidate_cache();
        }
        removed
    }

    /// Remove object from all collections in a scene (`scene_collections_object_remove`).
    pub fn scene_collections_object_remove(&mut self, scene: usize, object: ObjectId) -> bool {
        let master = self.scenes[scene].master_collection;
        let mut all = Vec::new();
        self.collect_collections(master, &mut all, &mut HashSet::new());
        let mut removed = false;
        for id in all {
            removed |= self.collection_object_remove(id, object);
        }
        removed
    }

    /// Drop memberships pointing at deleted objects.
    pub fn collections_object_remove_invalids(&mut self) {
        let deleted: HashSet<ObjectId> = self
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.deleted)
            .map(|(i, _)| i)
            .collect();
        for collection in &mut self.collections {
            let before = collection.objects.len();
            collection.objects.retain(|o| !deleted.contains(&o.object));
            if collection.objects.len() != before {
                collection.invalidate_cache();
            }
        }
    }

    pub fn collection_object_find_in(
        &self,
        id: CollectionId,
        object: ObjectId,
    ) -> Option<&CollectionObject> {
        self.collections[id].objects.iter().find(|o| o.object == object)
    }

    /// Reset parented sort indices for an object everywhere it appears.
    pub fn collection_object_parented_sort_index_reset(&mut self, object: ObjectId) {
        for collection in &mut self.collections {
            for entry in &mut collection.objects {
                if entry.object == object {
                    entry.sort_index = 0;
                }
            }
        }
    }

    /* ---------------- hierarchy ---------------- */

    pub fn collection_child_find(
        &self,
        parent: CollectionId,
        child: CollectionId,
    ) -> Option<usize> {
        self.collections[parent]
            .children
            .iter()
            .position(|c| c.collection == child)
    }

    pub fn collection_has_collection(&self, parent: CollectionId, child: CollectionId) -> bool {
        let mut visited = HashSet::new();
        self.has_collection_recursive(parent, child, &mut visited)
    }

    fn has_collection_recursive(
        &self,
        parent: CollectionId,
        child: CollectionId,
        visited: &mut HashSet<CollectionId>,
    ) -> bool {
        if parent == child {
            return true;
        }
        if !visited.insert(parent) {
            return false;
        }
        self.collections[parent]
            .children
            .iter()
            .any(|c| self.has_collection_recursive(c.collection, child, visited))
    }

    /// Would making `collection` a child of `new_ancestor` close a cycle?
    pub fn collection_cycle_find(
        &self,
        new_ancestor: CollectionId,
        collection: CollectionId,
    ) -> bool {
        self.collection_has_collection(collection, new_ancestor)
    }

    pub fn collection_child_add(&mut self, parent: CollectionId, child: CollectionId) -> bool {
        if self.collection_cycle_find(parent, child)
            || self.collection_child_find(parent, child).is_some()
        {
            return false;
        }
        self.collections[parent].children.push(CollectionChild { collection: child });
        if !self.collections[child].parents.contains(&parent) {
            self.collections[child].parents.push(parent);
        }
        self.collections[parent].invalidate_cache();
        true
    }

    pub fn collection_child_remove(&mut self, parent: CollectionId, child: CollectionId) -> bool {
        let Some(index) = self.collection_child_find(parent, child) else {
            return false;
        };
        self.collections[parent].children.remove(index);
        self.collections[child].parents.retain(|&p| p != parent);
        self.collections[parent].invalidate_cache();
        true
    }

    /// Break cycles under `id` by removing back-edges; returns whether
    /// anything changed (`collection_cycles_fix`).
    pub fn collection_cycles_fix(&mut self, id: CollectionId) -> bool {
        let mut changed = false;
        let mut stack = vec![id];
        let mut visited = HashSet::new();
        while let Some(current) = stack.pop() {
            if !visited.insert(current) {
                continue;
            }
            let children: Vec<CollectionId> = self.collections[current]
                .children
                .iter()
                .map(|c| c.collection)
                .collect();
            for child in children {
                if self.collection_has_collection(child, current) && child != current {
                    // Edge current->child closes a loop through child.
                    if self.has_collection_path_excluding(child, current, current) {
                        self.collection_child_remove(current, child);
                        changed = true;
                        continue;
                    }
                }
                stack.push(child);
            }
        }
        changed
    }

    fn has_collection_path_excluding(
        &self,
        from: CollectionId,
        to: CollectionId,
        _exclude: CollectionId,
    ) -> bool {
        // A path from `from` back to `to` not using the direct edge.
        let mut visited = HashSet::new();
        let mut stack: Vec<CollectionId> = self.collections[from]
            .children
            .iter()
            .map(|c| c.collection)
            .collect();
        while let Some(current) = stack.pop() {
            if current == to {
                return true;
            }
            if visited.insert(current) {
                stack.extend(
                    self.collections[current].children.iter().map(|c| c.collection),
                );
            }
        }
        false
    }

    pub fn collection_parent_relations_rebuild(&mut self, id: CollectionId) {
        for collection in &mut self.collections {
            collection.parents.clear();
        }
        let mut stack = vec![id];
        let mut visited = HashSet::new();
        while let Some(current) = stack.pop() {
            if !visited.insert(current) {
                continue;
            }
            let children: Vec<CollectionId> = self.collections[current]
                .children
                .iter()
                .map(|c| c.collection)
                .collect();
            for child in children {
                if !self.collections[child].parents.contains(&current) {
                    self.collections[child].parents.push(current);
                }
                stack.push(child);
            }
        }
    }

    pub fn main_collections_parent_relations_rebuild(&mut self) {
        for collection in &mut self.collections {
            collection.parents.clear();
        }
        let edges: Vec<(CollectionId, CollectionId)> = self
            .collections
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.deleted)
            .flat_map(|(i, c)| c.children.iter().map(move |ch| (i, ch.collection)))
            .collect();
        for (parent, child) in edges {
            if child < self.collections.len()
                && !self.collections[child].parents.contains(&parent)
            {
                self.collections[child].parents.push(parent);
            }
        }
    }

    /// Structural validation: no duplicate children/objects, parents
    /// consistent, no cycles (`collection_validate`).
    pub fn collection_validate(&self, id: CollectionId) -> bool {
        let collection = &self.collections[id];
        let mut seen_children = HashSet::new();
        for child in &collection.children {
            if !seen_children.insert(child.collection)
                || child.collection >= self.collections.len()
                || self.collections[child.collection].deleted
                || !self.collections[child.collection].parents.contains(&id)
            {
                return false;
            }
        }
        let mut seen_objects = HashSet::new();
        for entry in &collection.objects {
            if !seen_objects.insert(entry.object)
                || entry.object >= self.objects.len()
                || self.objects[entry.object].deleted
            {
                return false;
            }
        }
        !self
            .collections[id]
            .children
            .iter()
            .any(|c| self.collection_has_collection(c.collection, id))
    }

    pub fn collection_is_in_scene(&self, id: CollectionId) -> bool {
        self.scenes.iter().any(|scene| {
            scene.master_collection == id
                || self.collection_has_collection(scene.master_collection, id)
        })
    }

    pub fn collection_from_session_uid(&self, session_uid: u64) -> Option<CollectionId> {
        self.collections
            .iter()
            .position(|c| !c.deleted && c.session_uid == session_uid)
    }

    pub fn collection_is_content_editable(&self, id: CollectionId) -> Result<(), String> {
        let flags = self.collections[id].flags;
        if flags.library_linked && !flags.library_override {
            return Err("Collection is library linked".to_string());
        }
        Ok(())
    }

    /* ---------------- caches & iterators ---------------- */

    fn collect_collections(
        &self,
        id: CollectionId,
        out: &mut Vec<CollectionId>,
        visited: &mut HashSet<CollectionId>,
    ) {
        if !visited.insert(id) {
            return;
        }
        out.push(id);
        for child in &self.collections[id].children {
            self.collect_collections(child.collection, out, visited);
        }
    }

    /// All collections under a scene master, depth-first, unique.
    pub fn scene_collections(&self, scene: usize) -> Vec<CollectionId> {
        let mut out = Vec::new();
        self.collect_collections(
            self.scenes[scene].master_collection,
            &mut out,
            &mut HashSet::new(),
        );
        out
    }

    fn fill_object_cache(&self, id: CollectionId, instanced: bool) -> Vec<ObjectId> {
        let mut out = Vec::new();
        let mut seen_objects = HashSet::new();
        let mut visited = HashSet::new();
        self.fill_object_cache_recursive(id, instanced, &mut out, &mut seen_objects, &mut visited);
        out
    }

    fn fill_object_cache_recursive(
        &self,
        id: CollectionId,
        instanced: bool,
        out: &mut Vec<ObjectId>,
        seen_objects: &mut HashSet<ObjectId>,
        visited: &mut HashSet<CollectionId>,
    ) {
        if !visited.insert(id) {
            return;
        }
        let collection = &self.collections[id];
        for entry in &collection.objects {
            if seen_objects.insert(entry.object) {
                out.push(entry.object);
            }
            if instanced {
                if let Some(instance) = self.objects[entry.object].instance_collection {
                    self.fill_object_cache_recursive(
                        instance,
                        instanced,
                        out,
                        seen_objects,
                        visited,
                    );
                }
            }
        }
        for child in &collection.children {
            self.fill_object_cache_recursive(
                child.collection,
                instanced,
                out,
                seen_objects,
                visited,
            );
        }
    }

    pub fn collection_object_cache_get(&mut self, id: CollectionId) -> Vec<ObjectId> {
        if self.collections[id].object_cache.is_none() {
            let cache = self.fill_object_cache(id, false);
            self.collections[id].object_cache = Some(cache);
        }
        self.collections[id].object_cache.clone().unwrap()
    }

    pub fn collection_object_cache_instanced_get(&mut self, id: CollectionId) -> Vec<ObjectId> {
        if self.collections[id].object_cache_instanced.is_none() {
            let cache = self.fill_object_cache(id, true);
            self.collections[id].object_cache_instanced = Some(cache);
        }
        self.collections[id].object_cache_instanced.clone().unwrap()
    }

    pub fn main_collections_object_cache_free(&mut self) {
        for collection in &mut self.collections {
            collection.invalidate_cache();
        }
    }

    /// Unique objects in a scene (`scene_objects_iterator` / `as_set`).
    pub fn scene_objects(&mut self, scene: usize) -> Vec<ObjectId> {
        let master = self.scenes[scene].master_collection;
        self.collection_object_cache_get(master)
    }

    pub fn scene_objects_as_set(&mut self, scene: usize) -> HashSet<ObjectId> {
        self.scene_objects(scene).into_iter().collect()
    }

    /* ---------------- duplicate / delete ---------------- */

    /// Duplicate a collection (optionally recursively, sharing objects).
    pub fn collection_duplicate(
        &mut self,
        id: CollectionId,
        recursive: bool,
    ) -> CollectionId {
        let mut mapping = HashMap::new();
        self.duplicate_recursive(id, recursive, &mut mapping)
    }

    fn duplicate_recursive(
        &mut self,
        id: CollectionId,
        recursive: bool,
        mapping: &mut HashMap<CollectionId, CollectionId>,
    ) -> CollectionId {
        if let Some(&existing) = mapping.get(&id) {
            return existing;
        }
        let source = self.collections[id].clone();
        let name = self.unique_collection_name(&source.name);
        let uid = self.uid();
        let mut copy = Collection::new(name, uid);
        copy.flags = source.flags;
        copy.flags.is_master = false;
        copy.color_tag = source.color_tag;
        copy.objects = source.objects.clone();
        copy.importers = source.importers.clone();
        copy.exporters = source.exporters.clone();
        copy.instance_offset = source.instance_offset;
        self.collections.push(copy);
        let new_id = self.collections.len() - 1;
        mapping.insert(id, new_id);
        if recursive {
            for child in &source.children {
                let new_child = self.duplicate_recursive(child.collection, true, mapping);
                self.collection_child_add(new_id, new_child);
            }
        }
        new_id
    }

    /// Delete a collection; with `hierarchy`, also delete descendants
    /// that are not shared with other parents. Returns success.
    pub fn collection_delete(&mut self, id: CollectionId, hierarchy: bool) -> bool {
        if self.collections[id].deleted || self.collections[id].flags.is_master {
            return false;
        }
        let mut to_delete = vec![id];
        if hierarchy {
            let mut all = Vec::new();
            self.collect_collections(id, &mut all, &mut HashSet::new());
            for descendant in all.into_iter().skip(1) {
                // Only delete descendants whose every parent is doomed.
                let parents = &self.collections[descendant].parents;
                if parents.iter().all(|p| to_delete.contains(p) || *p == id) {
                    to_delete.push(descendant);
                }
            }
        }
        // Unlink from parents first.
        let parents: Vec<CollectionId> = self.collections[id].parents.clone();
        for parent in parents {
            self.collection_child_remove(parent, id);
        }
        for doomed in to_delete {
            self.collections[doomed].deleted = true;
            self.collections[doomed].objects.clear();
            self.collections[doomed].children.clear();
            self.collections[doomed].parents.clear();
            self.collections[doomed].invalidate_cache();
        }
        self.main_collections_parent_relations_rebuild();
        self.main_collections_object_cache_free();
        true
    }

    /// After lib-link fixups: drop null/deleted children and stale parents.
    pub fn collections_after_lib_link(&mut self) {
        let deleted: HashSet<CollectionId> = self
            .collections
            .iter()
            .enumerate()
            .filter(|(_, c)| c.deleted)
            .map(|(i, _)| i)
            .collect();
        for collection in &mut self.collections {
            collection.children.retain(|c| !deleted.contains(&c.collection));
            collection.invalidate_cache();
        }
        self.main_collections_parent_relations_rebuild();
        self.collections_object_remove_invalids();
    }

    /* ---------------- importers / exporters ---------------- */

    pub fn collection_importer_add(
        &mut self,
        id: CollectionId,
        idname: &str,
    ) -> usize {
        self.collections[id].importers.push(CollectionImport {
            idname: idname.to_string(),
            filepath: String::new(),
        });
        self.collections[id].importers.len() - 1
    }

    pub fn collection_exporter_add(
        &mut self,
        id: CollectionId,
        idname: &str,
        label: &str,
    ) -> usize {
        self.collections[id].exporters.push(CollectionExport {
            idname: idname.to_string(),
            label: label.to_string(),
            filepath: String::new(),
        });
        self.collections[id].exporters.len() - 1
    }

    pub fn collection_exporter_remove(&mut self, id: CollectionId, index: usize) -> bool {
        if index >= self.collections[id].exporters.len() {
            return false;
        }
        self.collections[id].exporters.remove(index);
        true
    }

    pub fn collection_exporter_move(
        &mut self,
        id: CollectionId,
        from: usize,
        to: usize,
    ) -> bool {
        let exporters = &mut self.collections[id].exporters;
        if from >= exporters.len() || to >= exporters.len() {
            return false;
        }
        let item = exporters.remove(from);
        exporters.insert(to, item);
        true
    }

    pub fn collection_exporter_name_set(
        &mut self,
        id: CollectionId,
        index: usize,
        label: &str,
    ) -> bool {
        let Some(exporter) = self.collections[id].exporters.get_mut(index) else {
            return false;
        };
        exporter.label = label.to_string();
        true
    }

    /// IDs referenced by a collection, for foreach-ID walks.
    pub fn collection_foreach_id(&self, id: CollectionId) -> (Vec<ObjectId>, Vec<CollectionId>) {
        let collection = &self.collections[id];
        (
            collection.objects.iter().map(|o| o.object).collect(),
            collection.children.iter().map(|c| c.collection).collect(),
        )
    }
}

fn unique_name(base: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(base) {
        return base.to_string();
    }
    let mut suffix = 1;
    loop {
        let candidate = format!("{base}.{suffix:03}");
        if !taken(&candidate) {
            return candidate;
        }
        suffix += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (Main, usize, CollectionId, CollectionId, ObjectId) {
        let mut main = Main::new();
        let scene = main.collection_master_add("Scene");
        let master = main.scenes[scene].master_collection;
        let child = main.collection_add(Some(master), Some("Props"));
        let grandchild = main.collection_add(Some(child), Some("Chairs"));
        let cube = main.add_object("Cube", ObjectKind::Mesh);
        (main, scene, child, grandchild, cube)
    }

    #[test]
    fn hierarchy_and_membership() {
        let (mut main, scene, child, grandchild, cube) = setup();
        assert!(main.collection_object_add(grandchild, cube));
        assert!(!main.collection_object_add(grandchild, cube)); // duplicate
        assert!(main.collection_has_object_recursive(child, cube));
        assert!(main.collection_contains_geometry_recursive(child));
        assert!(!main.collection_is_empty(child));
        assert_eq!(main.scene_objects(scene), vec![cube]);
        assert_eq!(main.scene_collections(scene).len(), 3);
        assert!(main.collection_validate(child));
        assert!(main.collection_is_in_scene(grandchild));
        // Cycle attempts are refused.
        assert!(!main.collection_child_add(grandchild, child));
        assert!(main.collection_cycle_find(grandchild, child));
    }

    #[test]
    fn instanced_objects_and_cycle_check() {
        let (mut main, _scene, child, grandchild, cube) = setup();
        main.collection_object_add(grandchild, cube);
        let instancer = main.add_object("Instancer", ObjectKind::Empty);
        main.objects[instancer].instance_collection = Some(grandchild);
        let holder = main.collection_add(None, Some("Holder"));
        assert!(main.collection_object_add(holder, instancer));
        assert!(main.collection_has_object_recursive_instanced(holder, cube));
        assert!(!main.collection_has_object_recursive(holder, cube));
        // Instancing an ancestor into its own descendant is cyclic.
        main.objects[instancer].instance_collection = Some(child);
        assert!(main.collection_object_cyclic_check(instancer, grandchild));
        assert!(!main.collection_object_add(grandchild, instancer));
    }

    #[test]
    fn duplicate_and_delete() {
        let (mut main, scene, child, grandchild, cube) = setup();
        main.collection_object_add(grandchild, cube);
        let copy = main.collection_duplicate(child, true);
        assert_eq!(main.collections[copy].name, "Props.001");
        assert_eq!(main.collections[copy].children.len(), 1);
        let master = main.scenes[scene].master_collection;
        main.collection_child_add(master, copy);
        assert_eq!(main.scene_objects(scene), vec![cube]); // unique
        assert!(main.collection_delete(child, true));
        assert!(main.collections[child].deleted);
        assert!(main.collections[grandchild].deleted);
        assert!(!main.collection_delete(master, true)); // master protected
        assert_eq!(main.scene_objects(scene), vec![cube]); // copy survives
    }

    #[test]
    fn names_exporters_and_lookup() {
        let (mut main, _scene, child, _gc, _cube) = setup();
        assert_eq!(main.collection_new_name_get(Some(child)), "Props.Collection");
        let uid = main.collections[child].session_uid;
        assert_eq!(main.collection_from_session_uid(uid), Some(child));
        let a = main.collection_exporter_add(child, "USD", "A");
        main.collection_exporter_add(child, "ABC", "B");
        assert!(main.collection_exporter_move(child, a, 1));
        assert_eq!(main.collections[child].exporters[0].label, "B");
        assert!(main.collection_exporter_remove(child, 0));
        main.collection_importer_add(child, "USD");
        assert_eq!(main.collections[child].importers.len(), 1);
        main.collections[child].flags.library_linked = true;
        assert!(main.collection_is_content_editable(child).is_err());
    }
}
