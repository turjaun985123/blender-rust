//! Project space type: regions, operators and lifecycle callbacks.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_project/space_project.cc";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written-partial: region drawing/layout, panel categories and blend file IO omitted";

/// Region type definition (stand-in for ARegionType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionDef { pub region_type: &'static str, pub flags: &'static [&'static str],
    pub init: &'static str, pub draw: &'static str, pub listener: &'static str }
/// Space type definition (stand-in for SpaceType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpaceDef { pub space_id: &'static str, pub regions: &'static [RegionDef],
    pub operators: &'static [&'static str], pub keymap: &'static str }

pub const SPACE_PROJECT: &str = "SPACE_PROJECT";
pub const REGIONS: &[RegionDef] = &[
    RegionDef{region_type:"RGN_TYPE_HEADER",flags:&[],init:"project_header_region_init",
        draw:"project_header_region_draw",listener:"project_header_region_listener"},
    RegionDef{region_type:"RGN_TYPE_UI",flags:&["UsePanelCategories"],init:"project_navigation_region_init",
        draw:"project_navigation_region_draw",listener:"project_navigation_region_listener"},
    RegionDef{region_type:"RGN_TYPE_EXECUTE",flags:&["HideSinglePanelCategories"],init:"project_execute_region_init",
        draw:"",listener:"project_execute_region_listener"},
    RegionDef{region_type:"RGN_TYPE_WINDOW",flags:&[],init:"project_main_region_init",
        draw:"project_main_region_draw",listener:"project_main_region_listener"},
];
pub const OPERATOR_IDNAMES: &[&str] = &[
    "PROJECT_OT_new","PROJECT_OT_open","PROJECT_OT_close","PROJECT_OT_config_save",
    "PROJECT_OT_asset_library_add","PROJECT_OT_asset_library_remove",
    "PROJECT_OT_variable_add","PROJECT_OT_variable_remove","PROJECT_OT_variable_move",
    "PROJECT_OT_splash_image_create","PROJECT_OT_splash_image_clear"];
pub fn ed_spacetype_project() -> SpaceDef {
    SpaceDef{space_id:SPACE_PROJECT, regions:REGIONS, operators:OPERATOR_IDNAMES, keymap:"project_keymap"}
}
/// Space instance stand-in: created with header/UI/execute/window regions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceProject { pub space_type: &'static str, pub region_types: Vec<&'static str> }
impl SpaceProject {
    pub fn new() -> Self { Self{space_type:SPACE_PROJECT,
        region_types:vec!["RGN_TYPE_HEADER","RGN_TYPE_UI","RGN_TYPE_EXECUTE","RGN_TYPE_WINDOW"]} }
    pub fn has_region(&self, region_type: &str) -> bool { self.region_types.contains(&region_type) }
}
impl Default for SpaceProject { fn default() -> Self { Self::new() } }
/// Execute region only polls when a project is open.
pub fn execute_region_poll(has_project: bool) -> bool { has_project }
#[cfg(test)] mod tests { use super::*;
 #[test] fn space_definition(){ let s=ed_spacetype_project();
   assert_eq!(s.regions.len(),4); assert_eq!(s.operators.len(),11);
   assert!(SpaceProject::new().has_region("RGN_TYPE_EXECUTE")); }
}
