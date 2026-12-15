// RNA definitions and accessors for Blender projects and project variables.
// Self-contained port: local stand-in types replace the real RNA runtime.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_blender_project.cc";
pub const ORIGINAL_LINES: usize = 1080;
pub const STATUS: &str = "written-partial: project read/write locks, IDProperty-backed variables, preferences asset-library storage, relative-path templating and window notifiers are modelled locally";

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
    StructDef { name: "ProjectVariableString", base: "ProjectVariable" },
    StructDef { name: "ProjectVariableFilepath", base: "ProjectVariable" },
    StructDef { name: "ProjectVariableInteger", base: "ProjectVariable" },
    StructDef { name: "ProjectVariableFloat", base: "ProjectVariable" },
    StructDef { name: "ProjectVariable", base: "" },
    StructDef { name: "ProjectVariables", base: "" },
    StructDef { name: "ProjectAssetLibraryCollection", base: "" },
    StructDef { name: "BlenderProject", base: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "ProjectVariableString/ProjectVariableFilepath", kind: "string", identifier: "value", label: "Value", description: "The variable's string/path value", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_ProjectVariable_update", items: "", struct_type: "", funcs: "rna_ProjectVariableString_value_get,rna_ProjectVariableString_value_length,rna_ProjectVariableString_value_set", editable: true },
    PropDef { struct_name: "ProjectVariableString/ProjectVariableFilepath", kind: "enum", identifier: "subtype", label: "Subtype", description: "The string variable's subtype", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_ProjectVariable_update", items: "rna_enum_project_variable_string_subtype_items", struct_type: "", funcs: "rna_ProjectVariableString_subtype_get,rna_ProjectVariableString_subtype_set", editable: true },
    PropDef { struct_name: "ProjectVariableInteger", kind: "int", identifier: "value", label: "Value", description: "The variable's integer value", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_ProjectVariable_update", items: "", struct_type: "", funcs: "rna_ProjectVariableInteger_value_get,rna_ProjectVariableInteger_value_set", editable: true },
    PropDef { struct_name: "ProjectVariableFloat", kind: "float", identifier: "value", label: "Value", description: "The variable's float value", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_ProjectVariable_update", items: "", struct_type: "", funcs: "rna_ProjectVariableFloat_value_get,rna_ProjectVariableFloat_value_set", editable: true },
    PropDef { struct_name: "ProjectVariable", kind: "enum", identifier: "type", label: "Type", description: "The variable's data type", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_project_variable_type_items", struct_type: "", funcs: "rna_ProjectVariable_type_get", editable: false },
    PropDef { struct_name: "ProjectVariable", kind: "string", identifier: "name", label: "Name", description: "The variable's name. Must not start with a digit, and must contain only alphanumeric characters and underscores", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_ProjectVariable_update", items: "", struct_type: "", funcs: "rna_ProjectVariable_name_get,rna_ProjectVariable_name_length,rna_ProjectVariable_name_set", editable: true },
    PropDef { struct_name: "ProjectVariable", kind: "string", identifier: "description", label: "Description", description: "Description of the variable (e.g. purpose, semantics, etc.)", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_ProjectVariable_update", items: "", struct_type: "", funcs: "rna_ProjectVariable_description_get,rna_ProjectVariable_description_length,rna_ProjectVariable_description_set", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "function", identifier: "new", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "string", identifier: "name", label: "Name", description: "Name of the new variable", sdna: "", range: "", soft_range: "", default_value: "\"Variable\"", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "enum", identifier: "type", label: "Variable Type", description: "The data type of the variable", sdna: "", range: "", soft_range: "", default_value: "int(eIDPropertyType::IDP_STRING)", update: "", items: "rna_enum_project_variable_type_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "pointer", identifier: "variable", label: "", description: "Newly created project variable", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ProjectVariable", funcs: "", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "function", identifier: "remove", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "pointer", identifier: "variable", label: "Variable", description: "The variable to remove", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ProjectVariable", funcs: "", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "function", identifier: "move", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "int", identifier: "from_index", label: "From Index", description: "The index of the variable to move", sdna: "", range: "0, INT_MAX", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectVariables", kind: "int", identifier: "to_index", label: "To Index", description: "The index to move the variable to", sdna: "", range: "0, INT_MAX", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectAssetLibraryCollection", kind: "function", identifier: "new", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectAssetLibraryCollection", kind: "string", identifier: "name", label: "Name", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectAssetLibraryCollection", kind: "string", identifier: "directory", label: "Directory", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectAssetLibraryCollection", kind: "string", identifier: "uuid", label: "UUID", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectAssetLibraryCollection", kind: "string", identifier: "remote_url", label: "Remote URL", description: "When set, add a remote asset library instead of a local directory", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectAssetLibraryCollection", kind: "pointer", identifier: "library", label: "", description: "Newly added asset library", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ProjectAssetLibrary", funcs: "", editable: true },
    PropDef { struct_name: "ProjectAssetLibraryCollection", kind: "function", identifier: "remove", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ProjectAssetLibraryCollection", kind: "pointer", identifier: "library", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ProjectAssetLibrary", funcs: "", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "bool", identifier: "is_dirty", label: "Dirty", description: "Whether the project has unsaved changes", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_BlenderProject_ui_update", items: "", struct_type: "", funcs: "rna_BlenderProject_is_dirty_get,rna_BlenderProject_is_dirty_set", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "string", identifier: "name", label: "Name", description: "The project's name", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_BlenderProject_name_update", items: "", struct_type: "", funcs: "rna_BlenderProject_name_get,rna_BlenderProject_name_length,rna_BlenderProject_name_set", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "string", identifier: "root_path", label: "Root Folder", description: "The path to the root folder of the project", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BlenderProject_root_path_get,rna_BlenderProject_root_path_length", editable: false },
    PropDef { struct_name: "BlenderProject", kind: "enum", identifier: "ocio_config", label: "OpenColorIO Configuration", description: "OpenColorIO configuration to use for this project", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_BlenderProject_ui_update", items: "rna_enum_project_ocio_config_items", struct_type: "", funcs: "rna_BlenderProject_ocio_config_get,rna_BlenderProject_ocio_config_set", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "string", identifier: "ocio_config_path", label: "OpenColorIO Configuration Path", description: "Path to the OpenColorIO configuration to use for this project. May be an absolute file path, project relative path with {project_root}, or an ocio: ", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_BlenderProject_update", items: "", struct_type: "", funcs: "rna_BlenderProject_ocio_config_path_get,rna_BlenderProject_ocio_config_path_length,rna_BlenderProject_ocio_config_path_set", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "string", identifier: "splash_image_path", label: "Splash Artwork", description: "Image to show in the splash screen for this project. Expected size is 1000x500 pixels", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_BlenderProject_update", items: "", struct_type: "", funcs: "rna_BlenderProject_splash_image_path_get,rna_BlenderProject_splash_image_path_length,rna_BlenderProject_splash_image_path_set", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "int", identifier: "active_variable_index", label: "Active Project Variable", description: "Index of the currently active variable in the UI", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BlenderProject_active_variable_index_get,rna_BlenderProject_active_variable_index_set,rna_BlenderProject_active_variable_index_range", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "collection", identifier: "variables", label: "Project Variables", description: "The variables in this project", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ProjectVariable", funcs: "rna_iterator_BlenderProject_variables_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_BlenderProject_variables_get,rna_iterator_BlenderProject_variables_length", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "collection", identifier: "asset_libraries", label: "Project Asset Libraries", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "ProjectAssetLibrary", funcs: "rna_BlenderProject_asset_library_list_begin,rna_iterator_listbase_next,rna_iterator_listbase_end,rna_iterator_listbase_get", editable: true },
    PropDef { struct_name: "BlenderProject", kind: "int", identifier: "active_asset_library", label: "Active Asset Library", description: "Index of the asset library being edited in the Project Settings UI", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BlenderProject_active_asset_library_get,rna_BlenderProject_active_asset_library_set", editable: true },
];

pub const PROJECT_VARIABLE_STRING: i32 = 0;
pub const PROJECT_VARIABLE_INTEGER: i32 = 1;
pub const PROJECT_VARIABLE_FLOAT: i32 = 2;
pub const STRING_SUBTYPE_NONE: i32 = 0;
pub const STRING_SUBTYPE_FILEPATH: i32 = 1;
pub const FILE_MAX: usize = 1024;
pub const ASSET_LIBRARY_DISABLED: i32 = 1 << 1;
pub const ASSET_LIBRARY_PROJECT_DEFINED: i32 = 1 << 4;
pub const RNA_ENUM_PROJECT_VARIABLE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: PROJECT_VARIABLE_STRING, identifier: "STRING", icon: "", name: "String", description: "A string variable" },
    EnumItem { value: PROJECT_VARIABLE_INTEGER, identifier: "INTEGER", icon: "", name: "Integer", description: "An integer variable" },
    EnumItem { value: PROJECT_VARIABLE_FLOAT, identifier: "FLOAT", icon: "", name: "Float", description: "A floating point variable" },
];
pub const RNA_ENUM_PROJECT_VARIABLE_STRING_SUBTYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: STRING_SUBTYPE_NONE, identifier: "NONE", icon: "", name: "None", description: "A standard string" },
    EnumItem { value: STRING_SUBTYPE_FILEPATH, identifier: "FILEPATH", icon: "", name: "Filepath", description: "A string interpreted as a filepath. Will be used as-is (unescaped) when substituted into part of a filepath" },
];
pub const RNA_ENUM_PROJECT_OCIO_CONFIG_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "BLENDER", icon: "", name: "Blender", description: "The default Blender OpenColorIO configuration. Works with both ACES workflows and Blender specific views and color spaces" },
    EnumItem { value: 1, identifier: "ACES_2_0_STUDIO", icon: "", name: "ACES 2.0 Studio", description: "Academy Color Encoding System 2.0, Studio Config v4.0.0. Less compatible with existing assets and add-ons, but more consistent with other applications using the same configuration" },
    EnumItem { value: 2, identifier: "ACES_1_3_STUDIO", icon: "", name: "ACES 1.3 Studio", description: "Academy Color Encoding System 1.3, Studio Config v2.2.0. Less compatible with existing assets and add-ons, but more consistent with other applications using the same configuration" },
    EnumItem { value: 3, identifier: "PATH", icon: "", name: "Path", description: "OpenColorIO configuration from a file path or ocio:// URI" },
];
pub const OCIO_PRESETS: &[(i32, &str)] = &[
    (2, "ocio://studio-config-v2.2.0_aces-v1.3_ocio-v2.4"),
    (1, "ocio://studio-config-v4.0.0_aces-v2.0_ocio-v2.5"),
];
pub const OCIO_CONFIG_PATH_FILTER: &str = "*.ocio";
pub const SPLASH_IMAGE_PATH_FILTER: &str = "*.png;*.jpg;*.jpeg;*.webp";
#[derive(Clone, Debug, PartialEq)]
pub enum ProjectVariableValue { String(String), Integer(i32), Float(f32) }
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectVariable {
    pub name: String, pub description: String,
    pub value: ProjectVariableValue, pub string_subtype: i32,
}
impl ProjectVariable {
    pub fn new(name: &str, var_type: i32) -> Self {
        let value = match var_type {
            PROJECT_VARIABLE_INTEGER => ProjectVariableValue::Integer(0),
            PROJECT_VARIABLE_FLOAT => ProjectVariableValue::Float(0.0),
            _ => ProjectVariableValue::String(String::new()),
        };
        Self { name: name.to_owned(), description: String::new(), value,
               string_subtype: STRING_SUBTYPE_NONE }
    }
    pub fn type_get(&self) -> i32 {
        match self.value {
            ProjectVariableValue::String(_) => PROJECT_VARIABLE_STRING,
            ProjectVariableValue::Integer(_) => PROJECT_VARIABLE_INTEGER,
            ProjectVariableValue::Float(_) => PROJECT_VARIABLE_FLOAT,
        }
    }
    pub fn refine(&self) -> &'static str {
        match self.value {
            ProjectVariableValue::String(_) => {
                if self.string_subtype == STRING_SUBTYPE_FILEPATH {
                    "ProjectVariableFilepath"
                } else { "ProjectVariableString" }
            }
            ProjectVariableValue::Integer(_) => "ProjectVariableInteger",
            ProjectVariableValue::Float(_) => "ProjectVariableFloat",
        }
    }
    pub fn value_int(&self) -> i32 {
        if let ProjectVariableValue::Integer(v) = self.value { v } else { 0 }
    }
    pub fn set_value_int(&mut self, v: i32) { self.value = ProjectVariableValue::Integer(v); }
    pub fn value_float(&self) -> f32 {
        if let ProjectVariableValue::Float(v) = self.value { v } else { 0.0 }
    }
    pub fn set_value_float(&mut self, v: f32) { self.value = ProjectVariableValue::Float(v); }
    pub fn value_string(&self) -> &str {
        if let ProjectVariableValue::String(s) = &self.value { s } else { "" }
    }
    pub fn set_value_string(&mut self, v: &str) {
        self.value = ProjectVariableValue::String(v.to_owned());
    }
}
pub fn is_valid_project_variable_name(name: &str) -> bool {
    !name.is_empty()
        && !name.chars().next().unwrap().is_ascii_digit()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectAssetLibrary {
    pub name: String, pub directory: String, pub uuid: String,
    pub remote_url: String, pub flag: i32, pub invalid_uuid: Option<String>,
}
impl ProjectAssetLibrary {
    pub fn is_project_defined(&self) -> bool { self.flag & ASSET_LIBRARY_PROJECT_DEFINED != 0 }
    pub fn is_remote(&self) -> bool { !self.remote_url.is_empty() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderProject {
    pub name: String, pub root_path: String, pub is_dirty: bool,
    pub variables: Vec<ProjectVariable>, pub active_variable_index: i32,
    pub ocio_config_path: String, pub ocio_config_use_path: bool,
    pub splash_image_path: String,
    pub asset_libraries: Vec<ProjectAssetLibrary>,
    pub active_asset_library_index: i32,
    pub notifiers: Vec<&'static str>,
}
impl BlenderProject {
    fn mark_dirty(&mut self) { self.is_dirty = true; }
    pub fn ui_update(&mut self) { self.notifiers.push("NC_WINDOW"); }
    pub fn update(&mut self) { self.mark_dirty(); self.notifiers.push("NC_WINDOW"); }
    pub fn name_update(&mut self) {
        self.update();
        self.notifiers.push("NC_WM|ND_PROJECT_CHANGED");
    }
    pub fn variable_update(&mut self) { self.update(); }
    pub fn set_name(&mut self, name: &str) {
        if name.is_empty() { return; }
        self.name = name.to_owned();
    }
    pub fn active_variable_index_range(&self) -> (i32, i32) {
        (0, self.variables.len() as i32 - 1)
    }
    pub fn variables_new(&mut self, name: &str, var_type: i32) -> Result<usize, String> {
        if !is_valid_project_variable_name(name) {
            return Err(format!(
                "Invalid variable name '{}': name must not be empty, must not start with a digit, and must contain only alphanumeric characters and underscores.",
                name));
        }
        self.variables.push(ProjectVariable::new(name, var_type));
        self.active_variable_index = self.variables.len() as i32 - 1;
        self.mark_dirty();
        self.notifiers.push("NC_WINDOW");
        Ok(self.variables.len() - 1)
    }
    pub fn rename_variable(&mut self, index: usize, name: &str) {
        if let Some(v) = self.variables.get_mut(index) { v.name = name.to_owned(); }
    }
    pub fn variables_remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.variables.len() {
            return Err("Variable not found in project variables.".to_owned());
        }
        self.variables.remove(index);
        self.mark_dirty();
        self.notifiers.push("NC_WINDOW");
        Ok(())
    }
    pub fn variables_move(&mut self, from: i32, to: i32) -> Result<(), String> {
        let len = self.variables.len() as i32;
        if from < 0 || from >= len {
            return Err("From index is out of bounds of the variable list.".to_owned());
        }
        if to < 0 || to >= len {
            return Err("To index is out of bounds of the variable list.".to_owned());
        }
        let var = self.variables.remove(from as usize);
        self.variables.insert(to as usize, var);
        self.mark_dirty();
        self.notifiers.push("NC_WINDOW");
        Ok(())
    }
    pub fn ocio_config_get(&self) -> i32 {
        if self.ocio_config_use_path { return 3; }
        if self.ocio_config_path.is_empty() { return 0; }
        for (value, uri) in OCIO_PRESETS {
            if self.ocio_config_path == *uri { return *value; }
        }
        3
    }
    pub fn ocio_config_set(&mut self, value: i32) {
        self.ocio_config_use_path = value == 3;
        if value == 3 { return; }
        let path = OCIO_PRESETS.iter().find(|(v, _)| *v == value).map(|(_, u)| *u).unwrap_or("");
        if self.ocio_config_path != path {
            self.ocio_config_path = path.to_owned();
        }
    }
    pub fn project_asset_libraries(&self) -> Vec<&ProjectAssetLibrary> {
        self.asset_libraries.iter().filter(|l| l.is_project_defined()).collect()
    }
    pub fn asset_library_new(&mut self, name: &str, directory: &str,
                             uuid: Option<&str>, remote_url: Option<&str>) -> usize {
        let remote = remote_url.filter(|u| !u.is_empty()).unwrap_or("");
        let mut lib = ProjectAssetLibrary {
            name: name.to_owned(),
            directory: if remote.is_empty() { directory.to_owned() } else { String::new() },
            uuid: uuid.unwrap_or("").to_owned(),
            remote_url: remote.to_owned(),
            flag: ASSET_LIBRARY_PROJECT_DEFINED,
            invalid_uuid: None,
        };
        if let Some(u) = uuid {
            if !is_uuid_like(u) {
                lib.flag |= ASSET_LIBRARY_DISABLED;
                lib.invalid_uuid = Some(u.to_owned());
            }
        }
        self.asset_libraries.push(lib);
        self.active_asset_library_index =
            self.project_asset_libraries().len() as i32 - 1;
        self.is_dirty = true;
        self.notifiers.push("NC_WINDOW");
        self.asset_libraries.len() - 1
    }
    pub fn asset_library_remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.asset_libraries.len() {
            return Err("Asset Library not found".to_owned());
        }
        self.asset_libraries.remove(index);
        let remaining = self.project_asset_libraries().len() as i32;
        self.active_asset_library_index =
            self.active_asset_library_index.clamp(0, (remaining - 1).max(0));
        self.is_dirty = true;
        self.notifiers.push("NC_WINDOW");
        Ok(())
    }
}
fn is_uuid_like(s: &str) -> bool {
    s.len() == 36 && s.chars().all(|c| c == '-' || c.is_ascii_hexdigit())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variables() {
        let mut p = BlenderProject::default();
        assert!(p.variables_new("1bad", PROJECT_VARIABLE_STRING).is_err());
        let i = p.variables_new("shot_name", PROJECT_VARIABLE_STRING).unwrap();
        assert_eq!(p.active_variable_index, 0);
        assert_eq!(p.variables[i].refine(), "ProjectVariableString");
        p.variables[i].string_subtype = STRING_SUBTYPE_FILEPATH;
        assert_eq!(p.variables[i].refine(), "ProjectVariableFilepath");
        assert!(p.is_dirty);
        p.variables_new("count", PROJECT_VARIABLE_INTEGER).unwrap();
        p.variables_move(1, 0).unwrap();
        assert_eq!(p.variables[0].name, "count");
        assert!(p.variables_move(5, 0).is_err());
    }
    #[test]
    fn ocio_presets() {
        let mut p = BlenderProject::default();
        assert_eq!(p.ocio_config_get(), 0);
        p.ocio_config_set(1);
        assert_eq!(p.ocio_config_get(), 1);
        p.ocio_config_set(3);
        assert_eq!(p.ocio_config_get(), 3);
        assert!(!p.ocio_config_path.is_empty());
        p.set_name("");
        assert_eq!(p.name, "");
    }
    #[test]
    fn asset_libraries() {
        let mut p = BlenderProject::default();
        p.asset_library_new("lib", "/tmp/lib", Some("not-a-uuid"), None);
        assert!(p.asset_libraries[0].invalid_uuid.is_some());
        assert_eq!(p.active_asset_library_index, 0);
        p.asset_library_remove(0).unwrap();
        assert!(p.asset_libraries.is_empty());
    }
}

