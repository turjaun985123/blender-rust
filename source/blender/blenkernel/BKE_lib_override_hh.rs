//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_lib_override.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Library overrides: override property/operation storage, hierarchy checks, resync/reset bookkeeping.
//! Omissions: RNA path resolution and real Main hierarchy; properties are RNA-path records with operation lists.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_lib_override.hh";
pub const ORIGINAL_LINES: u32 = 654;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdOverrideLibOp {
    Replace = 0,
    InsertAfter = 1,
    InsertBefore = 2,
    Remove = 3,
}
pub fn bke_lib_override_operation_as_string(operation: IdOverrideLibOp) -> &'static str {
    match operation {
        IdOverrideLibOp::Replace => "REPLACE",
        IdOverrideLibOp::InsertAfter => "INSERT_AFTER",
        IdOverrideLibOp::InsertBefore => "INSERT_BEFORE",
        IdOverrideLibOp::Remove => "REMOVE",
    }
}
pub const IDOVERRIDE_LIBRARY_TAG_SYSTEM_DEFINED: u32 = 1 << 0;
pub const IDOVERRIDE_LIBRARY_TAG_USER_EDITED: u32 = 1 << 1;
pub const IDOVERRIDE_LIBRARY_TAG_NEEDS_RESYNC: u32 = 1 << 2;
pub const LIBOVERRIDE_HIERARCHY_ROOT_VALIDATE_NONE: i32 = 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdOverrideLibraryPropertyOperation {
    pub operation: IdOverrideLibOp,
    pub subitem_local_name: String,
    pub subitem_reference_name: String,
    pub ui_info: String,
}
impl Default for IdOverrideLibOp {
    fn default() -> Self { Self::Replace }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdOverrideLibraryProperty {
    pub rna_path: String,
    pub operations: Vec<IdOverrideLibraryPropertyOperation>,
    pub tag: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdOverrideLibrary {
    pub reference_name: Option<String>,
    pub hierarchy_root_name: Option<String>,
    pub properties: Vec<IdOverrideLibraryProperty>,
    pub tag: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Id {
    pub name: String,
    pub library: Option<String>,
    pub override_library: Option<IdOverrideLibrary>,
    pub parent_name: Option<String>,
}
impl Id {
    pub fn is_override(&self) -> bool { self.override_library.is_some() }
    pub fn is_linked(&self) -> bool { self.library.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub ids: Vec<Id> }
impl Main {
    pub fn find(&self, name: &str) -> Option<&Id> { self.ids.iter().find(|id| id.name == name) }
    pub fn find_mut(&mut self, name: &str) -> Option<&mut Id> {
        self.ids.iter_mut().find(|id| id.name == name)
    }
}

pub fn is_auto_resync_enabled(global_fileflags_no_auto_resync: bool) -> bool {
    !global_fileflags_no_auto_resync
}
pub fn bke_lib_override_library_init(local: &mut Id, reference_name: &str) {
    local.override_library = Some(IdOverrideLibrary {
        reference_name: Some(reference_name.to_string()),
        hierarchy_root_name: Some(local.name.clone()),
        properties: Vec::new(),
        tag: 0,
    });
}
pub fn bke_lib_override_library_copy(dst: &mut Id, src: &Id, do_full_copy: bool) {
    dst.override_library = src.override_library.clone();
    if !do_full_copy {
        if let Some(over) = &mut dst.override_library { over.properties.clear(); }
    }
}
pub fn bke_lib_override_library_clear(id: &mut Id, _do_id_user: bool) {
    id.override_library = None;
}
pub fn bke_lib_override_library_tag_set(over: &mut IdOverrideLibrary, tag: u32, value: bool) {
    if value { over.tag |= tag; } else { over.tag &= !tag; }
}
pub fn bke_lib_override_library_is_user_edited(id: &Id) -> bool {
    id.override_library.as_ref()
        .map(|o| o.tag & IDOVERRIDE_LIBRARY_TAG_USER_EDITED != 0 || !o.properties.is_empty())
        .unwrap_or(false)
}
pub fn bke_lib_override_library_is_system_defined(id: &Id) -> bool {
    id.override_library.as_ref()
        .map(|o| o.tag & IDOVERRIDE_LIBRARY_TAG_SYSTEM_DEFINED != 0).unwrap_or(false)
}
pub fn bke_lib_override_library_is_hierarchy_leaf(main: &Main, name: &str) -> bool {
    !main.ids.iter().any(|id| id.parent_name.as_deref() == Some(name)
        && id.is_override())
}
pub fn bke_lib_override_library_create_from_id(main: &mut Main, reference_name: &str)
    -> Option<String>
{
    let reference = main.find(reference_name)?.clone();
    if !reference.is_linked() { return None; }
    let local_name = format!("{} (override)", reference.name);
    let mut local = Id { name: local_name.clone(), library: None,
        override_library: None, parent_name: reference.parent_name.clone() };
    bke_lib_override_library_init(&mut local, reference_name);
    main.ids.push(local);
    Some(local_name)
}
pub fn bke_lib_override_library_delete(main: &mut Main, root_name: &str) {
    main.ids.retain(|id| id.name != root_name
        && id.override_library.as_ref()
            .and_then(|o| o.hierarchy_root_name.as_deref()) != Some(root_name));
}
pub fn bke_lib_override_library_make_local(main: &mut Main, name: &str) {
    if let Some(id) = main.find_mut(name) {
        id.override_library = None;
        id.library = None;
    }
}
pub fn bke_lib_override_flag_subdata_local(id: &mut Id) {
    if let Some(over) = &mut id.override_library {
        over.tag &= !IDOVERRIDE_LIBRARY_TAG_NEEDS_RESYNC;
    }
}

// Properties and operations.
pub fn bke_lib_override_library_property_find<'a>(
    over: &'a IdOverrideLibrary, rna_path: &str,
) -> Option<&'a IdOverrideLibraryProperty> {
    over.properties.iter().find(|p| p.rna_path == rna_path)
}
pub fn bke_lib_override_library_property_get<'a>(
    over: &'a mut IdOverrideLibrary, rna_path: &str,
) -> &'a mut IdOverrideLibraryProperty {
    if let Some(index) = over.properties.iter().position(|p| p.rna_path == rna_path) {
        return &mut over.properties[index];
    }
    over.properties.push(IdOverrideLibraryProperty {
        rna_path: rna_path.to_string(), operations: Vec::new(), tag: 0 });
    over.properties.last_mut().unwrap()
}
pub fn bke_lib_override_library_property_delete(over: &mut IdOverrideLibrary, rna_path: &str) {
    over.properties.retain(|p| p.rna_path != rna_path);
}
pub fn bke_lib_override_library_property_search_and_delete(
    over: &mut IdOverrideLibrary, rna_path_prefix: &str,
) -> bool {
    let before = over.properties.len();
    over.properties.retain(|p| !p.rna_path.starts_with(rna_path_prefix));
    over.properties.len() != before
}
pub fn bke_lib_override_library_property_rna_path_change(
    over: &mut IdOverrideLibrary, old_path: &str, new_path: &str,
) -> bool {
    match over.properties.iter_mut().find(|p| p.rna_path == old_path) {
        Some(property) => { property.rna_path = new_path.to_string(); true }
        None => false,
    }
}
pub fn bke_lib_override_library_property_operation_get<'a>(
    property: &'a mut IdOverrideLibraryProperty,
    operation: IdOverrideLibOp,
    subitem_local_name: &str,
    subitem_reference_name: &str,
) -> &'a mut IdOverrideLibraryPropertyOperation {
    if let Some(index) = property.operations.iter().position(|op| {
        op.operation == operation
            && op.subitem_local_name == subitem_local_name
            && op.subitem_reference_name == subitem_reference_name
    }) {
        return &mut property.operations[index];
    }
    property.operations.push(IdOverrideLibraryPropertyOperation {
        operation,
        subitem_local_name: subitem_local_name.to_string(),
        subitem_reference_name: subitem_reference_name.to_string(),
        ui_info: String::new(),
    });
    property.operations.last_mut().unwrap()
}
pub fn bke_lib_override_library_property_operation_delete(
    property: &mut IdOverrideLibraryProperty, operation: IdOverrideLibOp,
) {
    property.operations.retain(|op| op.operation != operation);
}
pub fn bke_lib_override_library_property_operation_operands_validate(
    operation: &IdOverrideLibraryPropertyOperation,
) -> bool {
    match operation.operation {
        IdOverrideLibOp::Replace => true,
        _ => !operation.subitem_local_name.is_empty()
            || !operation.subitem_reference_name.is_empty(),
    }
}
pub fn bke_lib_override_library_property_operation_ui_info_set(
    operation: &mut IdOverrideLibraryPropertyOperation, ui_info: &str,
) {
    operation.ui_info = ui_info.to_string();
}

// Status, resync, reset, cleanup.
pub fn bke_lib_override_library_status_check_local(main: &Main, local_name: &str) -> bool {
    main.find(local_name).map(|id| id.is_override() && !id.is_linked()).unwrap_or(false)
}
pub fn bke_lib_override_library_status_check_reference(main: &Main, local_name: &str) -> bool {
    let Some(local) = main.find(local_name) else { return false };
    let Some(reference) = local.override_library.as_ref()
        .and_then(|o| o.reference_name.as_deref()) else { return false };
    main.find(reference).map(|id| id.is_linked()).unwrap_or(false)
}
pub fn bke_lib_override_library_resync(main: &mut Main, root_name: &str) -> bool {
    if !bke_lib_override_library_status_check_reference(main, root_name) { return false; }
    if let Some(id) = main.find_mut(root_name) {
        if let Some(over) = &mut id.override_library {
            over.tag &= !IDOVERRIDE_LIBRARY_TAG_NEEDS_RESYNC;
        }
        return true;
    }
    false
}
pub fn bke_lib_override_library_main_resync(main: &mut Main) {
    let roots: Vec<String> = main.ids.iter().filter(|id| id.is_override())
        .map(|id| id.name.clone()).collect();
    for root in roots { bke_lib_override_library_resync(main, &root); }
}
pub fn bke_lib_override_library_id_reset(main: &mut Main, root_name: &str, reset_system: bool) {
    if let Some(id) = main.find_mut(root_name) {
        if let Some(over) = &mut id.override_library {
            if reset_system || over.tag & IDOVERRIDE_LIBRARY_TAG_SYSTEM_DEFINED == 0 {
                over.properties.clear();
                over.tag &= !IDOVERRIDE_LIBRARY_TAG_USER_EDITED;
            }
        }
    }
}
pub fn bke_lib_override_library_operations_tag(
    property: &mut IdOverrideLibraryProperty, tag: i32, do_set: bool,
) {
    if do_set { property.tag |= tag; } else { property.tag &= !tag; }
}
pub fn bke_lib_override_library_main_tag(main: &mut Main, tag: i32, do_set: bool) {
    for id in &mut main.ids {
        if let Some(over) = &mut id.override_library {
            for property in &mut over.properties {
                bke_lib_override_library_operations_tag(property, tag, do_set);
            }
        }
    }
}
pub fn bke_lib_override_library_id_unused_cleanup(id: &mut Id) {
    if let Some(over) = &mut id.override_library {
        over.properties.retain(|p| !p.operations.is_empty());
    }
}
pub fn bke_lib_override_library_main_unused_cleanup(main: &mut Main) {
    for id in &mut main.ids { bke_lib_override_library_id_unused_cleanup(id); }
}
pub fn bke_lib_override_library_update(main: &mut Main, local_name: &str) {
    if let Some(id) = main.find_mut(local_name) {
        if let Some(over) = &mut id.override_library {
            if !over.properties.is_empty() {
                over.tag |= IDOVERRIDE_LIBRARY_TAG_USER_EDITED;
            }
        }
    }
}
pub fn bke_lib_override_library_id_is_user_deletable(main: &Main, name: &str) -> bool {
    main.find(name).map(|id| !id.is_override()
        || bke_lib_override_library_is_user_edited(id)).unwrap_or(false)
}
pub fn bke_lib_override_debug_print(over: &IdOverrideLibrary, intro_txt: &str) -> String {
    format!("{intro_txt}: reference={:?} properties={}",
        over.reference_name, over.properties.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn override_lifecycle() {
        let mut main = Main { ids: vec![Id { name: "Cube".into(),
            library: Some("/lib.blend".into()), ..Id::default() }] };
        let local = bke_lib_override_library_create_from_id(&mut main, "Cube").unwrap();
        assert!(bke_lib_override_library_status_check_reference(&main, &local));
        let id = main.find_mut(&local).unwrap();
        let over = id.override_library.as_mut().unwrap();
        let property = bke_lib_override_library_property_get(over, "location");
        bke_lib_override_library_property_operation_get(
            property, IdOverrideLibOp::Replace, "", "");
        assert!(bke_lib_override_library_is_user_edited(main.find(&local).unwrap()));
        bke_lib_override_library_id_reset(&mut main, &local, false);
        assert!(main.find(&local).unwrap().override_library.as_ref().unwrap()
            .properties.is_empty());
    }
}
