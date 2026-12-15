// RNA definitions and accessors for asset metadata, tags, libraries and representations.
// Self-contained port: local stand-in types replace the real RNA runtime.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_asset.cc";
pub const ORIGINAL_LINES: usize = 893;
pub const STATUS: &str = "written-partial: asset-system library/representation objects, catalog simple-name refresh from context, online-essentials URL/cache paths, IDProperty storage and rna_enum_id_type_items are stand-ins or omitted";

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
    StructDef { name: "AssetTag", base: "" },
    StructDef { name: "AssetTags", base: "" },
    StructDef { name: "AssetMetaData", base: "" },
    StructDef { name: "AssetRepresentation", base: "" },
    StructDef { name: "AssetLibraryReference", base: "" },
    StructDef { name: "AssetLibrary", base: "" },
    StructDef { name: "AssetWeakReference", base: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "AssetTag", kind: "string", identifier: "name", label: "Name", description: "The identifier that makes up this tag", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetTags", kind: "function", identifier: "new", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetTags", kind: "string", identifier: "name", label: "Name", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetTags", kind: "bool", identifier: "skip_if_exists", label: "Skip if Exists", description: "Do not add a new tag if one of the same type already exists", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetTags", kind: "pointer", identifier: "tag", label: "", description: "New tag", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "AssetTag", funcs: "", editable: true },
    PropDef { struct_name: "AssetTags", kind: "function", identifier: "remove", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetTags", kind: "pointer", identifier: "tag", label: "", description: "Removed tag", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "AssetTag", funcs: "", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "string", identifier: "author", label: "Author", description: "Name of the creator of the asset", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetMetaData_author_get,rna_AssetMetaData_author_length,rna_AssetMetaData_author_set", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "string", identifier: "description", label: "Description", description: "A description of the asset to be displayed for the user", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetMetaData_description_get,rna_AssetMetaData_description_length,rna_AssetMetaData_description_set", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "string", identifier: "copyright", label: "Copyright", description: "Copyright notice for this asset. An empty copyright notice does not necessarily indicate that this is copyright-free. Contact the author if any clarification is needed.", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetMetaData_copyright_get,rna_AssetMetaData_copyright_length,rna_AssetMetaData_copyright_set", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "string", identifier: "license", label: "License", description: "The type of license this asset is distributed under. An empty license name does not necessarily indicate that this is free of licensing terms. Contact the author if any clarification is needed.", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetMetaData_license_get,rna_AssetMetaData_license_length,rna_AssetMetaData_license_set", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "collection", identifier: "tags", label: "Tags", description: "Custom tags (name tokens) for the asset, used for filtering and general asset management", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "AssetTag", funcs: "", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "int", identifier: "active_tag", label: "Active Tag", description: "Index of the tag set for editing", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetMetaData_active_tag_range", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "string", identifier: "catalog_id", label: "Catalog UUID", description: "Identifier for the asset's catalog, used by Blender to look up the asset's catalog path. Must be a UUID according to RFC4122.", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_AssetMetaData_catalog_id_update", items: "", struct_type: "", funcs: "rna_AssetMetaData_catalog_id_get,rna_AssetMetaData_catalog_id_length,rna_AssetMetaData_catalog_id_set", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "string", identifier: "catalog_simple_name", label: "Catalog Simple Name", description: "Simple name of the asset's catalog, for debugging and data recovery purposes", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "AssetMetaData", kind: "bool", identifier: "use_preferred_import_method", label: "Use Preferred Import Method", description: "When \"Follow Asset or Preferences\" is selected for the import method in the Asset Browser, use the preferred import method of this asset", sdna: "flag", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetMetaData", kind: "enum", identifier: "preferred_import_method", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_asset_import_method_items", struct_type: "", funcs: "rna_AssetMetaData_preferred_import_method_itemf", editable: true },
    PropDef { struct_name: "AssetRepresentation", kind: "string", identifier: "name", label: "Name", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetRepresentation_name_get,rna_AssetRepresentation_name_length", editable: false },
    PropDef { struct_name: "AssetRepresentation", kind: "pointer", identifier: "owner_asset_library", label: "Owner Asset Library", description: "The asset library containing this asset", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "AssetLibrary", funcs: "rna_AssetRepresentation_owner_asset_library_get", editable: true },
    PropDef { struct_name: "AssetRepresentation", kind: "pointer", identifier: "metadata", label: "Asset Metadata", description: "Additional information about the asset", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "AssetMetaData", funcs: "rna_AssetRepresentation_metadata_get", editable: true },
    PropDef { struct_name: "AssetRepresentation", kind: "enum", identifier: "id_type", label: "Data-block Type", description: "The type of the data-block, if the asset represents one ('NONE' otherwise)", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_id_type_items", struct_type: "", funcs: "rna_AssetRepresentation_id_type_get", editable: false },
    PropDef { struct_name: "AssetRepresentation", kind: "pointer", identifier: "local_id", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ID", funcs: "rna_AssetRepresentation_local_id_get", editable: true },
    PropDef { struct_name: "AssetRepresentation", kind: "string", identifier: "full_library_path", label: "Full Library Path", description: "Absolute path to the .blend file containing this asset", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetRepresentation_full_library_path_get,rna_AssetRepresentation_full_library_path_length", editable: false },
    PropDef { struct_name: "AssetRepresentation", kind: "string", identifier: "full_path", label: "Full Path", description: "Absolute path to the .blend file containing this asset extended with the path of the asset inside the file", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetRepresentation_full_path_get,rna_AssetRepresentation_full_path_length", editable: false },
    PropDef { struct_name: "AssetRepresentation", kind: "bool", identifier: "is_online", label: "Is Online", description: "True if this asset is accessed via internet, not stored on disk", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetRepresentation_is_online_get", editable: false },
    PropDef { struct_name: "AssetLibrary", kind: "enum", identifier: "type", label: "Library Type", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_asset_library_type_items", struct_type: "", funcs: "rna_AssetLibrary_type_get", editable: false },
    PropDef { struct_name: "AssetLibrary", kind: "bool", identifier: "is_editable", label: "Is Editable", description: "Assets and catalogs in this library can be edited from the current Blender instance", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AssetLibrary_is_editable_get", editable: false },
    PropDef { struct_name: "AssetLibrary", kind: "pointer", identifier: "user_library", label: "User Library", description: "The preferences entry defining this library, if there is one", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "UserAssetLibrary", funcs: "rna_AssetLibrary_user_library_get", editable: false },
    PropDef { struct_name: "AssetLibrary", kind: "function", identifier: "online_assets_url", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetLibrary", kind: "string", identifier: "url", label: "URL", description: "Remote location of the Online Essentials library", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetLibrary", kind: "function", identifier: "online_assets_cache_path", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AssetLibrary", kind: "string", identifier: "path", label: "Path", description: "Local location of the Online Essentials library's disk cache", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "fn:rna_def_asset_library_ui_reference_common", kind: "enum", identifier: "asset_library_reference", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_asset_library_type_items", struct_type: "", funcs: "rna_asset_library_ui_reference_itemf", editable: true },
    PropDef { struct_name: "AssetWeakReference", kind: "enum", identifier: "asset_library_type", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_asset_library_type_items", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "AssetWeakReference", kind: "string", identifier: "asset_library_identifier", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "AssetWeakReference", kind: "string", identifier: "relative_asset_identifier", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
];

pub const ASSET_LIBRARY_LOCAL: i32 = 1;
pub const ASSET_LIBRARY_ALL: i32 = 2;
pub const ASSET_LIBRARY_ESSENTIALS: i32 = 3;
pub const ASSET_LIBRARY_ONLINE_ESSENTIALS: i32 = 4;
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;
pub const ASSET_IMPORT_LINK: i32 = 0;
pub const ASSET_IMPORT_APPEND: i32 = 1;
pub const ASSET_IMPORT_APPEND_REUSE: i32 = 2;
pub const ASSET_IMPORT_PACK: i32 = 3;
pub const ASSETDATA_USE_OWN_IMPORT_METHOD: i32 = 1 << 0;
pub const MAX_NAME: usize = 64;
pub const UUID_STRING_SIZE: usize = 37;
pub const RNA_ENUM_ASSET_LIBRARY_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: ASSET_LIBRARY_ALL, identifier: "ALL", icon: "", name: "All Libraries", description: "Show assets from all of the listed asset libraries" },
    EnumItem { value: ASSET_LIBRARY_LOCAL, identifier: "LOCAL", icon: "", name: "Current File", description: "Show the assets currently available in this Blender session" },
    EnumItem { value: ASSET_LIBRARY_ESSENTIALS, identifier: "ESSENTIALS", icon: "", name: "Essentials", description: "Show basic building blocks and utilities coming with Blender" },
    EnumItem { value: ASSET_LIBRARY_ONLINE_ESSENTIALS, identifier: "ONLINE_ESSENTIALS", icon: "", name: "Online Essentials", description: "Show additional building blocks and utilities available online" },
    EnumItem { value: ASSET_LIBRARY_CUSTOM, identifier: "CUSTOM", icon: "", name: "Custom", description: "Show assets from the asset libraries configured in the Preferences" },
];
pub const RNA_ENUM_ASSET_IMPORT_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: ASSET_IMPORT_LINK, identifier: "LINK", icon: "ICON_LINK_BLEND", name: "Link", description: "Import the assets as linked data-block" },
    EnumItem { value: ASSET_IMPORT_APPEND, identifier: "APPEND", icon: "ICON_APPEND_BLEND", name: "Append", description: "Import the assets as copied data-block, with no link to the original asset data-block" },
    EnumItem { value: ASSET_IMPORT_APPEND_REUSE, identifier: "APPEND_REUSE", icon: "ICON_APPEND_BLEND", name: "Append (Reuse Data)", description: "Import the assets as copied data-block while avoiding multiple copies of nested, typically heavy data. For example the textures of a material asset, or the mesh of an object asset, don't have to be copied every time this asset is imported. The instances of the asset share the data instead." },
    EnumItem { value: ASSET_IMPORT_PACK, identifier: "PACK", icon: "ICON_PACKAGE", name: "Pack", description: "Import the asset as linked data-block, and pack it in the current file (ensures that it remains unchanged in case the library data is modified, is not available anymore, etc.)" },
];
pub const NOT_EDITABLE_INFO: &str =
    "Asset metadata from external libraries cannot be edited. Only assets stored in the current file can be edited.";
pub fn editable_from_owner(owner_has_this_asset_data: bool) -> (bool, Option<&'static str>) {
    if owner_has_this_asset_data { (true, None) } else { (false, Some(NOT_EDITABLE_INFO)) }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetTag { pub name: String }
impl AssetTag {
    pub fn path(&self) -> String { format!("asset_data.tags[\"{}\"]", escape_path_name(&self.name)) }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetMetaData {
    pub author: Option<String>, pub description: Option<String>,
    pub copyright: Option<String>, pub license: Option<String>,
    pub tags: Vec<AssetTag>, pub active_tag: i32,
    pub catalog_id: [u8; 16], pub catalog_simple_name: String,
    pub flag: i32, pub preferred_import_method: i32,
    pub owned_by_local_id: bool,
}
fn opt_string(slot: &mut Option<String>, value: &str) {
    *slot = if value.is_empty() { None } else { Some(value.to_owned()) };
}
impl AssetMetaData {
    pub fn path() -> &'static str { "asset_data" }
    pub fn editable(&self) -> (bool, Option<&'static str>) {
        editable_from_owner(self.owned_by_local_id)
    }
    pub fn author(&self) -> &str { self.author.as_deref().unwrap_or("") }
    pub fn set_author(&mut self, v: &str) { opt_string(&mut self.author, v); }
    pub fn description(&self) -> &str { self.description.as_deref().unwrap_or("") }
    pub fn set_description(&mut self, v: &str) { opt_string(&mut self.description, v); }
    pub fn copyright(&self) -> &str { self.copyright.as_deref().unwrap_or("") }
    pub fn set_copyright(&mut self, v: &str) { opt_string(&mut self.copyright, v); }
    pub fn license(&self) -> &str { self.license.as_deref().unwrap_or("") }
    pub fn set_license(&mut self, v: &str) { opt_string(&mut self.license, v); }
    pub fn active_tag_range(&self) -> (i32, i32) { (0, (self.tags.len() as i32 - 1).max(0)) }
    pub fn tag_new(&mut self, name: &str, skip_if_exists: bool)
        -> Result<(usize, Option<String>), String> {
        if !self.editable().0 { return Err(NOT_EDITABLE_INFO.to_owned()); }
        let name: String = name.chars().take(MAX_NAME - 1).collect();
        if skip_if_exists {
            if let Some(i) = self.tags.iter().position(|t| t.name == name) {
                return Ok((i, Some(format!("Tag '{}' already present for given asset", name))));
            }
        }
        self.tags.push(AssetTag { name });
        Ok((self.tags.len() - 1, None))
    }
    pub fn tag_remove(&mut self, index: usize) -> Result<AssetTag, String> {
        if !self.editable().0 { return Err(NOT_EDITABLE_INFO.to_owned()); }
        if index >= self.tags.len() {
            return Err("Tag not found in given asset".to_owned());
        }
        Ok(self.tags.remove(index))
    }
    pub fn catalog_id_string(&self) -> String { format_uuid(&self.catalog_id) }
    pub fn catalog_id_length() -> i32 { (UUID_STRING_SIZE - 1) as i32 }
    pub fn set_catalog_id(&mut self, value: &str) -> Result<(), String> {
        if value.is_empty() {
            self.catalog_id = [0; 16];
            self.catalog_simple_name.clear();
            return Ok(());
        }
        match parse_uuid(value) {
            Some(uuid) => {
                self.catalog_id = uuid;
                self.catalog_simple_name.clear();
                Ok(())
            }
            None => Err(format!("UUID {} not formatted correctly, ignoring new value", value)),
        }
    }
    pub fn use_preferred_import_method(&self) -> bool {
        self.flag & ASSETDATA_USE_OWN_IMPORT_METHOD != 0
    }
    pub fn set_use_preferred_import_method(&mut self, v: bool) {
        if v { self.flag |= ASSETDATA_USE_OWN_IMPORT_METHOD; }
        else { self.flag &= !ASSETDATA_USE_OWN_IMPORT_METHOD; }
    }
}
pub fn format_uuid(u: &[u8; 16]) -> String {
    format!("{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        u[0], u[1], u[2], u[3], u[4], u[5], u[6], u[7], u[8], u[9], u[10], u[11], u[12], u[13], u[14], u[15])
}
pub fn parse_uuid(s: &str) -> Option<[u8; 16]> {
    let hex: String = s.chars().filter(|c| *c != '-').collect();
    if s.len() != 36 || hex.len() != 32 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}
pub fn preferred_import_method_items(no_data_block_packing: bool) -> Vec<&'static EnumItem> {
    RNA_ENUM_ASSET_IMPORT_METHOD_ITEMS.iter().filter(|item| match item.value {
        ASSET_IMPORT_APPEND_REUSE => no_data_block_packing,
        ASSET_IMPORT_PACK => !no_data_block_packing,
        _ => true,
    }).collect()
}
pub fn preferred_import_method_default(no_data_block_packing: bool) -> i32 {
    if no_data_block_packing { ASSET_IMPORT_APPEND_REUSE } else { ASSET_IMPORT_PACK }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetLibrary {
    pub library_type: i32, pub read_only: bool,
    pub custom_library_index: Option<usize>,
}
impl AssetLibrary {
    pub fn type_get(&self) -> i32 { self.library_type }
    pub fn is_editable(&self) -> bool { !self.read_only }
    pub fn user_library_index(&self) -> Option<usize> {
        if self.library_type == ASSET_LIBRARY_CUSTOM { self.custom_library_index } else { None }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetRepresentation {
    pub name: String, pub metadata: AssetMetaData, pub id_type: i32,
    pub local_id: Option<String>, pub full_library_path: String,
    pub full_path: String, pub online_only: bool,
}
impl AssetRepresentation {
    pub fn is_local_id(&self) -> bool { self.local_id.is_some() }
    pub fn is_online(&self) -> bool { self.online_only }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetWeakReference {
    pub asset_library_type: i32,
    pub asset_library_identifier: String,
    pub relative_asset_identifier: String,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tags_and_editable() {
        let mut md = AssetMetaData { owned_by_local_id: true, ..Default::default() };
        assert_eq!(md.tag_new("hero", true).unwrap().0, 0);
        let (i, warn) = md.tag_new("hero", true).unwrap();
        assert_eq!(i, 0); assert!(warn.is_some());
        assert_eq!(md.active_tag_range(), (0, 0));
        md.owned_by_local_id = false;
        assert!(md.tag_new("x", false).is_err());
    }
    #[test]
    fn strings_and_uuid() {
        let mut md = AssetMetaData::default();
        md.set_author("Ada"); assert_eq!(md.author(), "Ada");
        md.set_author(""); assert_eq!(md.author(), "");
        md.set_catalog_id("123e4567-e89b-12d3-a456-426614174000").unwrap();
        assert_eq!(md.catalog_id_string(), "123e4567-e89b-12d3-a456-426614174000");
        assert!(md.set_catalog_id("nope").is_err());
        md.set_catalog_id("").unwrap();
        assert_eq!(md.catalog_id, [0; 16]);
    }
    #[test]
    fn import_method_filter() {
        assert_eq!(preferred_import_method_default(false), ASSET_IMPORT_PACK);
        let ids: Vec<_> = preferred_import_method_items(true).iter().map(|i| i.identifier).collect();
        assert_eq!(ids, vec!["LINK", "APPEND", "APPEND_REUSE"]);
    }
}

