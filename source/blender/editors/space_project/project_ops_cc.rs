//! Project operators: new/open/close, config save, asset libraries and variables.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_project/project_ops.cc";
pub const ORIGINAL_LINES: u32 = 1092;
pub const STATUS: &str = "written-partial: file dialogs, homefile reading, on-disk project config IO and UI drawing omitted";

/// Operator property definition (stand-in for an RNA operator property).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub kind: &'static str, pub label: &'static str }
pub const fn prop(identifier: &'static str, kind: &'static str, label: &'static str) -> PropertyDef {
    PropertyDef { identifier, kind, label }
}
/// Operator type definition table entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub flags: &'static [&'static str], pub properties: &'static [PropertyDef],
}
pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef{idname:"PROJECT_OT_new",name:"New Project",description:"Create a new project",flags:&[],
        properties:&[prop("name","string","Name"),prop("directory","dirpath","Project Root Folder"),
            prop("update_directory_from_name","boolean","Update Directory From Name"),
            prop("existing_directory","enum","Existing Directory"),
            prop("use_factory_startup","boolean","Factory Startup"),prop("skip_save_check","boolean","Skip Save Check")]},
    OperatorDef{idname:"PROJECT_OT_open",name:"Open Project...",description:"Open a project, starting a new file in it",flags:&[],
        properties:&[prop("directory","dirpath","Directory"),prop("use_factory_startup","boolean","Factory Startup"),
            prop("skip_save_check","boolean","Skip Save Check")]},
    OperatorDef{idname:"PROJECT_OT_close",name:"Close Project",description:"Close the active project, starting a new file",flags:&[],
        properties:&[prop("use_factory_startup","boolean","Factory Startup"),prop("skip_save_check","boolean","Skip Save Check")]},
    OperatorDef{idname:"PROJECT_OT_config_save",name:"Save Project Config",description:"Save the current project config to disk",flags:&[],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_asset_library_add",name:"Add Asset Library",description:"Add a directory to be used by the Project as source of assets",
        flags:&["OPTYPE_INTERNAL","OPTYPE_REGISTER"],properties:&[prop("directory","dirpath","Directory")]},
    OperatorDef{idname:"PROJECT_OT_asset_library_remove",name:"Remove Asset Library",description:"Remove a path to a .blend file, so the Asset Browser will not attempt to show it anymore",
        flags:&["OPTYPE_INTERNAL"],properties:&[prop("index","int","Index")]},
    OperatorDef{idname:"PROJECT_OT_variable_add",name:"Add Variable",description:"Add a new variable to the current project",
        flags:&["OPTYPE_INTERNAL"],properties:&[prop("variable_type","enum","Type")]},
    OperatorDef{idname:"PROJECT_OT_variable_remove",name:"Remove Variable",description:"Remove the active variable from the current project",
        flags:&["OPTYPE_INTERNAL"],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_variable_move",name:"Move Variable",description:"Move the active variable up or down in the list of variables",
        flags:&["OPTYPE_INTERNAL"],properties:&[prop("direction","enum","Direction")]},
];
/// Variable kinds offered when adding a project variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VariableType { String, Path, Bool, Int, Float }
/// Move direction for the active variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectionType { Up, Down }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectVariable { pub name: String, pub var_type: VariableType, pub value: String }
/// Project state stand-in mutated by the operators.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Project {
    pub name: String, pub root_directory: String,
    pub asset_libraries: Vec<String>, pub variables: Vec<ProjectVariable>,
    pub active_variable: Option<usize>, pub dirty: bool, pub is_open: bool,
}
impl Project {
    pub fn has_valid_project(&self) -> bool { self.is_open && !self.root_directory.is_empty() }
    fn mark_dirty(&mut self) { self.dirty = true; }
    pub fn config_save(&mut self) -> bool { if !self.has_valid_project() { return false; } self.dirty = false; true }
    pub fn close(&mut self) { *self = Project::default(); }
    pub fn asset_library_add(&mut self, directory: &str) -> bool {
        if directory.is_empty() || self.asset_libraries.iter().any(|d| d == directory) { return false; }
        self.asset_libraries.push(directory.to_string()); self.mark_dirty(); true
    }
    pub fn asset_library_remove(&mut self, index: usize) -> bool {
        if index >= self.asset_libraries.len() { return false; }
        self.asset_libraries.remove(index); self.mark_dirty(); true
    }
    pub fn variable_add(&mut self, var_type: VariableType) -> usize {
        let mut n = self.variables.len() + 1;
        let mut name = format!("Variable {n}");
        while self.variables.iter().any(|v| v.name == name) { n += 1; name = format!("Variable {n}"); }
        self.variables.push(ProjectVariable{name, var_type, value: String::new()});
        self.active_variable = Some(self.variables.len() - 1); self.mark_dirty();
        self.variables.len() - 1
    }
    pub fn variable_remove(&mut self) -> bool {
        let Some(active) = self.active_variable else { return false };
        if active >= self.variables.len() { return false; }
        self.variables.remove(active);
        self.active_variable = if self.variables.is_empty() { None }
            else { Some(active.min(self.variables.len() - 1)) };
        self.mark_dirty(); true
    }
    pub fn variable_move(&mut self, direction: DirectionType) -> bool {
        let Some(active) = self.active_variable else { return false };
        let target = match direction { DirectionType::Up => active.checked_sub(1),
            DirectionType::Down => (active + 1 < self.variables.len()).then_some(active + 1) };
        let Some(target) = target else { return false };
        self.variables.swap(active, target); self.active_variable = Some(target); self.mark_dirty(); true
    }
}
/// Trimmed project name; empty when unset.
pub fn new_project_name_get(name: Option<&str>) -> String { name.map(|n| n.trim().to_string()).unwrap_or_default() }
/// Name derived from a directory basename.
pub fn new_project_name_from_directory(directory: &str) -> String {
    directory.trim_end_matches('/').rsplit('/').next().unwrap_or("").to_string()
}
/// Whether an existing parent directory of the blend file is being reused
/// (no explicit directory chosen and a blend file path exists).
pub fn new_project_use_existing_directory(directory: &str, blendfile_path: &str) -> bool {
    directory.is_empty() && !blendfile_path.is_empty()
}
/// Candidate existing directories: blend file folder and its parents, up to
/// (and including) the home directory when it contains them.
pub fn existing_directory_candidates(blendfile_path: &str, home: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    let mut dir = blendfile_path.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
    while !dir.is_empty() {
        out.push(dir.clone());
        if let Some(home) = home { if dir == home { break; } }
        match dir.rsplit_once('/') { Some((parent, _)) if !parent.is_empty() => dir = parent.to_string(), _ => break }
    }
    out
}
/// Rename the directory along with the project when it matched the old name.
/// Returns the new directory, or `None` when no rename applies / name invalid.
pub fn directory_renamed_for_name(directory: &str, old_name: &str, new_name: &str) -> Option<String> {
    if new_name.is_empty() || new_name.contains('/') { return None; }
    let trimmed = directory.trim_end_matches('/');
    if new_project_name_from_directory(trimmed) != old_name { return None; }
    match trimmed.rsplit_once('/') {
        Some((parent, _)) => Some(format!("{parent}/{new_name}")),
        None => Some(new_name.to_string()),
    }
}
/// First free `parent/name`, `parent/name 2`, ... given an existence check.
pub fn first_free_directory(parent: &str, name: &str, exists: impl Fn(&str) -> bool) -> String {
    let base = format!("{}/{name}", parent.trim_end_matches('/'));
    if !exists(&base) { return base; }
    for number in 2.. { let cand = format!("{base} {number}"); if !exists(&cand) { return cand; } }
    unreachable!()
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn variables_and_libraries(){
   let mut p = Project{is_open:true, root_directory:"/tmp/proj".into(), ..Default::default()};
   assert!(p.asset_library_add("/assets")); assert!(!p.asset_library_add("/assets"));
   p.variable_add(VariableType::String); p.variable_add(VariableType::Path);
   assert!(p.variable_move(DirectionType::Up)); assert_eq!(p.active_variable, Some(0));
   assert!(p.variable_remove()); assert_eq!(p.variables.len(),1);
   assert!(p.config_save()); assert!(!p.dirty);
 }
 #[test] fn naming_helpers(){
   assert_eq!(new_project_name_from_directory("/a/b/MyProj/"), "MyProj");
   assert_eq!(directory_renamed_for_name("/a/Old","Old","New").as_deref(), Some("/a/New"));
   assert_eq!(first_free_directory("/p","Proj",|d| d=="/p/Proj"), "/p/Proj 2");
   assert_eq!(existing_directory_candidates("/home/u/proj/file.blend", Some("/home/u")),
     vec!["/home/u/proj","/home/u"]);
 }
}
