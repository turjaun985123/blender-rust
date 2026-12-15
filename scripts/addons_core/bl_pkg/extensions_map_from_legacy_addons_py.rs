//! Legacy add-on to extension mapping: a data file evaluated directly
//! (not imported), kept so upgrades from 4.1 can offer the extension
//! replacements of formerly bundled add-ons. The full table is data here;
//! lookups and migration planning are logic over it.
//! SPDX-License-Identifier: GPL-2.0-or-later
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/extensions_map_from_legacy_addons.py";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

pub const REMOTE_URL: &str = "https://extensions.blender.org/api/v1/extensions";

/// (legacy add-on module, extension id, display name) for every entry.
pub const EXTENSIONS: &[(&str, &str, &str)] = &[
    ("add_camera_rigs", "add_camera_rigs", "Add Camera Rigs"),
    ("add_curve_extra_objects", "extra_curve_objects", "Extra Curve Objects"),
    ("add_curve_ivygen", "ivygen", "IvyGen"),
    ("add_curve_sapling", "sapling_tree_gen", "Sapling Tree Gen"),
    ("add_mesh_BoltFactory", "boltfactory", "BoltFactory"),
    ("add_mesh_discombobulator", "discombobulator", "Discombobulator"),
    ("add_mesh_extra_objects", "extra_mesh_objects", "Extra Mesh Objects"),
    ("add_mesh_geodesic_domes", "geodesic_domes", "Geodesic Domes"),
    ("amaranth", "amaranth", "Amaranth Toolset"),
    ("animation_add_corrective_shape_key", "corrective_shape_keys", "Corrective Shape Keys"),
    ("animation_animall", "animall", "AnimAll"),
    ("ant_landscape", "antlandscape", "A.N.T.Landscape"),
    ("archimesh", "archimesh", "Archimesh"),
    ("blender_id", "blender_id_authentication", "Blender ID authentication"),
    ("btrace", "btracer", "BTracer"),
    ("camera_turnaround", "turnaround_camera", "Turnaround Camera"),
    ("curve_assign_shapekey", "assign_shape_keys", "Assign Shape Keys"),
    ("curve_simplify", "simplify_curves_plus", "Simplify Curves+"),
    ("curve_tools", "curve_tools", "Curve Tools"),
    ("development_edit_operator", "edit_operator_source", "Edit Operator Source"),
    ("development_icon_get", "icon_viewer", "Icon Viewer"),
    ("development_iskeyfree", "is_key_free", "Is key Free"),
    ("greasepencil_tools", "grease_pencil_tools", "Grease Pencil Tools"),
    ("io_anim_camera", "export_camera_animation", "Export Camera Animation"),
    ("io_anim_nuke_chan", "nuke_animation_format_chan", "Nuke Animation Format (.chan)"),
    ("io_export_dxf", "export_autocad_dxf_format_dxf", "Export Autocad DXF Format (.dxf)"),
    ("io_export_paper_model", "export_paper_model", "Export Paper Model"),
    ("io_export_pc2", "export_pointcache_formatpc2", "Export Pointcache Format(.pc2)"),
    ("io_import_BrushSet", "import_brushset", "Import BrushSet"),
    ("io_import_dxf", "import_autocad_dxf_format_dxf", "Import AutoCAD DXF Format (.dxf)"),
    ("io_import_palette", "import_palettes", "Import Palettes"),
    ("io_mesh_atomic", "atomic_blender_pdb_xyz", "Atomic Blender PDB/XYZ"),
    ("io_scene_3ds", "autodesk_3ds_format", "Autodesk 3DS format"),
    ("io_shape_mdd", "newtek_mdd_format", "NewTek MDD format"),
    ("lighting_dynamic_sky", "dynamic_sky", "Dynamic Sky"),
    ("lighting_tri_lights", "tri_lighting", "Tri-lighting"),
    ("magic_uv", "magic_uv", "Magic UV"),
    ("materials_library_vx", "material_library", "Material Library"),
    ("materials_utils", "material_utilities", "Material Utilities"),
    ("measureit", "measureit", "MeasureIt"),
    ("mesh_auto_mirror", "auto_mirror", "Auto Mirror"),
    ("mesh_bsurfaces", "bsurfaces_gpl_edition", "Bsurfaces GPL Edition"),
    ("mesh_f2", "f2", "F2"),
    ("mesh_inset", "inset_straight_skeleton", "Inset Straight Skeleton"),
    ("mesh_looptools", "looptools", "LoopTools"),
    ("mesh_snap_utilities_line", "snap_utilities_line", "Snap_Utilities_Line"),
    ("mesh_tiny_cad", "tinycad_mesh_tools", "tinyCAD Mesh tools"),
    ("mesh_tissue", "tissue", "Tissue"),
    ("mesh_tools", "edit_mesh_tools", "Edit Mesh Tools"),
    ("node_arrange", "node_arrange", "Node Arrange"),
    ("node_presets", "node_presets", "Node Presets"),
    ("object_boolean_tools", "bool_tool", "Bool Tool"),
    ("object_carver", "carver", "Carver"),
    ("object_collection_manager", "collection_manager", "Collection Manager"),
    ("object_color_rules", "object_color_rules", "Object Color Rules"),
    ("object_edit_linked", "edit_linked_library", "Edit Linked Library"),
    ("object_fracture_cell", "cell_fracture", "Cell Fracture"),
    ("object_print3d_utils", "print3d_toolbox", "3D-Print Toolbox"),
    ("object_scatter", "scatter_objects", "Scatter Objects"),
    ("object_skinify", "skinify_rig", "Skinify Rig"),
    ("paint_palette", "paint_palettes", "Paint Palettes"),
    ("power_sequencer", "power_sequencer", "Power Sequencer"),
    ("precision_drawing_tools", "precision_drawing_tools_pdt", "Precision Drawing Tools (PDT)"),
    ("real_snow", "real_snow", "Real Snow"),
    ("render_copy_settings", "copy_render_settings", "Copy Render Settings"),
    ("render_freestyle_svg", "freestyle_svg_exporter", "Freestyle SVG Exporter"),
    ("render_povray", "pov_at_ble", "POV@Ble"),
    ("render_ui_animation_render", "ui_animation_render", "UI Animation Render"),
    ("space_clip_editor_refine_solution", "refine_tracking_solution", "Refine tracking solution"),
    ("space_view3d_3d_navigation", "navigation", "3D Navigation"),
    ("space_view3d_align_tools", "align_tools", "Align Tools"),
    ("space_view3d_brush_menus", "dynamic_brush_menus", "Dynamic Brush Menus"),
    ("space_view3d_copy_attributes", "copy_attributes_menu", "Copy Attributes Menu"),
    ("space_view3d_math_vis", "math_vis_console", "Math Vis (Console)"),
    ("space_view3d_modifier_tools", "modifier_tools", "Modifier Tools"),
    ("space_view3d_pie_menus", "viewport_pie_menus", "3D Viewport Pie Menus"),
    ("space_view3d_spacebar_menu", "dynamic_context_menu", "Dynamic Context Menu"),
    ("space_view3d_stored_views", "stored_views", "Stored Views"),
    ("storypencil", "storypencil_storyboard_tools", "Storypencil - Storyboard Tools"),
    ("sun_position", "sun_position", "Sun Position"),
    ("system_blend_info", "scene_information", "Scene Information"),
    ("system_demo_mode", "demo_mode", "Demo Mode"),
    ("system_property_chart", "property_chart", "Property Chart"),
    ("vdm_brush_baker", "vdm_brush_baker", "VDM Brush Baker"),
];

/// Extension id + display name for a legacy add-on module name.
pub fn lookup(legacy_module: &str) -> Option<(&'static str, &'static str)> {
    EXTENSIONS.iter().find(|(k, _, _)| *k == legacy_module).map(|(_, id, name)| (*id, *name))
}
/// Legacy modules that map to a given extension id (usually one).
pub fn legacy_modules_for(extension_id: &str) -> Vec<&'static str> {
    EXTENSIONS.iter().filter(|(_, id, _)| *id == extension_id).map(|(k, _, _)| *k).collect()
}
pub fn is_legacy_addon(module: &str) -> bool { lookup(module).is_some() }

/// Migration plan for a set of enabled legacy add-ons: the extensions to
/// offer/install, de-duplicated by extension id in first-seen order, plus
/// the legacy names with no known replacement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MigrationPlan {
    pub install: Vec<(&'static str, &'static str)>,
    pub unmapped: Vec<String>,
}
pub fn migration_plan(enabled_legacy: &[&str]) -> MigrationPlan {
    let mut plan = MigrationPlan::default();
    for module in enabled_legacy {
        match lookup(module) {
            Some((id, name)) => {
                if !plan.install.iter().any(|(i, _)| *i == id) {
                    plan.install.push((id, name));
                }
            }
            None => plan.unmapped.push((*module).to_string()),
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_is_complete_and_unique() {
        assert_eq!(EXTENSIONS.len(), 84);
        let mut ids: Vec<&str> = EXTENSIONS.iter().map(|(_, id, _)| *id).collect();
        ids.sort_unstable(); ids.dedup();
        assert_eq!(ids.len(), 84);
        assert_eq!(lookup("mesh_looptools"), Some(("looptools", "LoopTools")));
        assert_eq!(lookup("add_mesh_BoltFactory"), Some(("boltfactory", "BoltFactory")));
        assert!(lookup("not_an_addon").is_none());
    }
    #[test]
    fn migration_plan_dedupes_and_reports_unmapped() {
        let plan = migration_plan(&["mesh_looptools", "mesh_looptools", "unknown_x"]);
        assert_eq!(plan.install, vec![("looptools", "LoopTools")]);
        assert_eq!(plan.unmapped, vec!["unknown_x".to_string()]);
    }
}
