// Read-only RNA surface for blendfile link/append import context.
// Self-contained port: local stand-in types replace the real RNA runtime.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_blendfile_import.cc";
pub const ORIGINAL_LINES: usize = 534;
pub const STATUS: &str = "written-partial: ID/Library pointers are names; rna_enum_id_type_items table lives in rna_ID.cc; no blendfile loading";

/// One RNA struct definition registered by this file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef { pub name: &'static str, pub base: &'static str }
/// One RNA property (or function/parameter) definition. Range, soft-range and
/// default keep the source expression text so constants such as FLT_MAX stay exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropDef {
    pub struct_name: &'static str, pub kind: &'static str,
    pub identifier: &'static str, pub label: &'static str,
    pub description: &'static str, pub sdna: &'static str,
    pub range: &'static str, pub soft_range: &'static str,
    pub default_value: &'static str, pub update: &'static str,
    pub items: &'static str, pub struct_type: &'static str,
    pub funcs: &'static str, pub editable: bool,
}
/// One enum item; `icon` keeps the symbolic icon name ("" when none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32, pub identifier: &'static str, pub icon: &'static str,
    pub name: &'static str, pub description: &'static str,
}
pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES.iter().find(|p| p.struct_name == struct_name && p.identifier == identifier)
}
pub fn properties_of<'a>(struct_name: &'a str) -> impl Iterator<Item = &'static PropDef> + 'a {
    PROPERTIES.iter().filter(move |p| p.struct_name == struct_name)
}
pub fn enum_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}
pub fn enum_by_value<'a>(items: &'a [EnumItem], value: i32) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.value == value)
}
/// Escape a name the way RNA path building does for quoted keys.
pub fn escape_path_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '\\' || c == '"' { out.push('\\'); }
        out.push(c);
    }
    out
}

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "BlendImportContextLibrary", base: "" },
    StructDef { name: "BlendImportContextLibraries", base: "" },
    StructDef { name: "BlendImportContextItem", base: "" },
    StructDef { name: "BlendImportContextItems", base: "" },
    StructDef { name: "BlendImportContext", base: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "BlendImportContextLibrary", kind: "string", identifier: "filepath", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BlendImportContextLibrary_filepath_get,rna_BlendImportContextLibrary_filepath_len", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "string", identifier: "name", label: "ID Name", description: "ID name of the item", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BlendImportContextItem_name_get,rna_BlendImportContextItem_name_len", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "enum", identifier: "id_type", label: "ID Type", description: "ID type of the item", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_id_type_items", struct_type: "", funcs: "rna_BlendImportContextItem_id_type_get", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "collection", identifier: "source_libraries", label: "Source Libraries", description: "List of libraries to search and import that ID from. The ID will be imported from the first file in that list that contains it", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BlendImportContextLibrary", funcs: "rna_BlendImportContextItem_libraries_begin,rna_BlendImportContextItem_libraries_next,rna_BlendImportContextItem_libraries_end,rna_BlendImportContextItem_libraries_get,rna_BlendImportContextItem_libraries_len", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "enum", identifier: "append_action", label: "Append Action", description: "How this item has been handled by the append operation. Only set if the data has been appended", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "blend_import_item_append_action_items", struct_type: "", funcs: "rna_BlendImportContextItem_append_action_get", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "enum_flag", identifier: "import_info", label: "Import Info", description: "Various status info about an item after it has been imported", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "blend_import_item_import_info_items", struct_type: "", funcs: "rna_BlendImportContextItem_import_info_get", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "pointer", identifier: "id", label: "Imported ID", description: "The imported ID. None until it has been linked or appended. May be the same as ``reusable_local_id`` when appended", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ID", funcs: "rna_BlendImportContextItem_id_get", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "pointer", identifier: "source_library", label: "Source Library", description: "Library ID representing the blendfile from which the ID was imported. None until the ID has been linked or appended", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Library", funcs: "rna_BlendImportContextItem_source_library_get", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "pointer", identifier: "library_override_id", label: "Library Overridden ID", description: "The library override of the linked ID. None until it has been created", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ID", funcs: "rna_BlendImportContextItem_library_override_id_get", editable: false },
    PropDef { struct_name: "BlendImportContextItem", kind: "pointer", identifier: "reusable_local_id", label: "Reusable Local ID", description: "The already existing local ID that may be reused in append & reuse case. None until it has been found", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ID", funcs: "rna_BlendImportContextItem_reusable_local_id_get", editable: false },
    PropDef { struct_name: "BlendImportContext", kind: "collection", identifier: "import_items", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BlendImportContextItem", funcs: "rna_BlendImportContext_import_items_begin,rna_BlendImportContext_import_items_next,rna_BlendImportContext_import_items_end,rna_BlendImportContext_import_items_get,rna_BlendImportContext_import_items_len", editable: false },
    PropDef { struct_name: "BlendImportContext", kind: "enum_flag", identifier: "options", label: "", description: "Options for this blendfile import operation", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "blend_import_options_items", struct_type: "", funcs: "rna_BlendImportContext_options_get", editable: false },
    PropDef { struct_name: "BlendImportContext", kind: "enum", identifier: "process_stage", label: "", description: "Current stage of the import process", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "blend_import_process_stage_items", struct_type: "", funcs: "rna_BlendImportContext_process_stage_get", editable: false },
];

pub const LINK_APPEND_ACT_UNSET: i32 = 0;
pub const LINK_APPEND_ACT_KEEP_LINKED: i32 = 1;
pub const LINK_APPEND_ACT_REUSE_LOCAL: i32 = 2;
pub const LINK_APPEND_ACT_MAKE_LOCAL: i32 = 3;
pub const LINK_APPEND_ACT_COPY_LOCAL: i32 = 4;
pub const LINK_APPEND_TAG_INDIRECT: i32 = 1 << 0;
pub const LINK_APPEND_TAG_LIBOVERRIDE_DEPENDENCY: i32 = 1 << 1;
pub const LINK_APPEND_TAG_LIBOVERRIDE_DEPENDENCY_ONLY: i32 = 1 << 2;
pub const FILE_RELPATH: i32 = 1 << 1;
pub const FILE_LINK: i32 = 1 << 2;
pub const FILE_AUTOSELECT: i32 = 1 << 4;
pub const FILE_ACTIVE_COLLECTION: i32 = 1 << 5;
pub const BLO_LIBLINK_USE_PLACEHOLDERS: i32 = 1 << 16;
pub const BLO_LIBLINK_FORCE_INDIRECT: i32 = 1 << 17;
pub const BLO_LIBLINK_APPEND_SET_FAKEUSER: i32 = 1 << 19;
pub const BLO_LIBLINK_APPEND_RECURSIVE: i32 = 1 << 20;
pub const BLO_LIBLINK_APPEND_LOCAL_ID_REUSE: i32 = 1 << 21;
pub const BLO_LIBLINK_APPEND_ASSET_DATA_CLEAR: i32 = 1 << 22;
pub const BLO_LIBLINK_OBDATA_INSTANCE: i32 = 1 << 24;
pub const BLO_LIBLINK_COLLECTION_INSTANCE: i32 = 1 << 25;
pub const PROCESS_STAGE_INIT: i32 = 0;
pub const PROCESS_STAGE_LINKING: i32 = 1;
pub const PROCESS_STAGE_APPENDING: i32 = 2;
pub const PROCESS_STAGE_INSTANTIATING: i32 = 3;
pub const PROCESS_STAGE_DONE: i32 = 4;
pub const APPEND_ACTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: LINK_APPEND_ACT_UNSET, identifier: "UNSET", icon: "", name: "", description: "Not yet defined" },
    EnumItem { value: LINK_APPEND_ACT_KEEP_LINKED, identifier: "KEEP_LINKED", icon: "", name: "", description: "ID has been kept linked" },
    EnumItem { value: LINK_APPEND_ACT_REUSE_LOCAL, identifier: "REUSE_LOCAL", icon: "", name: "", description: "An existing matching local ID has been re-used" },
    EnumItem { value: LINK_APPEND_ACT_MAKE_LOCAL, identifier: "MAKE_LOCAL", icon: "", name: "", description: "The newly linked ID has been made local" },
    EnumItem { value: LINK_APPEND_ACT_COPY_LOCAL, identifier: "COPY_LOCAL", icon: "", name: "", description: "The linked ID had other unrelated usages, so it has been duplicated into a local copy" },
];
pub const IMPORT_INFO_ITEMS: &[EnumItem] = &[
    EnumItem { value: LINK_APPEND_TAG_INDIRECT, identifier: "INDIRECT_USAGE", icon: "", name: "", description: "That item was added for an indirectly imported ID, as a dependency of another data-block" },
    EnumItem { value: LINK_APPEND_TAG_LIBOVERRIDE_DEPENDENCY, identifier: "LIBOVERRIDE_DEPENDENCY", icon: "", name: "", description: "That item represents an ID also used as liboverride dependency (either directly, as a liboverride reference, or indirectly, as data used by a liboverride reference). It should never be directly made local. Mutually exclusive with LIBOVERRIDE_DEPENDENCY_ONLY" },
    EnumItem { value: LINK_APPEND_TAG_LIBOVERRIDE_DEPENDENCY_ONLY, identifier: "LIBOVERRIDE_DEPENDENCY_ONLY", icon: "", name: "", description: "That item represents an ID only used as liboverride dependency (either directly or indirectly, see LIBOVERRIDE_DEPENDENCY for precisions). It should not be considered during the 'make local' (append) process, and remain purely linked data. Mutually exclusive with LIBOVERRIDE_DEPENDENCY" },
];
pub const OPTIONS_ITEMS: &[EnumItem] = &[
    EnumItem { value: FILE_LINK, identifier: "LINK", icon: "", name: "", description: "Only link data, instead of appending it" },
    EnumItem { value: FILE_RELPATH, identifier: "MAKE_PATHS_RELATIVE", icon: "", name: "", description: "Make paths of used library blendfiles relative to current blendfile" },
    EnumItem { value: BLO_LIBLINK_USE_PLACEHOLDERS, identifier: "USE_PLACEHOLDERS", icon: "", name: "", description: "Generate a placeholder (empty ID) if not found in any library files" },
    EnumItem { value: BLO_LIBLINK_FORCE_INDIRECT, identifier: "FORCE_INDIRECT", icon: "", name: "", description: "Force loaded ID to be tagged as indirectly linked (used in reload context only)" },
    EnumItem { value: BLO_LIBLINK_APPEND_SET_FAKEUSER, identifier: "APPEND_SET_FAKEUSER", icon: "", name: "", description: "Set fake user on appended IDs" },
    EnumItem { value: BLO_LIBLINK_APPEND_RECURSIVE, identifier: "APPEND_RECURSIVE", icon: "", name: "", description: "Append (make local) also indirect dependencies of appended IDs coming from other libraries. NOTE: All IDs (including indirectly linked ones) coming from the same initial library are always made local" },
    EnumItem { value: BLO_LIBLINK_APPEND_LOCAL_ID_REUSE, identifier: "APPEND_LOCAL_ID_REUSE", icon: "", name: "", description: "Try to re-use previously appended matching IDs when appending them again, instead of creating local duplicates" },
    EnumItem { value: BLO_LIBLINK_APPEND_ASSET_DATA_CLEAR, identifier: "APPEND_ASSET_DATA_CLEAR", icon: "", name: "", description: "Clear the asset data on append (it is always kept for linked data)" },
    EnumItem { value: FILE_AUTOSELECT, identifier: "SELECT_OBJECTS", icon: "", name: "", description: "Automatically select imported objects" },
    EnumItem { value: FILE_ACTIVE_COLLECTION, identifier: "USE_ACTIVE_COLLECTION", icon: "", name: "", description: "Use the active Collection of the current View Layer to instantiate imported collections and objects" },
    EnumItem { value: BLO_LIBLINK_OBDATA_INSTANCE, identifier: "OBDATA_INSTANCE", icon: "", name: "", description: "Instantiate object data IDs (i.e. create objects for them if needed)" },
    EnumItem { value: BLO_LIBLINK_COLLECTION_INSTANCE, identifier: "COLLECTION_INSTANCE", icon: "", name: "", description: "Instantiate collections as empties, instead of linking them into the current view layer" },
];
pub const PROCESS_STAGE_ITEMS: &[EnumItem] = &[
    EnumItem { value: PROCESS_STAGE_INIT, identifier: "INIT", icon: "", name: "", description: "Blendfile import context has been initialized and filled with a list of items to import, no data has been linked or appended yet" },
    EnumItem { value: PROCESS_STAGE_DONE, identifier: "DONE", icon: "", name: "", description: "All data has been imported and is available in the list of \"import_items\"" },
];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlendImportContextLibrary { pub path: String }
impl BlendImportContextLibrary {
    pub fn filepath(&self) -> &str { &self.path }
    pub fn filepath_len(&self) -> i32 { self.path.len() as i32 }
}
/// IDs are represented by name in this stand-in (None until linked/appended).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlendImportContextItem {
    pub name: String, pub libraries: Vec<bool>, pub idcode: i16,
    pub action: i32, pub tag: i32,
    pub new_id: Option<String>, pub source_library: Option<String>,
    pub liboverride_id: Option<String>, pub reusable_local_id: Option<String>,
}
impl BlendImportContextItem {
    pub fn name_len(&self) -> i32 { self.name.len() as i32 }
    pub fn id_type(&self) -> i32 { self.idcode as i32 }
    pub fn append_action(&self) -> i32 { self.action }
    pub fn import_info(&self) -> i32 { self.tag }
    pub fn libraries_len(&self) -> i32 { self.libraries.iter().filter(|b| **b).count() as i32 }
    pub fn library_indices(&self) -> Vec<usize> {
        self.libraries.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i).collect()
    }
    pub fn source_libraries<'a>(&self, all: &'a [BlendImportContextLibrary]) -> Vec<&'a BlendImportContextLibrary> {
        self.library_indices().into_iter().filter_map(|i| all.get(i)).collect()
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlendImportContext {
    pub libraries: Vec<BlendImportContextLibrary>,
    pub items: Vec<BlendImportContextItem>,
    pub options: i32, pub process_stage: i32,
}
impl BlendImportContext {
    pub fn import_items_len(&self) -> i32 { self.items.len() as i32 }
    pub fn options_get(&self) -> i32 { self.options }
    pub fn process_stage_get(&self) -> i32 { self.process_stage }
    pub fn option_identifiers(&self) -> Vec<&'static str> {
        OPTIONS_ITEMS.iter().filter(|i| self.options & i.value != 0).map(|i| i.identifier).collect()
    }
    pub fn import_info_identifiers(item: &BlendImportContextItem) -> Vec<&'static str> {
        IMPORT_INFO_ITEMS.iter().filter(|i| item.tag & i.value != 0).map(|i| i.identifier).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn libraries_iterator_skips_disabled() {
        let mut item = BlendImportContextItem::default();
        item.libraries = vec![false, true, false, true];
        assert_eq!(item.libraries_len(), 2);
        assert_eq!(item.library_indices(), vec![1, 3]);
    }
    #[test]
    fn options_and_stage() {
        let ctx = BlendImportContext { options: FILE_LINK | BLO_LIBLINK_APPEND_RECURSIVE,
            process_stage: PROCESS_STAGE_DONE, ..Default::default() };
        assert_eq!(ctx.option_identifiers(), vec!["LINK", "APPEND_RECURSIVE"]);
        assert_eq!(enum_by_value(PROCESS_STAGE_ITEMS, 4).unwrap().identifier, "DONE");
        assert!(!property("BlendImportContext", "options").unwrap().editable);
    }
}

