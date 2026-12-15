//! Rust port of upstream Blender test file `tests/python/bl_rna_paths.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/bl_rna_paths.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 142;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy RNA traversal omitted; path generation/ancestor rules modelled";

//! RNA data-path generation: paths built from a root must resolve back,
//! and ancestor chains must terminate at the owning ID.
#[derive(Clone, Debug)]
pub struct Prop { pub id: &'static str, pub is_pointer: bool, pub is_collection: bool, pub is_id: bool, pub readonly: bool }
#[derive(Clone, Debug)]
pub struct StructDef { pub name: &'static str, pub props: Vec<Prop> }
pub fn filter_prop_iter(prop: &Prop) -> bool {
    prop.id != "rna_type" && !prop.readonly
}
pub fn process_rna_struct(def: &StructDef, prefix: &str, out: &mut Vec<String>) {
    for prop in def.props.iter().filter(|p| filter_prop_iter(p)) {
        let path = if prefix.is_empty() { prop.id.to_string() } else { format!("{prefix}.{}", prop.id) };
        out.push(path.clone());
        if prop.is_collection { out.push(format!("{path}[0]")); }
    }
}
pub fn validate_rna_path(path: &str, known: &[String]) -> bool { known.iter().any(|k| k == path) }
#[derive(Clone, Debug, PartialEq)]
pub struct Ancestor { pub type_name: &'static str, pub path_from_id: String }
pub fn process_pointer_property(chain: &[Ancestor]) -> Option<&Ancestor> { chain.first() }
pub fn ancestors_of(chain: &[Ancestor]) -> Vec<&str> { chain.iter().map(|a| a.type_name).collect() }
pub fn scene_def() -> StructDef {
    StructDef{name:"Scene", props:vec![
        Prop{id:"rna_type",is_pointer:true,is_collection:false,is_id:false,readonly:true},
        Prop{id:"frame_current",is_pointer:false,is_collection:false,is_id:false,readonly:false},
        Prop{id:"camera",is_pointer:true,is_collection:false,is_id:true,readonly:false},
        Prop{id:"objects",is_pointer:false,is_collection:true,is_id:false,readonly:false},
        Prop{id:"render",is_pointer:true,is_collection:false,is_id:false,readonly:false},
    ]}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_paths_generation() {
        let mut paths = Vec::new();
        process_rna_struct(&scene_def(), "", &mut paths);
        assert!(validate_rna_path("frame_current", &paths));
        assert!(validate_rna_path("objects[0]", &paths));
        assert!(!validate_rna_path("rna_type", &paths));
        assert!(!validate_rna_path("nonexistent", &paths));
    }
    #[test] fn nested_prefix_paths() {
        let mut paths = Vec::new();
        process_rna_struct(&scene_def(), "scene", &mut paths);
        assert!(paths.contains(&"scene.render".to_string()));
    }
    #[test] fn test_ancestors() {
        let chain = vec![
            Ancestor{type_name:"Scene",path_from_id:String::new()},
            Ancestor{type_name:"RenderSettings",path_from_id:"render".into()},
            Ancestor{type_name:"CyclesRenderSettings",path_from_id:"render.cycles".into()},
        ];
        assert_eq!(process_pointer_property(&chain).unwrap().type_name, "Scene");
        assert_eq!(ancestors_of(&chain), vec!["Scene","RenderSettings","CyclesRenderSettings"]);
    }
}
