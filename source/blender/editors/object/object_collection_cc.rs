//! Rust conversion of `source/blender/editors/object/object_collection.cc`
//! (upstream commit 7d892b4e): collection membership operators plus the
//! collection importer/exporter operator families.
//! Operator definitions are data tables; exec logic runs over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_collection.cc";
pub const ORIGINAL_LINES: u32 = 1801;
pub const STATUS: &str =
    "written-partial: DNA/RNA context, library import/export backends, menus and depsgraph tagging omitted";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
const RU: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flags: u32,
    pub poll: &'static str,
}
const fn op(name: &'static str, idname: &'static str, description: &'static str, flags: u32, poll: &'static str) -> OperatorDef {
    OperatorDef { name, idname, description, flags, poll }
}

pub const OPERATORS: &[OperatorDef] = &[
    op("Add Selected to Active Object's Collection", "COLLECTION_OT_objects_add_active", "Add selected objects to one of the collections the active object is part of", RU, "active object with collections"),
    op("Remove Selected from Active Collection", "COLLECTION_OT_objects_remove_active", "Remove the object from an object collection that contains the active object", RU, "active object"),
    op("Remove from All Collections", "COLLECTION_OT_objects_remove_all", "Remove selected objects from all collections", RU, "selected objects"),
    op("Remove from Collection", "COLLECTION_OT_objects_remove", "Remove selected objects from a collection", RU, "selected objects"),
    op("Create New Collection", "COLLECTION_OT_create", "Create an object collection from selected objects", RU, "selected objects"),
    op("Add Importer", "COLLECTION_OT_importer_add", "Add Importer", RU, "editable collection"),
    op("Remove Importer", "COLLECTION_OT_importer_remove", "Remove Collection Importer and delete its imported data", RU, "active importer"),
    op("Import", "COLLECTION_OT_importer_import", "Invoke the import operation", RU, "active importer"),
    op("Clear Importer", "COLLECTION_OT_importer_clear", "Clear the importer data", RU, "active importer"),
    op("Make Importer Local", "COLLECTION_OT_importer_make_local", "Make the importer data local", RU, "active importer"),
    op("Add Exporter", "COLLECTION_OT_exporter_add", "Add exporter to the exporter list", RU, "editable collection"),
    op("Remove Exporter", "COLLECTION_OT_exporter_remove", "Remove exporter from the exporter list", RU, "active exporter"),
    op("Move Exporter", "COLLECTION_OT_exporter_move", "Move exporter up or down in the exporter list", RU, "active exporter"),
    op("Export", "COLLECTION_OT_exporter_export", "Invoke the export operation", 0, "active exporter"),
    op("Export All", "COLLECTION_OT_export_all", "Invoke all configured exporters on this collection", 0, "collection with exporters"),
    op("Export All Collections", "WM_OT_collection_export_all", "Invoke all configured exporters for all collections", 0, "any collection with exporters"),
    op("Add to Collection", "OBJECT_OT_collection_add", "Add an object to a new collection", RU, "active object"),
    op("Link to Collection", "OBJECT_OT_collection_link", "Add an object to an existing collection", RU, "active object"),
    op("Remove Collection", "OBJECT_OT_collection_remove", "Remove the active object from this collection", RU, "active object"),
    op("Unlink Collection", "OBJECT_OT_collection_unlink", "Unlink the collection from all objects", RU, "collection"),
    op("Select Objects in Collection", "OBJECT_OT_collection_objects_select", "Select all objects in collection", RU, "collection"),
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

/// Direction enum for `COLLECTION_OT_exporter_move` (`exporter_move` items).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExporterMove { Up, Down }
impl ExporterMove {
    pub fn identifier(self) -> &'static str { match self { Self::Up => "UP", Self::Down => "DOWN" } }
    pub fn delta(self) -> isize { match self { Self::Up => -1, Self::Down => 1 } }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CollectionIoEntry {
    pub name: String,
    pub filepath: String,
    pub imported_ids: Vec<String>,
    pub is_local: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Collection {
    pub name: String,
    pub objects: Vec<String>,
    pub children: Vec<String>,
    pub importers: Vec<CollectionIoEntry>,
    pub exporters: Vec<CollectionIoEntry>,
    pub active_importer: Option<usize>,
    pub active_exporter: Option<usize>,
    pub editable: bool,
}
impl Collection {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), editable: true, ..Default::default() } }
    pub fn contains(&self, object: &str) -> bool { self.objects.iter().any(|o| o == object) }
    pub fn add_object(&mut self, object: &str) -> bool {
        if self.contains(object) { return false; }
        self.objects.push(object.to_string());
        true
    }
    pub fn remove_object(&mut self, object: &str) -> bool {
        let before = self.objects.len();
        self.objects.retain(|o| o != object);
        self.objects.len() != before
    }
}

/// `collection_object_active_itemf`: collections the active object belongs
/// to, plus the synthetic "All Collections" entry (value -1 upstream).
pub fn collection_object_active_items<'a>(collections: &'a [Collection], active: &str) -> Vec<(i32, &'a str)> {
    let mut items = vec![(-1, "All Collections")];
    for (i, c) in collections.iter().enumerate() {
        if c.contains(active) { items.push((i as i32, c.name.as_str())); }
    }
    items
}
pub fn collection_object_active_find_index(collections: &[Collection], active: &str, index: i32) -> Option<usize> {
    if index < 0 { return None; }
    let idx = index as usize;
    collections.get(idx).filter(|c| c.contains(active)).map(|_| idx)
}
pub fn objects_add_active(collections: &mut [Collection], active: &str, selected: &[String], index: i32) -> usize {
    let targets: Vec<usize> = if index < 0 {
        collections.iter().enumerate().filter(|(_, c)| c.contains(active)).map(|(i, _)| i).collect()
    } else {
        collection_object_active_find_index(collections, active, index).into_iter().collect()
    };
    let mut changed = 0;
    for t in targets { for ob in selected { if collections[t].add_object(ob) { changed += 1; } } }
    changed
}
pub fn objects_remove_active(collections: &mut [Collection], active: &str, selected: &[String], index: i32) -> usize {
    let Some(t) = collection_object_active_find_index(collections, active, index) else { return 0 };
    selected.iter().filter(|ob| collections[t].remove_object(ob)).count()
}
pub fn collection_objects_remove_all(collections: &mut [Collection], selected: &[String]) -> usize {
    let mut changed = 0;
    for c in collections.iter_mut() { for ob in selected { if c.remove_object(ob) { changed += 1; } } }
    changed
}
pub fn collection_objects_remove(collection: &mut Collection, selected: &[String]) -> usize {
    selected.iter().filter(|ob| collection.remove_object(ob)).count()
}
/// COLLECTION_OT_create; upstream uniquifies the name.
pub fn collection_create(existing: &[Collection], name: &str, selected: &[String]) -> Collection {
    let mut unique = name.to_string();
    let mut suffix = 1;
    while existing.iter().any(|c| c.name == unique) {
        suffix += 1;
        unique = format!("{name}.{suffix:03}");
    }
    let mut c = Collection::new(&unique);
    for ob in selected { c.add_object(ob); }
    c
}

// Importers
pub fn collection_importer_add_collection_validate(collection: &Collection, is_master: bool) -> bool {
    collection.editable && !is_master
}
pub fn collection_importer_add_poll(collection: Option<&Collection>, is_master: bool) -> bool {
    collection.is_some_and(|c| collection_importer_add_collection_validate(c, is_master))
}
pub fn collection_importer_remove_poll(collection: Option<&Collection>) -> bool {
    collection.is_some_and(|c| c.active_importer.is_some_and(|i| i < c.importers.len()))
}
pub fn collection_importer_import_poll(collection: Option<&Collection>) -> bool {
    collection_importer_remove_poll(collection)
}
pub fn collection_importer_add(collection: &mut Collection, entry: CollectionIoEntry) -> usize {
    collection.importers.push(entry);
    let idx = collection.importers.len() - 1;
    collection.active_importer = Some(idx);
    idx
}
/// Remove also deletes imported data: returns id names to purge.
pub fn collection_importer_remove(collection: &mut Collection) -> Option<Vec<String>> {
    let idx = collection.active_importer?;
    if idx >= collection.importers.len() { return None; }
    let removed = collection.importers.remove(idx);
    collection.active_importer = if collection.importers.is_empty() { None } else { Some(idx.min(collection.importers.len() - 1)) };
    Some(removed.imported_ids)
}
pub fn collection_importer_clear(collection: &mut Collection) -> Option<Vec<String>> {
    let idx = collection.active_importer?;
    Some(std::mem::take(&mut collection.importers.get_mut(idx)?.imported_ids))
}
pub fn collection_importer_make_local(collection: &mut Collection) -> bool {
    let Some(idx) = collection.active_importer else { return false };
    match collection.importers.get_mut(idx) {
        Some(e) if !e.is_local => { e.is_local = true; true }
        _ => false,
    }
}

// Exporters
pub fn collection_exporter_common_check(collection: &Collection) -> bool { collection.editable }
pub fn collection_exporter_poll(collection: Option<&Collection>) -> bool {
    collection.is_some_and(collection_exporter_common_check)
}
pub fn collection_exporter_remove_poll(collection: Option<&Collection>) -> bool {
    collection.is_some_and(|c| c.active_exporter.is_some_and(|i| i < c.exporters.len()))
}
pub fn collection_export_all_poll(collections: &[Collection]) -> bool {
    collections.iter().any(|c| !c.exporters.is_empty())
}
pub fn collection_exporter_add(collection: &mut Collection, entry: CollectionIoEntry) -> usize {
    collection.exporters.push(entry);
    let idx = collection.exporters.len() - 1;
    collection.active_exporter = Some(idx);
    idx
}
pub fn collection_exporter_remove(collection: &mut Collection) -> bool {
    let Some(idx) = collection.active_exporter else { return false };
    if idx >= collection.exporters.len() { return false; }
    collection.exporters.remove(idx);
    collection.active_exporter = if collection.exporters.is_empty() { None } else { Some(idx.min(collection.exporters.len() - 1)) };
    true
}
pub fn collection_exporter_move(collection: &mut Collection, direction: ExporterMove) -> bool {
    let Some(idx) = collection.active_exporter else { return false };
    let target = idx as isize + direction.delta();
    if target < 0 || target as usize >= collection.exporters.len() { return false; }
    collection.exporters.swap(idx, target as usize);
    collection.active_exporter = Some(target as usize);
    true
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CollectionExportStats {
    pub collections_exported: usize,
    pub exporters_run: usize,
    pub failures: usize,
}
impl CollectionExportStats {
    pub fn merge(&mut self, other: Self) {
        self.collections_exported += other.collections_exported;
        self.exporters_run += other.exporters_run;
        self.failures += other.failures;
    }
    pub fn all_succeeded(&self) -> bool { self.failures == 0 }
}
pub fn collection_export(collection: &Collection) -> CollectionExportStats {
    let mut stats = CollectionExportStats { collections_exported: 1, ..Default::default() };
    for e in &collection.exporters {
        if e.filepath.is_empty() { stats.failures += 1; } else { stats.exporters_run += 1; }
    }
    stats
}
pub fn collection_export_recursive(collections: &[Collection], root: &str) -> CollectionExportStats {
    let mut stats = CollectionExportStats::default();
    let mut stack = vec![root.to_string()];
    let mut visited: Vec<String> = Vec::new();
    while let Some(name) = stack.pop() {
        if visited.contains(&name) { continue; }
        visited.push(name.clone());
        if let Some(c) = collections.iter().find(|c| c.name == name) {
            stats.merge(collection_export(c));
            stack.extend(c.children.iter().cloned());
        }
    }
    stats
}
pub fn wm_collection_export_all(collections: &[Collection]) -> CollectionExportStats {
    let mut stats = CollectionExportStats::default();
    for c in collections { if !c.exporters.is_empty() { stats.merge(collection_export(c)); } }
    stats
}

// Object-level collection operators
pub fn collection_add(existing: &[Collection], object: &str) -> Collection {
    collection_create(existing, "Collection", &[object.to_string()])
}
pub fn collection_link(collection: &mut Collection, object: &str) -> bool { collection.add_object(object) }
pub fn collection_remove(collection: &mut Collection, object: &str) -> bool { collection.remove_object(object) }
pub fn collection_unlink(collection: &mut Collection) -> usize {
    let n = collection.objects.len();
    collection.objects.clear();
    n
}
pub fn collection_unlink_poll(collection: Option<&Collection>) -> bool {
    collection.is_some_and(|c| c.editable)
}
pub fn select_grouped(collection: &Collection, extend: bool, current_selection: &[String]) -> Vec<String> {
    let mut sel: Vec<String> = if extend { current_selection.to_vec() } else { Vec::new() };
    for ob in &collection.objects { if !sel.contains(ob) { sel.push(ob.clone()); } }
    sel
}
pub const MENUS: &[&str] = &[
    "COLLECTION_MT_importer_add", "COLLECTION_MT_importer_control", "COLLECTION_MT_exporter_add",
];

#[cfg(test)]
mod tests {
    use super::*;
    fn cols() -> Vec<Collection> {
        let mut a = Collection::new("A"); a.objects = vec!["Cube".into()];
        let mut b = Collection::new("B"); b.objects = vec!["Cube".into(), "Lamp".into()];
        vec![a, b]
    }
    #[test]
    fn add_active_all_and_single() {
        let mut c = cols();
        assert_eq!(objects_add_active(&mut c, "Cube", &["Suzanne".into()], -1), 2);
        assert_eq!(objects_add_active(&mut c, "Cube", &["Suzanne".into()], -1), 0);
        assert_eq!(collection_object_active_items(&c, "Cube").len(), 3);
    }
    #[test]
    fn create_uniquifies_and_exporter_move() {
        let c = cols();
        assert_eq!(collection_create(&c, "A", &[]).name, "A.002");
        let mut col = Collection::new("X");
        collection_exporter_add(&mut col, CollectionIoEntry { name: "one".into(), ..Default::default() });
        collection_exporter_add(&mut col, CollectionIoEntry { name: "two".into(), filepath: "/tmp/x".into(), ..Default::default() });
        assert!(collection_exporter_move(&mut col, ExporterMove::Up));
        assert_eq!(col.exporters[0].name, "two");
        assert_eq!(collection_export(&col).failures, 1);
    }
    #[test]
    fn importer_remove_returns_ids() {
        let mut col = Collection::new("X");
        collection_importer_add(&mut col, CollectionIoEntry { imported_ids: vec!["Mesh".into()], ..Default::default() });
        assert_eq!(collection_importer_remove(&mut col), Some(vec!["Mesh".to_string()]));
        assert!(col.active_importer.is_none());
    }
}
