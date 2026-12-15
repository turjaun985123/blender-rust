//! Build definition for bf_editor_gizmo_library.
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

pub const LIBRARY: &str = "bf_editor_gizmo_library";
pub const INCLUDE_DIRS: [&str; 4] = [
    "../include", "../../makesrna", "../../../../intern/eigen",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SOURCES: [&str; 17] = [
    "gizmo_draw_utils.cc", "gizmo_geometry.h", "gizmo_library_intern.hh",
    "gizmo_library_presets.cc", "gizmo_library_utils.cc",
    "geometry/geom_arrow_gizmo.cc", "geometry/geom_cube_gizmo.cc",
    "geometry/geom_dial_gizmo.cc",
    "gizmo_types/arrow3d_gizmo.cc", "gizmo_types/blank3d_gizmo.cc",
    "gizmo_types/button2d_gizmo.cc", "gizmo_types/cage2d_gizmo.cc",
    "gizmo_types/cage3d_gizmo.cc", "gizmo_types/dial3d_gizmo.cc",
    "gizmo_types/move3d_gizmo.cc", "gizmo_types/primitive3d_gizmo.cc",
    "gizmo_types/snap3d_gizmo.cc",
];
pub const LINK_LIBRARIES: [&str; 10] = [
    "bf::blenkernel", "bf::blenlib", "bf::blentranslation", "bf::bmesh",
    "bf::depsgraph", "bf::dna", "bf::gpu", "bf::intern::clog",
    "bf::intern::guardedalloc", "bf::windowmanager",
];
/// add_dependencies(... bf_rna) for the generated RNA_prototypes.hh.
pub const DEPENDENCIES: [&str; 1] = ["bf_rna"];
pub fn sources_in(dir: &str) -> Vec<&'static str> {
    SOURCES.iter().copied().filter(|s| s.starts_with(dir)).collect()
}
pub fn is_header(src: &str) -> bool { src.ends_with(".h") || src.ends_with(".hh") }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_groups() {
        assert_eq!(sources_in("geometry/").len(), 3);
        assert_eq!(sources_in("gizmo_types/").len(), 9);
        assert_eq!(SOURCES.iter().filter(|s| is_header(s)).count(), 2);
    }
}
