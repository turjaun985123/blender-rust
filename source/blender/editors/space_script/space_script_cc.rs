//! Script space type: header/window regions and lifecycle callbacks.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_script/space_script.cc";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: region drawing, ID iteration and blend file IO omitted";

/// Region type definition (stand-in for ARegionType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionDef { pub region_type: &'static str, pub flags: &'static [&'static str],
    pub init: &'static str, pub draw: &'static str, pub listener: &'static str }
/// Space type definition (stand-in for SpaceType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpaceDef { pub space_id: &'static str, pub regions: &'static [RegionDef],
    pub operators: &'static [&'static str], pub keymap: &'static str }

pub const SPACE_SCRIPT: &str = "SPACE_SCRIPT";
pub const REGIONS: &[RegionDef] = &[
    RegionDef{region_type:"RGN_TYPE_HEADER",flags:&[],init:"script_header_region_init",
        draw:"script_header_region_draw",listener:""},
    RegionDef{region_type:"RGN_TYPE_WINDOW",flags:&[],init:"script_main_region_init",
        draw:"script_main_region_draw",listener:"script_main_region_listener"},
];
pub fn ed_spacetype_script() -> SpaceDef {
    SpaceDef{space_id:SPACE_SCRIPT, regions:REGIONS,
        operators:&["SCRIPT_OT_python_file_run","SCRIPT_OT_reload"], keymap:"Script"}
}
/// Space instance stand-in; the script space is deprecated but still loadable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceScript { pub space_type: &'static str, pub region_types: Vec<&'static str>,
    pub script_id_name: Option<String> }
impl SpaceScript {
    pub fn new() -> Self { Self{space_type:SPACE_SCRIPT,
        region_types:vec!["RGN_TYPE_HEADER","RGN_TYPE_WINDOW"], script_id_name:None} }
    /// IDs referenced by the space (for foreach-id / blend write).
    pub fn referenced_ids(&self) -> Vec<&str> {
        self.script_id_name.as_deref().into_iter().collect()
    }
}
impl Default for SpaceScript { fn default() -> Self { Self::new() } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn space_definition(){ assert_eq!(ed_spacetype_script().regions.len(),2);
   assert!(SpaceScript::new().referenced_ids().is_empty()); }
}
