//! Build description of the image/UV editor module as queryable data:
//! include paths, sources, link libraries and optional-format defines.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

pub const TARGET: &str = "bf_editor_space_image";

pub const INCLUDE_DIRS: &[&str] = &[
    "../asset",
    "../include",
    "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

pub const SOURCES: &[&str] = &[
    "image_buttons.cc",
    "image_draw.cc",
    "image_edit.cc",
    "image_ops.cc",
    "image_sequence.cc",
    "image_undo.cc",
    "space_image.cc",
    "image_intern.hh",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkLibrary {
    pub name: &'static str,
    pub private: bool,
}
const fn p(name: &'static str) -> LinkLibrary {
    LinkLibrary { name, private: true }
}

pub const LINK_LIBRARIES: &[LinkLibrary] = &[
    p("bf::blenfont"),
    p("bf::blenkernel"),
    p("bf::blenlib"),
    p("bf::blenloader"),
    p("bf::blentranslation"),
    p("bf::bmesh"),
    p("bf::depsgraph"),
    p("bf::dna"),
    p("bf::draw"),
    LinkLibrary { name: "bf_editor_uvedit", private: false },
    p("bf::gpu"),
    p("bf::imbuf"),
    p("bf::imbuf::movie"),
    p("bf::intern::clog"),
    p("bf::intern::guardedalloc"),
    p("bf::nodes"),
    p("bf::render"),
    p("bf::windowmanager"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormatFeature {
    OpenJpeg,
    Cineon,
    WebP,
}
impl ImageFormatFeature {
    pub const ALL: [Self; 3] = [Self::OpenJpeg, Self::Cineon, Self::WebP];
    pub fn option_name(self) -> &'static str {
        match self {
            Self::OpenJpeg => "WITH_IMAGE_OPENJPEG",
            Self::Cineon => "WITH_IMAGE_CINEON",
            Self::WebP => "WITH_IMAGE_WEBP",
        }
    }
    pub fn define_name(self) -> &'static str {
        self.option_name()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_image_openjpeg: bool,
    pub with_image_cineon: bool,
    pub with_image_webp: bool,
}
impl BuildOptions {
    pub fn feature_enabled(&self, f: ImageFormatFeature) -> bool {
        match f {
            ImageFormatFeature::OpenJpeg => self.with_image_openjpeg,
            ImageFormatFeature::Cineon => self.with_image_cineon,
            ImageFormatFeature::WebP => self.with_image_webp,
        }
    }
    pub fn defines(&self) -> Vec<&'static str> {
        ImageFormatFeature::ALL
            .into_iter()
            .filter(|f| self.feature_enabled(*f))
            .map(|f| f.define_name())
            .collect()
    }
}

/// Generated RNA headers must exist before this target compiles.
pub const BUILD_DEPENDENCIES: &[&str] = &["bf_rna"];

pub fn is_module_source(name: &str) -> bool {
    SOURCES.contains(&name)
}
pub fn public_libraries() -> Vec<&'static str> {
    LINK_LIBRARIES.iter().filter(|l| !l.private).map(|l| l.name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_graph() {
        assert_eq!(TARGET, "bf_editor_space_image");
        assert_eq!(SOURCES.len(), 8);
        assert!(is_module_source("image_ops.cc"));
        assert!(!is_module_source("space_graph.cc"));
        assert_eq!(public_libraries(), vec!["bf_editor_uvedit"]);
        assert_eq!(LINK_LIBRARIES.len(), 18);
    }
    #[test]
    fn feature_defines() {
        assert!(BuildOptions::default().defines().is_empty());
        let o = BuildOptions { with_image_webp: true, ..Default::default() };
        assert_eq!(o.defines(), vec!["WITH_IMAGE_WEBP"]);
    }
}
