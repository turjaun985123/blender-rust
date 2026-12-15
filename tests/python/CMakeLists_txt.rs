//! Python test registration: helper functions and the full test registry.
//! Rust conversion of upstream Blender `tests/python/CMakeLists.txt` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 2084;
pub const STATUS: &str = "written-partial: CMake conditionals, env vars and per-test arguments summarized as registry data";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestKind { Blender, BlenderAllowError, BlenderUi, Python, Render, SystemPython }
impl TestKind {
    pub fn from_cmake(name: &str) -> Option<Self> {
        Some(match name {
            "add_blender_test" => Self::Blender,
            "add_blender_test_allow_error" => Self::BlenderAllowError,
            "add_blender_test_ui" => Self::BlenderUi,
            "add_python_test" => Self::Python,
            "add_render_test" => Self::Render,
            "add_system_python_test" => Self::SystemPython,
            _ => return None,
        })
    }
    pub fn cmake_name(&self) -> &'static str {
        match self { Self::Blender=>"add_blender_test", Self::BlenderAllowError=>"add_blender_test_allow_error",
            Self::BlenderUi=>"add_blender_test_ui", Self::Python=>"add_python_test",
            Self::Render=>"add_render_test", Self::SystemPython=>"add_system_python_test" }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestRegistration {
    pub name: String, pub kind: TestKind, pub args: Vec<String>,
    pub env_vars: Vec<String>, pub allow_error: bool,
}
/// `add_blender_test_impl`: common registration core.
pub fn add_blender_test_impl(name: &str, env_vars: Vec<String>, exe: &str, args: Vec<String>) -> TestRegistration {
    let mut full = vec![exe.to_string()]; full.extend(args);
    TestRegistration { name: name.into(), kind: TestKind::Blender, args: full, env_vars, allow_error: false }
}
pub fn add_blender_test(name: &str, args: Vec<String>) -> TestRegistration {
    add_blender_test_impl(name, vec![], "blender", args)
}
pub fn add_blender_test_allow_error(name: &str, args: Vec<String>) -> TestRegistration {
    let mut r = add_blender_test(name, args); r.kind = TestKind::BlenderAllowError; r.allow_error = true; r
}
pub const UI_BACKENDS: &[&str] = &["opengl", "metal", "vulkan"];
pub fn add_blender_test_ui(name: &str, args: Vec<String>) -> Vec<TestRegistration> {
    UI_BACKENDS.iter().map(|b| {
        let mut r = add_blender_test(&format!("ui_{b}_{name}"), args.clone());
        r.kind = TestKind::BlenderUi; r
    }).collect()
}
pub fn add_python_test(name: &str, script: &str) -> TestRegistration {
    TestRegistration { name: name.into(), kind: TestKind::Python, args: vec![script.into()], env_vars: vec![], allow_error: false }
}
pub fn add_render_test(name: &str, script: &str) -> TestRegistration {
    TestRegistration { name: name.into(), kind: TestKind::Render, args: vec![script.into()], env_vars: vec![], allow_error: false }
}
pub fn add_system_python_test(name: &str, script: &str) -> TestRegistration {
    TestRegistration { name: name.into(), kind: TestKind::SystemPython, args: vec![script.into()], env_vars: vec![], allow_error: false }
}
pub const TEST_SRC_DIR: &str = "tests/files";
pub const TEST_PYTHON_DIR: &str = "tests/python";
/// Every test registered in the upstream file: (CMake function, test name).
pub const TEST_REGISTRY: &[(&str, &str)] = &[
    ("add_system_python_test", "script_validate_on_system_python"),
    ("add_blender_test", "script_load_keymap"),
    ("add_blender_test", "script_validate_keymap"),
    ("add_blender_test", "script_load_addons"),
    ("add_blender_test", "script_load_modules"),
    ("add_blender_test", "script_bundled_modules"),
    ("add_blender_test", "script_http_downloader"),
    ("add_blender_test", "script_disk_file_hash_service_test"),
    ("add_python_test", "script_blend_autoexec_cli"),
    ("add_blender_test", "script_ocio_config"),
    ("add_blender_test", "script_project"),
    ("add_blender_test", "script_run_operators"),
    ("add_blender_test", "script_pyapi_bpy_app"),
    ("add_blender_test", "script_pyapi_gpu_opengl"),
    ("add_blender_test", "script_pyapi_gpu_metal"),
    ("add_blender_test", "script_pyapi_gpu_vulkan"),
    ("add_blender_test", "script_pyapi_bpy_app_tempdir"),
    ("add_blender_test", "script_pyapi_bpy_path"),
    ("add_blender_test", "script_pyapi_bpy_utils_units"),
    ("add_blender_test", "script_pyapi_mathutils"),
    ("add_blender_test", "script_pyapi_bpy_driver_secure_eval"),
    ("add_blender_test", "script_pyapi_idprop"),
    ("add_blender_test", "script_pyapi_idprop_datablock"),
    ("add_blender_test", "script_pyapi_idprop_struct"),
    ("add_blender_test", "script_pyapi_prop"),
    ("add_blender_test", "script_pyapi_prop_array"),
    ("add_blender_test", "script_pyapi_text"),
    ("add_blender_test", "script_pyapi_bmesh"),
    ("add_blender_test", "imbuf_py_api"),
    ("add_blender_test", "operator_function_py_api"),
    ("add_blender_test", "operator_wrap_py_api"),
    ("add_blender_test", "script_pyapi_grease_pencil"),
    ("add_blender_test", "script_pyapi_annotations"),
    ("add_blender_test", "script_pyapi_blf_buffer"),
    ("add_blender_test", "script_pyapi_blf_gpu"),
    ("add_blender_test", "script_pyapi_blf_vfont"),
    ("add_blender_test", "script_pyapi_doc_gen"),
    ("add_blender_test", "id_management"),
    ("add_blender_test", "bl_rna_paths"),
    ("add_blender_test", "bl_rna_accessors"),
    ("add_blender_test", "blendfile_io"),
    ("add_blender_test", "blendfile_autosave"),
    ("add_blender_test", "blendfile_versioning_${idx}_over_${BLENDFILE_VERSIONING_SPLIT_RANGE}"),
    ("add_blender_test", "blendfile_liblink"),
    ("add_blender_test", "blendfile_relationships"),
    ("add_blender_test", "blendfile_library_overrides"),
    ("add_blender_test", "dynamic_overrides"),
    ("add_blender_test", "blendfile_header"),
    ("add_blender_test", "global_undo"),
    ("add_blender_test", "bmesh_bevel"),
    ("add_blender_test", "bmesh_boolean"),
    ("add_blender_test", "bmesh_split_faces"),
    ("add_blender_test", "curve_to_mesh"),
    ("add_blender_test", "curves_extrude"),
    ("add_blender_test", "mesh_join"),
    ("add_blender_test_allow_error", "mesh_validate"),
    ("add_blender_test", "object_edit"),
    ("add_blender_test", "object_conversion"),
    ("add_blender_test", "object_api"),
    ("add_blender_test", "node_tools"),
    ("add_blender_test", "geometry_attributes"),
    ("add_blender_test", "geo_node_file_reporting"),
    ("add_blender_test", "object_modifier_array"),
    ("add_blender_test", "modifiers"),
    ("add_blender_test", "modifiers_multires"),
    ("add_blender_test", "modifiers_armature"),
    ("add_blender_test", "modifiers_skin"),
    ("add_blender_test", "physics_cloth"),
    ("add_blender_test", "physics_softbody"),
    ("add_blender_test", "physics_dynamic_paint"),
    ("add_blender_test", "physics_fluid_cache"),
    ("add_blender_test", "deform_modifiers"),
    ("add_blender_test", "physics_ocean"),
    ("add_blender_test", "physics_particle_system"),
    ("add_blender_test", "physics_particle_legacy_texture_uv"),
    ("add_blender_test", "physics_particle_instance"),
    ("add_blender_test", "constraints"),
    ("add_blender_test", "operators"),
    ("add_blender_test", "bl_animation_armature"),
    ("add_blender_test", "bl_animation_bake"),
    ("add_blender_test", "bl_animation_context_markers"),
    ("add_blender_test", "bl_animation_copy_paste"),
    ("add_blender_test", "bl_animation_rename"),
    ("add_blender_test", "bl_animation_nla_strip"),
    ("add_blender_test", "bl_animation_pose_slide"),
    ("add_blender_test", "bl_animation_drivers"),
    ("add_blender_test", "bl_animation_shapekey"),
    ("add_blender_test", "bl_animation_fcurves"),
    ("add_blender_test", "bl_animation_action"),
    ("add_blender_test", "bl_animation_convert"),
    ("add_blender_test", "bl_animation_keyframing"),
    ("add_blender_test", "bl_animation_motion_path"),
    ("add_blender_test", "bl_pose_assets"),
    ("add_blender_test", "bl_rigging_symmetrize"),
    ("add_blender_test", "vertex_group_painting"),
    ("add_blender_test", "bl_brush"),
    ("add_blender_test", "bl_node_structure_type_inference"),
    ("add_blender_test", "bl_node_socket_usage_inference"),
    ("add_blender_test", "bl_node_group_compat"),
    ("add_blender_test", "bl_node_group_interface"),
    ("add_blender_test", "bl_node_copy_operators"),
    ("add_blender_test", "bl_node_link_drag"),
    ("add_render_test", "io_curve_svg_${render_test}"),
    ("add_render_test", "${_cycles_test_name}"),
    ("add_render_test", "${_cycles_test_name}_osl"),
    ("add_render_test", "${name}_opengl_${render_test}"),
    ("add_render_test", "${name}_metal_${render_test}"),
    ("add_render_test", "${name}_vulkan_${render_test}"),
    ("add_blender_test", "cycles_osl_compile_test"),
    ("add_render_test", "compositor_cpu_${comp_test}"),
    ("add_blender_test", "compositor_cpu_file_output"),
    ("add_render_test", "compositor_opengl_${comp_test}"),
    ("add_blender_test", "compositor_opengl_file_output"),
    ("add_render_test", "compositor_metal_${comp_test}"),
    ("add_blender_test", "compositor_metal_file_output"),
    ("add_render_test", "compositor_vulkan_${comp_test}"),
    ("add_blender_test", "compositor_vulkan_file_output"),
    ("add_blender_test", "compositing_node_group"),
    ("add_blender_test", "geo_node_${geo_node_test}_${filename}"),
    ("add_render_test", "screenshot_${render_test}"),
    ("add_python_test", "io_alembic_export_tests"),
    ("add_blender_test", "script_alembic_io"),
    ("add_blender_test", "io_usd_export"),
    ("add_blender_test", "io_usd_import"),
    ("add_blender_test", "io_collections"),
    ("add_blender_test_allow_error", "io_fbx_import"),
    ("add_blender_test_allow_error", "io_gltf_import"),
    ("add_blender_test_allow_error", "io_gltf_roundtrip"),
    ("add_blender_test_allow_error", "io_gltf_export"),
    ("add_blender_test_allow_error", "io_obj_import"),
    ("add_blender_test_allow_error", "io_ply_import"),
    ("add_blender_test_allow_error", "io_stl_import"),
    ("add_blender_test", "io_grease_pencil_svg_import"),
    ("add_python_test", "ffmpeg"),
    ("add_blender_test", "imbuf_save"),
    ("add_blender_test_allow_error", "imbuf_load"),
    ("add_render_test", "sequencer_cpu_${render_test}"),
    ("add_render_test", "sequencer_cpu_${video_output_test}"),
    ("add_blender_test", "sequencer_input_colorspace"),
    ("add_blender_test", "sequencer_strip_naming"),
    ("add_blender_test", "sequencer_load_meta_stack"),
    ("add_render_test", "sequencer_opengl_${render_test}"),
    ("add_render_test", "sequencer_metal_${render_test}"),
    ("add_render_test", "sequencer_vulkan_${render_test}"),
    ("add_blender_test", "bl_voxel_remesh"),
    ("add_blender_test", "bl_voxel_remesh_compare"),
    ("add_blender_test", "bl_sculpt_mask"),
    ("add_blender_test", "bl_sculpt_face_set"),
    ("add_blender_test", "bl_multires"),
    ("add_blender_test", "bl_sculpt_mesh_filter"),
    ("add_blender_test", "bl_sculpt_automasking"),
    ("add_blender_test", "bl_sculpt_brushes"),
    ("add_blender_test", "bl_vertex_paint_brushes"),
    ("add_blender_test", "bl_weight_paint_brushes"),
    ("add_blender_test", "bl_texture_paint_brushes"),
    ("add_blender_test", "bl_texture_paint_mask"),
    ("add_blender_test", "bl_texture_paint_undo"),
    ("add_blender_test", "bl_grease_pencil_paint_tests"),
    ("add_blender_test", "bl_sculpt_brush_curve_presets"),
    ("add_render_test", "sculpt_render_${render_test}"),
    ("add_blender_test_ui", "${ui_test}"),
    ("add_python_test", "linux_release_sanity_checks"),
];
pub fn registry() -> Vec<TestRegistration> {
    TEST_REGISTRY.iter().map(|(k, n)| TestRegistration {
        name: n.to_string(), kind: TestKind::from_cmake(k).unwrap(),
        args: vec![], env_vars: vec![], allow_error: *k == "add_blender_test_allow_error",
    }).collect()
}
pub fn find_test(name: &str) -> Option<TestRegistration> { registry().into_iter().find(|t| t.name == name) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registry_populated() {
        assert!(TEST_REGISTRY.len() > 100, "got {}", TEST_REGISTRY.len());
        assert!(find_test("script_load_keymap").is_some());
        assert!(registry().iter().all(|t| !t.name.is_empty()));
    }
    #[test] fn ui_backends() {
        let ui = add_blender_test_ui("gizmo", vec![]);
        assert_eq!(ui.len(), 3);
        assert_eq!(ui[0].name, "ui_opengl_gizmo");
    }
    #[test] fn allow_error_flag() { assert!(add_blender_test_allow_error("x", vec![]).allow_error); }
}
