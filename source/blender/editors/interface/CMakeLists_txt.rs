//! Build definition for `bf_editor_interface`: include dirs, source
//! list, link libraries, compile definitions from build options, the
//! `bf_rna` dependency (for RNA_prototypes.hh) and the optional gtest
//! suite. Tables plus the option->definition logic are real; CMake
//! execution itself is out of scope for a Rust mirror.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 189;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_interface";
pub const TEST_SUITE_NAME: &str = "interface";
pub const TEST_SRC: &[&str] = &["interface_ops_test.cc"];
pub const TEST_LIB: &[&str] = &["PRIVATE bf::intern::clog"];
/// `add_dependencies(bf_editor_interface bf_rna)`.
pub const DEPENDS_ON: &[&str] = &["bf_rna"];

pub const INC: &[&str] = &[
    ".",
    "../asset",
    "../include",
    "../../animrig",
    "../../makesrna",
    "../../python",
    "../../../../intern/ghost",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];

pub const INC_SYS: &[&str] = &[];

pub const SRC: &[&str] = &[
    "buttons/interface_label.cc",
    "buttons/interface_label_markdown.cc",
    "buttons/interface_textbox.cc",
    "eyedroppers/eyedropper_bone.cc",
    "eyedroppers/eyedropper_color.cc",
    "eyedroppers/eyedropper_colorband.cc",
    "eyedroppers/eyedropper_datablock.cc",
    "eyedroppers/eyedropper_depth.cc",
    "eyedroppers/eyedropper_driver.cc",
    "eyedroppers/eyedropper_grease_pencil_color.cc",
    "eyedroppers/interface_eyedropper.cc",
    "interface.cc",
    "interface_align.cc",
    "interface_anim.cc",
    "interface_button_group.cc",
    "interface_button_sections.cc",
    "interface_context_menu.cc",
    "interface_context_path.cc",
    "interface_drag.cc",
    "interface_draw.cc",
    "interface_drop.cc",
    "interface_dropboxes.cc",
    "interface_handlers.cc",
    "interface_icons.cc",
    "interface_icons_event.cc",
    "interface_layout.cc",
    "interface_ops.cc",
    "interface_ops_color.cc",
    "interface_panel.cc",
    "interface_query.cc",
    "regions/interface_region_color_picker.cc",
    "regions/interface_region_hud.cc",
    "regions/interface_region_menu_pie.cc",
    "regions/interface_region_menu_popup.cc",
    "regions/interface_region_popover.cc",
    "regions/interface_region_popup.cc",
    "regions/interface_region_search.cc",
    "regions/interface_region_tooltip.cc",
    "regions/interface_regions.cc",
    "interface_string_search.cc",
    "interface_style.cc",
    "templates/interface_template_asset_shelf_popover.cc",
    "templates/interface_template_attribute_search.cc",
    "templates/interface_template_bone_collection_tree.cc",
    "templates/interface_template_cache_file.cc",
    "templates/interface_template_color_management.cc",
    "templates/interface_template_color_picker.cc",
    "templates/interface_template_color_ramp.cc",
    "templates/interface_template_component_menu.cc",
    "templates/interface_template_constraint.cc",
    "templates/interface_template_curve_mapping.cc",
    "templates/interface_template_curve_profile.cc",
    "templates/interface_template_dynamic_override_tree.cc",
    "templates/interface_template_event.cc",
    "templates/interface_template_filepath.cc",
    "templates/interface_template_grease_pencil_layer_search.cc",
    "templates/interface_template_grease_pencil_layer_tree.cc",
    "templates/interface_template_icon.cc",
    "templates/interface_template_id.cc",
    "templates/interface_template_keymap.cc",
    "templates/interface_template_layers.cc",
    "templates/interface_template_light_linking.cc",
    "templates/interface_template_list.cc",
    "templates/interface_template_matrix.cc",
    "templates/interface_template_modifiers.cc",
    "templates/interface_template_node_inputs.cc",
    "templates/interface_template_node_tree_interface.cc",
    "templates/interface_template_operator_property.cc",
    "templates/interface_template_preview.cc",
    "templates/interface_template_project_asset_libraries_tree.cc",
    "templates/interface_template_project_splash.cc",
    "templates/interface_template_recent_files.cc",
    "templates/interface_template_running_jobs.cc",
    "templates/interface_template_scene_compositor_effects.cc",
    "templates/interface_template_scopes.cc",
    "templates/interface_template_search.cc",
    "templates/interface_template_search_menu.cc",
    "templates/interface_template_search_operator.cc",
    "templates/interface_template_shader_fx.cc",
    "templates/interface_template_status.cc",
    "templates/interface_template_strip_modifiers.cc",
    "templates/interface_templates.cc",
    "interface_undo.cc",
    "interface_utils.cc",
    "interface_widgets.cc",
    "resources.cc",
    "view2d/view2d.cc",
    "view2d/view2d_draw.cc",
    "view2d/view2d_edge_pan.cc",
    "view2d/view2d_gizmo_navigate.cc",
    "view2d/view2d_ops.cc",
    "views/abstract_view.cc",
    "views/abstract_view_item.cc",
    "views/grid_view.cc",
    "views/interface_view.cc",
    "views/tree_view.cc",
    "buttons/interface_label.hh",
    "buttons/interface_label_markdown.hh",
    "buttons/interface_textbox.hh",
    "eyedroppers/eyedropper_intern.hh",
    "templates/interface_templates_intern.hh",
    "interface_intern.hh",
    "regions/interface_regions_intern.hh",
    "view2d/view2d_intern.hh",
];

pub const LIB: &[&str] = &[
    "PRIVATE bf::asset_system",
    "PRIVATE bf::blenfont",
    "PRIVATE bf::blenkernel",
    "PRIVATE bf::blenlib",
    "PRIVATE bf::blenloader",
    "PRIVATE bf::blentranslation",
    "PRIVATE bf::bmesh",
    "PRIVATE bf::depsgraph",
    "PRIVATE bf::dna",
    "PRIVATE bf::draw",
    "bf_editor_datafiles",
    "bf_editor_id_management",
    "PRIVATE bf::functions",
    "PRIVATE bf::gpu",
    "PRIVATE bf::imbuf",
    "PRIVATE bf::imbuf::movie",
    "PRIVATE bf::imbuf::opencolorio",
    "PRIVATE bf::intern::clog",
    "PRIVATE bf::intern::guardedalloc",
    "PRIVATE bf::animrig",
    "PRIVATE bf::nodes",
    "PRIVATE bf::render",
    "PRIVATE bf::sequencer",
    "PRIVATE bf::windowmanager",
    "PRIVATE bf::extern::md4c",
];

/// Build options that add compile definitions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_international: bool,
    pub with_headless: bool,
    pub with_python: bool,
    pub with_input_ime: bool,
    pub with_gtests: bool,
}

impl BuildOptions {
    pub fn definitions(&self) -> Vec<&'static str> {
        let mut defs = Vec::new();
        if self.with_international { defs.push("WITH_INTERNATIONAL"); }
        if self.with_headless { defs.push("WITH_HEADLESS"); }
        if self.with_python { defs.push("WITH_PYTHON"); }
        if self.with_input_ime { defs.push("WITH_INPUT_IME"); }
        defs
    }
    pub fn builds_test_suite(&self) -> bool { self.with_gtests }
}

/// Sources grouped by subdirectory (buttons/, eyedroppers/, ...).
pub fn sources_in(subdir: &str) -> Vec<&'static str> {
    SRC.iter().copied().filter(|s| s.starts_with(subdir)).collect()
}
pub fn is_header(src: &str) -> bool { src.ends_with(".hh") || src.ends_with(".h") }
pub fn translation_units() -> Vec<&'static str> {
    SRC.iter().copied().filter(|s| s.ends_with(".cc")).collect()
}
/// Link libraries without the PRIVATE keyword.
pub fn link_libraries() -> Vec<&'static str> {
    LIB.iter().map(|l| l.strip_prefix("PRIVATE ").unwrap_or(l)).collect()
}
pub fn private_libraries() -> Vec<&'static str> {
    LIB.iter().filter(|l| l.starts_with("PRIVATE "))
        .map(|l| l.strip_prefix("PRIVATE ").unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        assert!(SRC.contains(&"interface_layout.cc"));
        assert!(SRC.contains(&"eyedroppers/eyedropper_color.cc"));
        assert!(translation_units().len() > 90);
        assert!(sources_in("templates/").len() > 20);
        assert!(link_libraries().contains(&"bf::extern::md4c"));
        assert!(private_libraries().len() < LIB.len());
        assert!(INC.iter().any(|i| i.contains("makesrna")));
    }
    #[test]
    fn option_definitions() {
        let opts = BuildOptions { with_python: true, with_gtests: true, ..Default::default() };
        assert_eq!(opts.definitions(), ["WITH_PYTHON"]);
        assert!(opts.builds_test_suite());
        assert!(BuildOptions::default().definitions().is_empty());
    }
}
