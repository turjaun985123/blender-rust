//! Rust model of upstream `source/blender/CMakeLists.txt`
//! (Blender, GPL-2.0-or-later).
//!
//! Declares the DNA header lists consumed by the makesdna code generator
//! (`SRC_DNA_INC` for the SDNA-described types, `SRC_DNA_OTHER_INC` for
//! utility headers) and selects the core subdirectories in build order:
//! data-to-C and the shader tool first, then editors/window-manager and
//! the kernel/library stack, shader subdirectories interleaved with their
//! owners, and the code generators (`makesdna`, `makesrna`) near the end.

pub const ORIGINAL_PATH: &str = "source/blender/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written";

/// Directory (relative to this file) holding every DNA header below.
pub const DNA_HEADER_DIR: &str = "makesdna";

/// `SRC_DNA_INC`: DNA headers describing serialized types, in original
/// order. Paths in the original are `${CMAKE_CURRENT_SOURCE_DIR}/makesdna/`
/// plus these file names.
pub const SRC_DNA_INC: &[&str] = &[
    "DNA_ID.h",
    "DNA_ID_enums.h",
    "DNA_action_types.h",
    "DNA_anim_enums.h",
    "DNA_anim_types.h",
    "DNA_armature_types.h",
    "DNA_asset_types.h",
    "DNA_attribute_types.h",
    "DNA_boid_types.h",
    "DNA_brush_enums.h",
    "DNA_brush_types.h",
    "DNA_cachefile_types.h",
    "DNA_camera_types.h",
    "DNA_cloth_types.h",
    "DNA_collection_types.h",
    "DNA_color_types.h",
    "DNA_colorband_types.h",
    "DNA_constraint_types.h",
    "DNA_curve_enums.h",
    "DNA_curve_types.h",
    "DNA_curveprofile_types.h",
    "DNA_curves_types.h",
    "DNA_customdata_types.h",
    "DNA_defs.h",
    "DNA_documentation.h",
    "DNA_dynamic_override_types.h",
    "DNA_dynamicpaint_types.h",
    "DNA_effect_types.h",
    "DNA_fileglobal_types.h",
    "DNA_fluid_types.h",
    "DNA_freestyle_types.h",
    "DNA_gpencil_legacy_types.h",
    "DNA_gpu_types.h",
    "DNA_grease_pencil_modifier_types.h",
    "DNA_grease_pencil_types.h",
    "DNA_image_enums.h",
    "DNA_image_types.h",
    "DNA_key_types.h",
    "DNA_lattice_types.h",
    "DNA_layer_types.h",
    "DNA_light_types.h",
    "DNA_lightprobe_types.h",
    "DNA_lineart_types.h",
    "DNA_linestyle_types.h",
    "DNA_listBase.h",
    "DNA_mask_types.h",
    "DNA_material_types.h",
    "DNA_mesh_types.h",
    "DNA_meshdata_types.h",
    "DNA_meta_types.h",
    "DNA_modifier_enums.h",
    "DNA_modifier_types.h",
    "DNA_movieclip_types.h",
    "DNA_nla_types.h",
    "DNA_node_tree_interface_types.h",
    "DNA_node_types.h",
    "DNA_object_enums.h",
    "DNA_object_fluidsim_types.h",
    "DNA_object_force_types.h",
    "DNA_object_types.h",
    "DNA_outliner_types.h",
    "DNA_packedFile_types.h",
    "DNA_particle_types.h",
    "DNA_pointcache_types.h",
    "DNA_pointcloud_types.h",
    "DNA_rigidbody_types.h",
    "DNA_scene_enums.h",
    "DNA_scene_types.h",
    "DNA_screen_types.h",
    "DNA_sdna_types.h",
    "DNA_sequence_types.h",
    "DNA_session_uid_types.h",
    "DNA_shader_fx_types.h",
    "DNA_sound_types.h",
    "DNA_space_enums.h",
    "DNA_space_types.h",
    "DNA_speaker_types.h",
    "DNA_text_types.h",
    "DNA_texture_types.h",
    "DNA_theme_types.h",
    "DNA_tracking_types.h",
    "DNA_userdef_enums.h",
    "DNA_userdef_types.h",
    "DNA_uuid_types.h",
    "DNA_vec_types.h",
    "DNA_vfont_types.h",
    "DNA_view2d_types.h",
    "DNA_view3d_enums.h",
    "DNA_view3d_types.h",
    "DNA_viewer_path_types.h",
    "DNA_volume_types.h",
    "DNA_windowmanager_enums.h",
    "DNA_windowmanager_types.h",
    "DNA_workspace_types.h",
    "DNA_world_types.h",
    "DNA_xr_types.h",
];

/// `SRC_DNA_OTHER_INC`: utility DNA headers not describing SDNA types.
pub const SRC_DNA_OTHER_INC: &[&str] = &[
    "DNA_array_utils.hh",
    "DNA_print.hh",
    "DNA_sdna_pointers.hh",
    "DNA_sdna_type_ids.hh",
    "DNA_vec_defaults.h",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subdir {
    pub line: u32,
    pub name: &'static str,
    /// Enclosing condition; empty means unconditional.
    pub guard: &'static str,
}

/// Every subdirectory in original order with its guard. All but the last
/// five are unconditional.
pub const SUBDIRECTORIES: &[Subdir] = &[
    Subdir { line: 113, name: "datatoc", guard: "" },
    Subdir { line: 114, name: "gpu/shader_tool", guard: "" },
    Subdir { line: 115, name: "editors", guard: "" },
    Subdir { line: 116, name: "windowmanager", guard: "" },
    Subdir { line: 117, name: "animrig", guard: "" },
    Subdir { line: 118, name: "asset_system", guard: "" },
    Subdir { line: 119, name: "blenkernel", guard: "" },
    Subdir { line: 120, name: "blenlib", guard: "" },
    Subdir { line: 121, name: "bmesh", guard: "" },
    Subdir { line: 122, name: "draw", guard: "" },
    Subdir { line: 123, name: "draw/intern/shaders", guard: "" },
    Subdir { line: 124, name: "draw/engines/eevee/shaders", guard: "" },
    Subdir { line: 125, name: "draw/engines/gpencil/shaders", guard: "" },
    Subdir { line: 126, name: "draw/engines/image/shaders", guard: "" },
    Subdir { line: 127, name: "draw/engines/overlay/shaders", guard: "" },
    Subdir { line: 128, name: "draw/engines/workbench/shaders", guard: "" },
    Subdir { line: 129, name: "draw/engines/select/shaders", guard: "" },
    Subdir { line: 130, name: "render", guard: "" },
    Subdir { line: 131, name: "blenfont", guard: "" },
    Subdir { line: 132, name: "blentranslation", guard: "" },
    Subdir { line: 133, name: "blenloader", guard: "" },
    Subdir { line: 134, name: "blenloader_core", guard: "" },
    Subdir { line: 135, name: "depsgraph", guard: "" },
    Subdir { line: 136, name: "ikplugin", guard: "" },
    Subdir { line: 137, name: "simulation", guard: "" },
    Subdir { line: 138, name: "geometry", guard: "" },
    Subdir { line: 139, name: "gpu", guard: "" },
    Subdir { line: 140, name: "gpu/shaders", guard: "" },
    Subdir { line: 141, name: "gpu/shaders/nodes", guard: "" },
    Subdir { line: 142, name: "gpu/tests/shaders", guard: "" },
    Subdir { line: 143, name: "imbuf", guard: "" },
    Subdir { line: 144, name: "imbuf/intern/oiio", guard: "" },
    Subdir { line: 145, name: "imbuf/intern/openexr", guard: "" },
    Subdir { line: 146, name: "nodes", guard: "" },
    Subdir { line: 147, name: "modifiers", guard: "" },
    Subdir { line: 148, name: "sequencer", guard: "" },
    Subdir { line: 149, name: "shader_fx", guard: "" },
    Subdir { line: 150, name: "io", guard: "" },
    Subdir { line: 151, name: "functions", guard: "" },
    Subdir { line: 152, name: "makesdna", guard: "" },
    Subdir { line: 153, name: "makesrna", guard: "" },
    Subdir { line: 154, name: "compositor", guard: "" },
    Subdir { line: 155, name: "compositor/shaders", guard: "" },
    Subdir { line: 158, name: "blendthumb", guard: "WITH_BLENDER_THUMBNAILER" },
    Subdir { line: 162, name: "imbuf/intern/cineon", guard: "WITH_IMAGE_CINEON" },
    Subdir { line: 166, name: "python", guard: "WITH_PYTHON" },
    Subdir { line: 170, name: "freestyle", guard: "WITH_FREESTYLE" },
    Subdir { line: 174, name: "cpucheck", guard: "WITH_CPU_CHECK" },
];

/// The switches this file consults (all for the trailing subdirectories).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_blender_thumbnailer: bool,
    pub with_image_cineon: bool,
    pub with_python: bool,
    pub with_freestyle: bool,
    pub with_cpu_check: bool,
}

/// Ordered subdirectory selection, mirroring the original top to bottom.
pub fn selected_subdirs(o: &BuildOptions) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = SUBDIRECTORIES
        .iter()
        .filter(|s| s.guard.is_empty())
        .map(|s| s.name)
        .collect();
    if o.with_blender_thumbnailer {
        out.push("blendthumb");
    }
    if o.with_image_cineon {
        out.push("imbuf/intern/cineon");
    }
    if o.with_python {
        out.push("python");
    }
    if o.with_freestyle {
        out.push("freestyle");
    }
    if o.with_cpu_check {
        out.push("cpucheck");
    }
    out
}

/// Full relative paths of the SDNA-described DNA headers.
pub fn dna_header_paths() -> Vec<String> {
    SRC_DNA_INC
        .iter()
        .map(|h| format!("{DNA_HEADER_DIR}/{h}"))
        .collect()
}

/// Whether a header file name belongs to either DNA list.
pub fn is_dna_header(file_name: &str) -> bool {
    SRC_DNA_INC.contains(&file_name) || SRC_DNA_OTHER_INC.contains(&file_name)
}

/// DNA headers whose name marks them as enum-only headers (`*_enums.h`).
pub fn dna_enum_headers() -> Vec<&'static str> {
    SRC_DNA_INC
        .iter()
        .copied()
        .filter(|h| h.ends_with("_enums.h"))
        .collect()
}

/// Shader subdirectories, in build order (draw engines, GPU, compositor).
pub fn shader_subdirs(o: &BuildOptions) -> Vec<&'static str> {
    selected_subdirs(o)
        .into_iter()
        .filter(|name| name.ends_with("shaders") || *name == "gpu/shader_tool")
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_lists_are_complete() {
        assert_eq!(SRC_DNA_INC.len(), 96);
        assert_eq!(SRC_DNA_OTHER_INC.len(), 5);
        assert_eq!(SRC_DNA_INC[0], "DNA_ID.h");
        assert!(is_dna_header("DNA_mesh_types.h"));
        assert!(is_dna_header("DNA_sdna_type_ids.hh"));
        assert!(!is_dna_header("BKE_mesh.h"));
        assert!(dna_enum_headers().contains(&"DNA_space_enums.h"));
        assert_eq!(dna_header_paths()[0], "makesdna/DNA_ID.h");
    }

    #[test]
    fn unconditional_core_and_conditional_tail() {
        let none = BuildOptions::default();
        let selected = selected_subdirs(&none);
        assert_eq!(selected.len(), SUBDIRECTORIES.len() - 5);
        assert_eq!(selected[0], "datatoc");
        assert!(!selected.contains(&"python"));

        let all = BuildOptions {
            with_blender_thumbnailer: true,
            with_image_cineon: true,
            with_python: true,
            with_freestyle: true,
            with_cpu_check: true,
        };
        let selected = selected_subdirs(&all);
        assert_eq!(selected.len(), SUBDIRECTORIES.len());
        assert_eq!(
            &selected[selected.len() - 5..],
            &["blendthumb", "imbuf/intern/cineon", "python", "freestyle", "cpucheck"]
        );
    }

    #[test]
    fn shader_dirs_come_with_their_owners() {
        let shaders = shader_subdirs(&BuildOptions::default());
        assert!(shaders.contains(&"gpu/shader_tool"));
        assert!(shaders.contains(&"draw/engines/eevee/shaders"));
        assert!(shaders.contains(&"compositor/shaders"));
    }
}
