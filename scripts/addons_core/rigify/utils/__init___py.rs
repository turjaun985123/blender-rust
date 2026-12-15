//! Legacy forwarding-import table for rigify.utils (backwards compat).
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/__init__.py";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";
pub const MODULES: &[&str] = &["errors","misc","rig","naming","bones","collections","layers","widgets","widgets_basic","widgets_special"];
/// (source module, exported name, public alias) — complete forwarding table.
pub const FORWARDING_IMPORTS: &[(&str,&str,&str)] = &[
 ("errors","MetarigError","MetarigError"),
 ("misc","angle_on_plane","angle_on_plane"),("misc","linsrgb_to_srgb","linsrgb_to_srgb"),
 ("misc","gamma_correct","gamma_correct"),("misc","copy_attributes","copy_attributes"),
 ("naming","ORG_PREFIX","ORG_PREFIX"),("naming","MCH_PREFIX","MCH_PREFIX"),
 ("naming","DEF_PREFIX","DEF_PREFIX"),("naming","ROOT_NAME","ROOT_NAME"),
 ("naming","strip_trailing_number","strip_trailing_number"),("naming","unique_name","unique_name"),
 ("naming","org_name","org_name"),("naming","strip_org","strip_org"),
 ("naming","strip_mch","strip_mch"),("naming","strip_def","strip_def"),
 ("naming","org","org"),("naming","make_original_name","make_original_name"),
 ("naming","mch","mch"),("naming","make_mechanism_name","make_mechanism_name"),
 ("naming","deformer","deformer"),("naming","make_deformer_name","make_deformer_name"),
 ("naming","insert_before_lr","insert_before_lr"),("naming","random_id","random_id"),
 ("bones","new_bone","new_bone"),("bones","flip_bone","flip_bone"),("bones","put_bone","put_bone"),
 ("bones","align_bone_roll","align_bone_roll"),("bones","align_bone_x_axis","align_bone_x_axis"),
 ("bones","align_bone_z_axis","align_bone_z_axis"),("bones","align_bone_y_axis","align_bone_y_axis"),
 ("widgets","WGT_PREFIX","WGT_PREFIX"),("widgets","obj_to_bone","obj_to_bone"),
 ("widgets","create_widget","create_widget"),("widgets","write_widget","write_widget"),
 ("widgets","create_circle_polygon","create_circle_polygon"),
 ("widgets_basic","create_line_widget","create_line_widget"),
 ("widgets_basic","create_circle_widget","create_circle_widget"),
 ("widgets_basic","create_cube_widget","create_cube_widget"),
 ("widgets_basic","create_chain_widget","create_chain_widget"),
 ("widgets_basic","create_sphere_widget","create_sphere_widget"),
 ("widgets_basic","create_limb_widget","create_limb_widget"),
 ("widgets_basic","create_bone_widget","create_bone_widget"),
 ("widgets_special","create_compass_widget","create_compass_widget"),
 ("widgets_special","create_root_widget","create_root_widget"),
 ("widgets_special","create_neck_bend_widget","create_neck_bend_widget"),
 ("widgets_special","create_neck_tweak_widget","create_neck_tweak_widget"),
 ("rig","RIG_DIR","RIG_DIR"),("rig","METARIG_DIR","METARIG_DIR"),("rig","TEMPLATE_DIR","TEMPLATE_DIR"),
 ("rig","outdated_types","outdated_types"),("rig","upgrade_metarig_types","upgrade_metarig_types"),
 ("rig","write_metarig","write_metarig"),("rig","get_resource","get_resource"),
 ("rig","connected_children_names","connected_children_names"),
 ("rig","has_connected_children","has_connected_children"),
 ("layers","ControlLayersOption","ControlLayersOption"),
 ("bones","copy_bone","copy_bone_simple"),("bones","_legacy_copy_bone","copy_bone"),
 ("bones","_legacy_make_nonscaling_child","make_nonscaling_child"),
];
pub fn lookup_alias(alias: &str) -> Option<(&'static str,&'static str)> {
    FORWARDING_IMPORTS.iter().find(|e| e.2==alias).map(|e| (e.0,e.1))
}
pub fn exports_from(module: &str) -> Vec<&'static str> {
    FORWARDING_IMPORTS.iter().filter(|e| e.0==module).map(|e| e.2).collect()
}
#[cfg(test)]
mod tests { use super::*;
 #[test] fn table() { assert_eq!(lookup_alias("copy_bone"), Some(("bones","_legacy_copy_bone")));
  assert_eq!(MODULES.len(),10); assert!(exports_from("naming").contains(&"random_id")); } }
