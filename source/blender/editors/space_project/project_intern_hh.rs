//! Internal declarations for the project space operators.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_project/project_intern.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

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
    OperatorDef{idname:"PROJECT_OT_new",name:"New Project",description:"Create a new project",flags:&[],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_open",name:"Open Project...",description:"Open a project, starting a new file in it",flags:&[],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_close",name:"Close Project",description:"Close the active project, starting a new file",flags:&[],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_config_save",name:"Save Project Config",description:"Save the current project config to disk",flags:&[],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_asset_library_add",name:"Add Asset Library",description:"Add a directory to be used by the Project as source of assets",flags:&["OPTYPE_INTERNAL","OPTYPE_REGISTER"],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_asset_library_remove",name:"Remove Asset Library",description:"Remove a path to a .blend file, so the Asset Browser will not attempt to show it anymore",flags:&["OPTYPE_INTERNAL"],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_variable_add",name:"Add Variable",description:"Add a new variable to the current project",flags:&["OPTYPE_INTERNAL"],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_variable_remove",name:"Remove Variable",description:"Remove the active variable from the current project",flags:&["OPTYPE_INTERNAL"],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_variable_move",name:"Move Variable",description:"Move the active variable up or down in the list of variables",flags:&["OPTYPE_INTERNAL"],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_splash_image_create",name:"Create Splash Artwork",description:"Set the project splash artwork from an image file",flags:&["OPTYPE_INTERNAL"],properties:&[]},
    OperatorDef{idname:"PROJECT_OT_splash_image_clear",name:"Clear Splash Artwork",description:"Clear the project custom splash artwork",flags:&["OPTYPE_INTERNAL"],properties:&[]},
];
#[cfg(test)] mod tests { use super::*;
 #[test] fn eleven_operators_declared(){ assert_eq!(OPERATORS.len(),11);
   assert!(find_operator("PROJECT_OT_variable_move").is_some()); }
}
