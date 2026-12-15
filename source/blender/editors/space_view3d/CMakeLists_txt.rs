//! Build description mirror: include paths, sources and link libraries
//! for the `bf_editor_space_view3d` editor library, including conditional additions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibrarySpec {
    pub name: &'static str,
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub sources: &'static [&'static str],
    /// Link libraries; `PRIVATE` entries keep their visibility prefix.
    pub libraries: &'static [&'static str],
    /// Targets that must be built first (generated RNA headers).
    pub dependencies: &'static [&'static str],
}

pub const SPEC: LibrarySpec = LibrarySpec {
    name: "bf_editor_space_view3d",
    include_dirs: &[
        "../asset",
        "../include",
        "../../makesrna",
        "../../modifiers",
        "../../../../intern/mantaflow/extern",
        "${CMAKE_BINARY_DIR}/source/blender/makesrna",
    ],
    system_include_dirs: &[],
    sources: &[
        "drawobject.cc",
        "space_view3d.cc",
        "view3d_buttons.cc",
        "view3d_camera_control.cc",
        "view3d_context.cc",
        "view3d_cursor_snap.cc",
        "view3d_draw.cc",
        "view3d_dropboxes.cc",
        "view3d_edit.cc",
        "view3d_gizmo_armature.cc",
        "view3d_gizmo_camera.cc",
        "view3d_gizmo_empty.cc",
        "view3d_gizmo_forcefield.cc",
        "view3d_gizmo_geometry_nodes.cc",
        "view3d_gizmo_light.cc",
        "view3d_gizmo_navigate.cc",
        "view3d_gizmo_navigate_type.cc",
        "view3d_gizmo_preselect.cc",
        "view3d_gizmo_preselect_type.cc",
        "view3d_gizmo_ruler.cc",
        "view3d_gizmo_tool_generic.cc",
        "view3d_header.cc",
        "view3d_iterators.cc",
        "view3d_navigate.cc",
        "view3d_navigate_fly.cc",
        "view3d_navigate_smoothview.cc",
        "view3d_navigate_view_all.cc",
        "view3d_navigate_view_axis.cc",
        "view3d_navigate_view_camera.cc",
        "view3d_navigate_view_center_cursor.cc",
        "view3d_navigate_view_center_pick.cc",
        "view3d_navigate_view_dolly.cc",
        "view3d_navigate_view_move.cc",
        "view3d_navigate_view_ndof.cc",
        "view3d_navigate_view_orbit.cc",
        "view3d_navigate_view_pan.cc",
        "view3d_navigate_view_roll.cc",
        "view3d_navigate_view_rotate.cc",
        "view3d_navigate_view_zoom.cc",
        "view3d_navigate_walk.cc",
        "view3d_navigate_zoom_border.cc",
        "view3d_ops.cc",
        "view3d_placement.cc",
        "view3d_project.cc",
        "view3d_select.cc",
        "view3d_snap.cc",
        "view3d_utils.cc",
        "view3d_view.cc",
        "view3d_vr_location_scouting.cc",
        "view3d_intern.hh",
        "view3d_navigate.hh",
    ],
    libraries: &[
        "PRIVATE bf::animrig",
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
        "bf_editor_curves",
        "bf_editor_lattice",
        "bf_editor_mesh",
        "PRIVATE bf::functions",
        "PRIVATE bf::gpu",
        "PRIVATE bf::imbuf",
        "PRIVATE bf::intern::guardedalloc",
        "PRIVATE bf::nodes",
        "PRIVATE bf::render",
        "PRIVATE bf::windowmanager",
    ],
    dependencies: &["bf_rna"],
};

/// Compile-time feature switches that extend the spec above.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildFeatures {
    pub with_python: bool,
    pub with_freestyle: bool,
    pub with_xr_openxr: bool,
    pub with_input_ime: bool,
}

impl BuildFeatures {
    pub fn extra_include_dirs(&self) -> Vec<&'static str> {
        let mut dirs = Vec::new();
        if self.with_python { dirs.push("../../python"); }
        if self.with_xr_openxr { dirs.push("../../windowmanager/xr/"); }
        dirs
    }
    pub fn definitions(&self) -> Vec<&'static str> {
        let mut defs = Vec::new();
        if self.with_python { defs.push("WITH_PYTHON"); }
        if self.with_freestyle { defs.push("WITH_FREESTYLE"); }
        if self.with_xr_openxr { defs.push("WITH_XR_OPENXR"); }
        if self.with_input_ime { defs.push("WITH_INPUT_IME"); }
        defs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec_is_complete() {
        assert!(!SPEC.sources.is_empty());
        assert!(SPEC.dependencies.contains(&"bf_rna"));
        assert_eq!(SPEC.sources.len(), 51);
        let f = BuildFeatures { with_python: true, with_xr_openxr: true, ..Default::default() };
        assert_eq!(f.definitions(), vec!["WITH_PYTHON", "WITH_XR_OPENXR"]);
        assert_eq!(f.extra_include_dirs().len(), 2);
    }
}
