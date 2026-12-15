//! Build description for the node editor as data: include paths, sources,
//! link libraries and conditional definitions, with configuration helpers.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_space_node";
pub const DEPENDS_ON: &str = "bf_rna";

pub const INCLUDE_DIRS: &[&str] = &[
    "../include", "../io", "../../compositor", "../../compositor/algorithms",
    "../../compositor/cached_resources", "../../compositor/derived_resources",
    "../../compositor/utilities", "../../makesrna", "../../nodes/geometry/include",
    "../../sequencer", "../asset", "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

pub const SOURCES: &[&str] = &[
    "add_menu_assets.cc", "clipboard.cc", "drawnode.cc", "link_drag_search.cc",
    "node_add.cc", "node_bundle_type_search.cc", "node_compositor_job.cc",
    "node_context_path.cc", "node_copy_util.cc", "node_draw.cc", "node_edit.cc",
    "node_geometry_attribute_search.cc", "node_geometry_layer_search.cc",
    "node_geometry_volume_grid_search.cc", "node_gizmo.cc", "node_group.cc",
    "node_ops.cc", "node_relationships.cc", "node_select.cc",
    "node_shader_preview.cc", "node_socket_tooltip.cc", "node_sync_sockets.cc",
    "node_templates.cc", "node_tree_interface_ui.cc", "node_view.cc",
    "space_node.cc", "node_intern.hh",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkVisibility { Private, Public }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkLibrary { pub name: &'static str, pub visibility: LinkVisibility }

const fn private(name: &'static str) -> LinkLibrary {
    LinkLibrary { name, visibility: LinkVisibility::Private }
}
const fn public(name: &'static str) -> LinkLibrary {
    LinkLibrary { name, visibility: LinkVisibility::Public }
}

pub const LINK_LIBRARIES: &[LinkLibrary] = &[
    private("bf::animrig"), private("bf::asset_system"), private("bf::blenfont"),
    private("bf::blenkernel"), private("bf::blenlib"), private("bf::blenloader"),
    private("bf::blentranslation"), private("bf::depsgraph"), private("bf::dna"),
    private("bf::draw"), public("bf_editor_screen"), private("bf::functions"),
    private("bf::geometry"), private("bf::gpu"), private("bf::imbuf"),
    private("bf::intern::guardedalloc"), public("bf_compositor"),
    private("bf::nodes"), private("bf::render"), private("bf::windowmanager"),
    private("bf::sequencer"),
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_open_image_denoise: bool,
    pub with_open_subdiv: bool,
}

impl BuildOptions {
    pub fn definitions(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.with_open_image_denoise { out.push("WITH_OPENIMAGEDENOISE"); }
        if self.with_open_subdiv { out.push("WITH_OPENSUBDIV"); }
        out
    }
}

pub fn compilation_units() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".cc"))
}
pub fn headers() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".hh") || s.ends_with(".h"))
}
pub fn public_libraries() -> impl Iterator<Item = &'static str> {
    LINK_LIBRARIES.iter()
        .filter(|l| l.visibility == LinkVisibility::Public)
        .map(|l| l.name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_list_shape() {
        assert_eq!(SOURCES.len(), 27);
        assert_eq!(compilation_units().count(), 26);
        assert_eq!(headers().collect::<Vec<_>>(), vec!["node_intern.hh"]);
    }
    #[test]
    fn libraries_and_definitions() {
        assert_eq!(public_libraries().collect::<Vec<_>>(),
                   vec!["bf_editor_screen", "bf_compositor"]);
        assert!(BuildOptions::default().definitions().is_empty());
        let opts = BuildOptions { with_open_image_denoise: true, with_open_subdiv: true };
        assert_eq!(opts.definitions(), vec!["WITH_OPENIMAGEDENOISE", "WITH_OPENSUBDIV"]);
        assert_eq!(INCLUDE_DIRS.len(), 12);
        assert_eq!(LINK_LIBRARIES.len(), 21);
    }
}
