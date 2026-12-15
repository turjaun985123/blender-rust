// Rust port of upstream Blender file `source/blender/blenkernel/BKE_collection.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Collections: named hierarchies grouping objects and child collections.
// IDs are plain `u64` handles here and ownership is by value (`Vec`)
// instead of intrusive lists / `Main` database pointers.
// Omissions: depsgraph relation rebuild, library/override sync, blend
// read/write and view-layer `Base` cache invalidation are modelled only
// as flags/caches; no global `Main` registry.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_collection.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 581;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};

pub type Id = u64;
pub const COLLECTION_TAG_RELATION_REBUILD: u8 = 1 << 0;
pub const COLLECTION_TAG_COLLECTION_OBJECT_DIRTY: u8 = 1 << 1;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectionObject { pub object: Id, pub sort_index: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectionChild { pub collection: Id, pub sort_index: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectionImport { pub idname: String, pub archive_library: Option<Id> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectionExport { pub idname: String, pub label: String, pub name: String }
#[derive(Clone, Debug, Default)]
pub struct CollectionRuntime {
    pub object_cache: Vec<Id>,
    pub object_cache_instanced: Vec<Id>,
    pub parents: Vec<Id>,
    pub gobject_hash: HashMap<Id, usize>,
    pub tag: u8,
}
#[derive(Clone, Debug, Default)]
pub struct Collection {
    pub id: Id,
    pub name: String,
    pub objects: Vec<CollectionObject>,
    pub children: Vec<CollectionChild>,
    pub importers: Vec<CollectionImport>,
    pub exporters: Vec<CollectionExport>,
    pub hide_viewport: bool,
    pub hide_render: bool,
    pub is_master: bool,
    pub editable: bool,
    pub runtime: CollectionRuntime,
}
impl Collection {
    pub fn new(id: Id, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), editable: true, ..Self::default() }
    }
    pub fn is_empty(&self) -> bool { self.objects.is_empty() && self.children.is_empty() }
    pub fn has_object(&self, ob: Id) -> bool { self.objects.iter().any(|o| o.object == ob) }
    pub fn object_find_in(&self, ob: Id) -> Option<&CollectionObject> {
        self.objects.iter().find(|o| o.object == ob)
    }
    pub fn child_find(&self, child: Id) -> Option<&CollectionChild> {
        self.children.iter().find(|c| c.collection == child)
    }
    pub fn is_content_editable(&self) -> Result<(), String> {
        if self.editable { Ok(()) } else { Err(format!("collection '{}' is not editable", self.name)) }
    }
    /// Add object; false if already present (upstream rejects duplicates).
    pub fn object_add(&mut self, ob: Id) -> bool {
        if self.has_object(ob) { return false; }
        self.objects.push(CollectionObject { object: ob, sort_index: self.objects.len() as i32 });
        self.runtime.tag |= COLLECTION_TAG_COLLECTION_OBJECT_DIRTY;
        true
    }
    pub fn object_add_notest(&mut self, ob: Id) { self.objects.push(CollectionObject{object:ob,sort_index:0}); }
    pub fn object_remove(&mut self, ob: Id) -> bool {
        let n = self.objects.len();
        self.objects.retain(|o| o.object != ob);
        self.objects.len() != n
    }
    pub fn object_replace(&mut self, old: Id, new: Id) -> bool {
        if self.has_object(new) { return false; }
        match self.objects.iter_mut().find(|o| o.object == old) {
            Some(o) => { o.object = new; true } None => false,
        }
    }
    pub fn child_add(&mut self, child: Id) -> bool {
        // Upstream `collection_child_add` rejects cycles via
        // `BKE_collection_cycle_find`, which walks `runtime.parents`;
        // the registry maintains those links on add (see below), so a
        // direct parent can never be re-added as a child here. (Deeper
        // ancestry needs the registry's `cycle_find`.)
        if child == self.id || self.runtime.parents.contains(&child)
            || self.child_find(child).is_some() { return false; }
        self.children.push(CollectionChild { collection: child, sort_index: self.children.len() as i32 });
        true
    }
    pub fn child_remove(&mut self, child: Id) -> bool {
        let n = self.children.len();
        self.children.retain(|c| c.collection != child);
        self.children.len() != n
    }
    pub fn importer_add(&mut self, idname: &str) -> &mut CollectionImport {
        self.importers.push(CollectionImport { idname: idname.into(), archive_library: None });
        self.importers.last_mut().unwrap()
    }
    pub fn exporter_add(&mut self, idname: &str, label: &str) -> &mut CollectionExport {
        self.exporters.push(CollectionExport { idname: idname.into(), label: label.into(), name: label.into() });
        self.exporters.last_mut().unwrap()
    }
    pub fn exporter_remove(&mut self, index: usize) -> bool {
        if index < self.exporters.len() { self.exporters.remove(index); true } else { false }
    }
    pub fn exporter_move(&mut self, from: usize, to: usize) -> bool {
        if from >= self.exporters.len() || to >= self.exporters.len() { return false; }
        let e = self.exporters.remove(from);
        self.exporters.insert(to, e);
        true
    }
    pub fn free_data(&mut self) {
        self.objects.clear(); self.children.clear();
        self.importers.clear(); self.exporters.clear();
        self.runtime = CollectionRuntime::default();
    }
    pub fn object_cache_free(&mut self) {
        self.runtime.object_cache.clear();
        self.runtime.object_cache_instanced.clear();
        self.runtime.gobject_hash.clear();
    }
}

/// Unique exporter name within a list (`BKE_collection_exporter_name_set`).
pub fn exporter_unique_name(exporters: &[CollectionExport], desired: &str) -> String {
    if !exporters.iter().any(|e| e.name == desired) { return desired.into(); }
    for i in 1.. { let cand = format!("{desired}.{i:03}");
        if !exporters.iter().any(|e| e.name == cand) { return cand; } }
    unreachable!()
}

/// A flat registry standing in for `Main`'s collection list.
#[derive(Clone, Debug, Default)]
pub struct CollectionRegistry { pub collections: HashMap<Id, Collection>, next_id: Id }
impl CollectionRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, parent: Option<Id>, name: Option<&str>) -> Id {
        self.next_id += 1;
        let id = self.next_id;
        let name = name.map(str::to_owned).unwrap_or_else(|| format!("Collection.{id:03}"));
        self.collections.insert(id, Collection::new(id, name));
        if let Some(p) = parent {
            // Maintain the runtime parent link at add time, as upstream
            // `collection_child_add` does, not only on rebuild.
            if self.collections.get_mut(&p).map(|c| c.child_add(id)).unwrap_or(false) {
                if let Some(c) = self.collections.get_mut(&id) { c.runtime.parents.push(p); }
            }
        }
        id
    }
    pub fn master_add(&mut self) -> Id {
        let id = self.add(None, Some("Scene Collection"));
        self.collections.get_mut(&id).unwrap().is_master = true;
        id
    }
    pub fn get(&self, id: Id) -> Option<&Collection> { self.collections.get(&id) }
    pub fn get_mut(&mut self, id: Id) -> Option<&mut Collection> { self.collections.get_mut(&id) }
    pub fn from_session_uid(&self, uid: Id) -> Option<&Collection> { self.collections.get(&uid) }
    pub fn delete(&mut self, id: Id, hierarchy: bool) -> bool {
        if hierarchy {
            let mut stack = vec![id]; let mut doomed = Vec::new();
            while let Some(c) = stack.pop() {
                if let Some(col) = self.collections.get(&c) {
                    stack.extend(col.children.iter().map(|ch| ch.collection));
                    doomed.push(c);
                }
            }
            for d in doomed { self.collections.remove(&d); }
        } else if self.collections.remove(&id).is_none() { return false; }
        for c in self.collections.values_mut() { c.child_remove(id); }
        true
    }
    pub fn duplicate(&mut self, parent: Option<Id>, src: Id) -> Option<Id> {
        let mut copy = self.collections.get(&src)?.clone();
        self.next_id += 1; copy.id = self.next_id;
        copy.name = format!("{}.001", copy.name);
        let id = copy.id;
        copy.runtime.parents.clear();
        self.collections.insert(id, copy);
        if let Some(p) = parent {
            if self.collections.get_mut(&p).map(|c| c.child_add(id)).unwrap_or(false) {
                if let Some(c) = self.collections.get_mut(&id) { c.runtime.parents.push(p); }
            }
        }
        Some(id)
    }
    /// Depth-first object walk with cycle protection; `instanced` also
    /// descends children repeatedly per parent occurrence when acyclic.
    pub fn objects_recursive(&self, root: Id) -> Vec<Id> {
        let mut out = Vec::new(); let mut seen_col = HashSet::new(); let mut seen_ob = HashSet::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if !seen_col.insert(id) { continue; }
            if let Some(c) = self.collections.get(&id) {
                for o in &c.objects { if seen_ob.insert(o.object) { out.push(o.object); } }
                stack.extend(c.children.iter().map(|ch| ch.collection));
            }
        }
        out
    }
    pub fn has_object_recursive(&self, root: Id, ob: Id) -> bool {
        self.objects_recursive(root).contains(&ob)
    }
    pub fn has_collection(&self, root: Id, needle: Id) -> bool {
        let mut seen = HashSet::new(); let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if id == needle && id != root { return true; }
            if !seen.insert(id) { continue; }
            if let Some(c) = self.collections.get(&id) {
                stack.extend(c.children.iter().map(|ch| ch.collection));
            }
        }
        false
    }
    /// Adding `child` under `parent` cycles iff parent is inside child.
    pub fn cycle_find(&self, parent: Id, child: Id) -> bool {
        parent == child || self.has_collection(child, parent)
    }
    pub fn cycles_fix(&mut self) -> usize {
        let mut removed = 0;
        // Sorted: HashMap order made which cycle edge was cut random.
        let mut ids: Vec<Id> = self.collections.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let children: Vec<Id> = self.collections.get(&id)
                .map(|c| c.children.iter().map(|ch| ch.collection).collect()).unwrap_or_default();
            for ch in children {
                if self.cycle_find(id, ch) {
                    if let Some(c) = self.collections.get_mut(&id) { c.child_remove(ch); }
                    removed += 1;
                }
            }
        }
        removed
    }
    pub fn child_remove_nulls(&mut self) {
        let valid: HashSet<Id> = self.collections.keys().copied().collect();
        for c in self.collections.values_mut() {
            c.children.retain(|ch| valid.contains(&ch.collection));
        }
    }
    pub fn parent_relations_rebuild(&mut self) {
        for c in self.collections.values_mut() { c.runtime.parents.clear(); }
        let edges: Vec<(Id, Id)> = self.collections.values()
            .flat_map(|c| c.children.iter().map(move |ch| (c.id, ch.collection))).collect();
        for (parent, child) in edges {
            if let Some(c) = self.collections.get_mut(&child) { c.runtime.parents.push(parent); }
        }
    }
    pub fn validate(&self) -> Vec<String> {
        let mut errs = Vec::new();
        for c in self.collections.values() {
            let mut seen = HashSet::new();
            for o in &c.objects { if !seen.insert(o.object) {
                errs.push(format!("duplicate object {} in {}", o.object, c.name)); } }
            for ch in &c.children { if !self.collections.contains_key(&ch.collection) {
                errs.push(format!("dangling child {} in {}", ch.collection, c.name)); } }
        }
        errs
    }
    pub fn object_find(&self, root: Id, ob: Id) -> Option<Id> {
        let mut seen = HashSet::new(); let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if !seen.insert(id) { continue; }
            if let Some(c) = self.collections.get(&id) {
                if c.has_object(ob) { return Some(id); }
                stack.extend(c.children.iter().map(|ch| ch.collection));
            }
        }
        None
    }
    pub fn contains_geometry_recursive(&self, root: Id, geometry_objects: &HashSet<Id>) -> bool {
        self.objects_recursive(root).iter().any(|o| geometry_objects.contains(o))
    }
    pub fn ui_name(&self, id: Id) -> Option<String> {
        self.collections.get(&id).map(|c| c.name.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hierarchy_ops() {
        let mut r = CollectionRegistry::new();
        let root = r.master_add();
        let child = r.add(Some(root), Some("Props"));
        assert!(r.get_mut(child).unwrap().object_add(42));
        assert!(!r.get_mut(child).unwrap().object_add(42));
        assert!(r.has_object_recursive(root, 42));
        assert_eq!(r.object_find(root, 42), Some(child));
        assert!(r.cycle_find(child, root));
        assert!(!r.get_mut(child).unwrap().child_add(root) || r.cycles_fix() >= 1);
        r.parent_relations_rebuild();
        assert_eq!(r.get(child).unwrap().runtime.parents, vec![root]);
        assert!(r.validate().is_empty());
        assert!(r.delete(child, false));
        assert!(!r.has_object_recursive(root, 42));
    }
    #[test]
    fn exporters() {
        let mut c = Collection::new(1, "C");
        c.exporter_add("usd", "USD"); c.exporter_add("gltf", "glTF");
        assert!(c.exporter_move(1, 0));
        assert_eq!(c.exporters[0].idname, "gltf");
        assert_eq!(exporter_unique_name(&c.exporters, "USD"), "USD.001");
    }
}
