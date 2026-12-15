//! Rust transcription of the transform editor's build definition.
//!
//! The upstream file declares one static library, its sources, include
//! directories, link dependencies and an ordering dependency on the RNA
//! target. Those declarations are reproduced here as typed data with
//! small query helpers, so other converted modules can consume them.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written";

/// Library target created by `blender_add_lib`.
pub const LIBRARY_NAME: &str = "bf_editor_transform";

/// Include directories (`INC`); `${CMAKE_BINARY_DIR}` is kept symbolic.
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../ikplugin",
    "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// All translation units and headers in `SRC`, in upstream order.
pub const SOURCES: &[&str] = &[
    "transform.cc",
    "transform_constraints.cc",
    "transform_convert.cc",
    "transform_convert_action.cc",
    "transform_convert_armature.cc",
    "transform_convert_cursor.cc",
    "transform_convert_curve.cc",
    "transform_convert_curves.cc",
    "transform_convert_graph.cc",
    "transform_convert_grease_pencil.cc",
    "transform_convert_lattice.cc",
    "transform_convert_mask.cc",
    "transform_convert_mball.cc",
    "transform_convert_mesh.cc",
    "transform_convert_mesh_edge.cc",
    "transform_convert_mesh_skin.cc",
    "transform_convert_mesh_uv.cc",
    "transform_convert_mesh_vert_cdata.cc",
    "transform_convert_nla.cc",
    "transform_convert_node.cc",
    "transform_convert_object.cc",
    "transform_convert_object_texspace.cc",
    "transform_convert_paintcurve.cc",
    "transform_convert_particle.cc",
    "transform_convert_pointcloud.cc",
    "transform_convert_sculpt.cc",
    "transform_convert_sequencer.cc",
    "transform_convert_sequencer_image.cc",
    "transform_convert_sequencer_retiming.cc",
    "transform_convert_tracking.cc",
    "transform_convert_tracking_curves.cc",
    "transform_draw_cursors.cc",
    "transform_generics.cc",
    "transform_gizmo_2d.cc",
    "transform_gizmo_3d.cc",
    "transform_gizmo_3d_cage.cc",
    "transform_gizmo_3d_shear.cc",
    "transform_gizmo_extrude_3d.cc",
    "transform_input.cc",
    "transform_mode.cc",
    "transform_mode_align.cc",
    "transform_mode_bbone_resize.cc",
    "transform_mode_bend.cc",
    "transform_mode_boneenvelope.cc",
    "transform_mode_boneroll.cc",
    "transform_mode_curveshrinkfatten.cc",
    "transform_mode_customdata.cc",
    "transform_mode_edge_rotate_normal.cc",
    "transform_mode_edge_seq_slide.cc",
    "transform_mode_edge_slide.cc",
    "transform_mode_gpopacity.cc",
    "transform_mode_maskshrinkfatten.cc",
    "transform_mode_mirror.cc",
    "transform_mode_push_pull.cc",
    "transform_mode_resize.cc",
    "transform_mode_rotate.cc",
    "transform_mode_rotate_quadrants.cc",
    "transform_mode_rotate_quadrants.hh",
    "transform_mode_shear.cc",
    "transform_mode_shrink_fatten.cc",
    "transform_mode_skin_resize.cc",
    "transform_mode_snapsource.cc",
    "transform_mode_tilt.cc",
    "transform_mode_timescale.cc",
    "transform_mode_timeslide.cc",
    "transform_mode_timetranslate.cc",
    "transform_mode_tosphere.cc",
    "transform_mode_trackball.cc",
    "transform_mode_translate.cc",
    "transform_mode_vert_slide.cc",
    "transform_ops.cc",
    "transform_orientations.cc",
    "transform_snap.cc",
    "transform_snap_animation.cc",
    "transform_snap_object.cc",
    "transform_snap_object_armature.cc",
    "transform_snap_object_camera.cc",
    "transform_snap_object_curve.cc",
    "transform_snap_object_editmesh.cc",
    "transform_snap_object_lattice.cc",
    "transform_snap_object_mesh.cc",
    "transform_snap_sequencer.cc",
    "transform.hh",
    "transform_constraints.hh",
    "transform_convert.hh",
    "transform_draw_cursors.hh",
    "transform_gizmo.hh",
    "transform_mode.hh",
    "transform_orientations.hh",
    "transform_snap.hh",
    "transform_snap_object.hh",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkVisibility {
    Private,
    Public,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkDependency {
    pub target: &'static str,
    pub visibility: LinkVisibility,
}

const fn private(target: &'static str) -> LinkDependency {
    LinkDependency { target, visibility: LinkVisibility::Private }
}

/// Link libraries (`LIB`). Only the mask editor is linked publicly.
pub const LINK_LIBRARIES: &[LinkDependency] = &[
    private("bf::animrig"),
    private("bf::blenfont"),
    private("bf::blentranslation"),
    private("bf::blenkernel"),
    private("bf::blenlib"),
    private("bf::bmesh"),
    private("bf::depsgraph"),
    private("bf::dna"),
    LinkDependency { target: "bf_editor_mask", visibility: LinkVisibility::Public },
    private("bf::geometry"),
    private("bf::gpu"),
    private("bf::imbuf"),
    private("bf::intern::guardedalloc"),
    private("bf::nodes"),
    private("bf::render"),
    private("bf::sequencer"),
    private("bf::windowmanager"),
];

/// Targets that must build first (`add_dependencies`), for the generated
/// RNA prototypes header.
pub const BUILD_DEPENDENCIES: &[&str] = &["bf_rna"];

pub fn compilation_units() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".cc"))
}

pub fn headers() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".hh"))
}

pub fn links_to(target: &str) -> Option<LinkVisibility> {
    LINK_LIBRARIES.iter().find(|d| d.target == target).map(|d| d.visibility)
}

/// Sources grouped by role, derived from the naming scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceGroup {
    Core,
    Convert,
    Mode,
    Snap,
    Gizmo,
    Other,
}

pub fn source_group(file: &str) -> SourceGroup {
    if file.starts_with("transform_convert") {
        SourceGroup::Convert
    } else if file.starts_with("transform_mode") {
        SourceGroup::Mode
    } else if file.starts_with("transform_snap") {
        SourceGroup::Snap
    } else if file.starts_with("transform_gizmo") {
        SourceGroup::Gizmo
    } else if matches!(
        file,
        "transform.cc" | "transform.hh" | "transform_ops.cc" | "transform_input.cc"
            | "transform_generics.cc" | "transform_constraints.cc"
            | "transform_constraints.hh" | "transform_orientations.cc"
            | "transform_orientations.hh" | "transform_draw_cursors.cc"
            | "transform_draw_cursors.hh"
    ) {
        SourceGroup::Core
    } else {
        SourceGroup::Other
    }
}

pub fn count_in_group(group: SourceGroup) -> usize {
    SOURCES.iter().filter(|s| source_group(s) == group).count()
}

/// Render an equivalent CMake fragment from the typed data.
pub fn to_cmake() -> String {
    let mut out = String::new();
    out.push_str("set(INC\n");
    for dir in INCLUDE_DIRS {
        out.push_str(&format!("  {dir}\n"));
    }
    out.push_str(")\nset(INC_SYS\n)\n\nset(SRC\n");
    for src in SOURCES {
        out.push_str(&format!("  {src}\n"));
    }
    out.push_str(")\n\nset(LIB\n");
    for dep in LINK_LIBRARIES {
        match dep.visibility {
            LinkVisibility::Private => out.push_str(&format!("  PRIVATE {}\n", dep.target)),
            LinkVisibility::Public => out.push_str(&format!("  {}\n", dep.target)),
        }
    }
    out.push_str(")\n\n");
    out.push_str(&format!(
        "blender_add_lib({LIBRARY_NAME} \"${{SRC}}\" \"${{INC}}\" \"${{INC_SYS}}\" \"${{LIB}}\")\n"
    ));
    for dep in BUILD_DEPENDENCIES {
        out.push_str(&format!("\nadd_dependencies({LIBRARY_NAME} {dep})\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_counts() {
        assert_eq!(SOURCES.len(), 91);
        assert_eq!(headers().count(), 10);
        assert_eq!(compilation_units().count(), 81);
        assert_eq!(LINK_LIBRARIES.len(), 17);
        assert_eq!(INCLUDE_DIRS.len(), 4);
        assert!(SYSTEM_INCLUDE_DIRS.is_empty());
    }

    #[test]
    fn visibility_and_groups() {
        assert_eq!(links_to("bf_editor_mask"), Some(LinkVisibility::Public));
        assert_eq!(links_to("bf::dna"), Some(LinkVisibility::Private));
        assert_eq!(links_to("bf::missing"), None);
        assert!(count_in_group(SourceGroup::Convert) > 20);
        assert!(count_in_group(SourceGroup::Mode) > 20);
        assert_eq!(source_group("transform_snap_object_mesh.cc"), SourceGroup::Snap);
    }

    #[test]
    fn cmake_round_trip_shape() {
        let cmake = to_cmake();
        assert!(cmake.contains("blender_add_lib(bf_editor_transform"));
        assert!(cmake.contains("add_dependencies(bf_editor_transform bf_rna)"));
        assert!(cmake.contains("  PRIVATE bf::windowmanager\n"));
        assert!(cmake.contains("  bf_editor_mask\n"));
    }
}
