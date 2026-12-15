//! Conversion of `source/blender/render/CMakeLists.txt`: the bf_render
//! library definition — include dirs, sources, link libraries and the
//! WITH_PYTHON / WITH_FREESTYLE / WITH_HYDRA conditionals, as data plus
//! the configuration logic that assembles them.

pub const ORIGINAL_PATH: &str = "source/blender/render/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_render";
pub const LIBRARY_ALIAS: &str = "bf::render";

/// Public include dir is `.` itself; the rest are private search paths.
pub const PUBLIC_INCLUDES: &[&str] = &["."];
pub const INCLUDES: &[&str] = &[
    "intern", "../compositor", "../compositor/cached_resources",
    "../compositor/derived_resources", "../compositor/utilities",
    "../functions", "../draw/intern", "../gpu/intern", "../makesrna",
    "../simulation", "../../../intern/mikktspace",
    "../../../intern/mantaflow/extern",
];
pub const SYSTEM_INCLUDES: &[&str] = &[];

pub const SOURCES: &[&str] = &[
    "intern/bake.cc", "intern/compositor.cc", "intern/engine.cc",
    "intern/initrender.cc", "intern/multires_bake.cc", "intern/pipeline.cc",
    "intern/render_result.cc", "intern/render_types.cc",
    "intern/texture_image.cc", "intern/texture_margin.cc",
    "intern/texture_procedural.cc", "intern/tile_highlight.cc",
    "intern/zbuf.cc",
];
pub const HEADERS: &[&str] = &[
    "RE_bake.h", "RE_compositor.hh", "RE_engine.h", "RE_multires_bake.h",
    "RE_pipeline.h", "RE_texture.h", "RE_texture_margin.h",
    "intern/pipeline.hh", "intern/render_result.h", "intern/render_types.h",
    "intern/texture_common.h", "intern/tile_highlight.h", "intern/zbuf.h",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkVisibility { Public, Private, Plain }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkLib { pub name: &'static str, pub visibility: LinkVisibility }

const fn lib(name: &'static str, v: LinkVisibility) -> LinkLib { LinkLib { name, visibility: v } }
use LinkVisibility::{Plain, Private, Public};

pub const LIBRARIES: &[LinkLib] = &[
    lib("bf::blenkernel", Private), lib("bf::blenlib", Private),
    lib("bf::blentranslation", Private), lib("bf::depsgraph", Private),
    lib("bf::dna", Private), lib("bf::draw", Private),
    lib("bf::gpu", Private), lib("bf::imbuf", Public),
    lib("bf::imbuf::movie", Private), lib("bf::intern::guardedalloc", Private),
    lib("bf_compositor", Plain), lib("bf_imbuf_openexr", Plain),
    lib("bf::intern::clog", Private), lib("bf::nodes", Private),
    lib("bf::sequencer", Private), lib("bf::windowmanager", Private),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_python: bool,
    pub with_freestyle: bool,
    pub with_hydra: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryConfig {
    pub includes: Vec<&'static str>,
    pub libraries: Vec<LinkLib>,
    pub definitions: Vec<&'static str>,
    pub subdirectories: Vec<&'static str>,
}

/// Assemble the effective configuration: base lists plus each enabled
/// feature's include dir, library and preprocessor definition. Hydra is
/// a subdirectory (its own library), not linked from here directly.
pub fn configure(opts: BuildOptions) -> LibraryConfig {
    let mut cfg = LibraryConfig {
        includes: INCLUDES.to_vec(),
        libraries: LIBRARIES.to_vec(),
        ..Default::default()
    };
    if opts.with_python {
        cfg.definitions.push("WITH_PYTHON");
        cfg.includes.push("../python");
    }
    if opts.with_freestyle {
        cfg.includes.push("../freestyle");
        cfg.libraries.push(lib("bf_freestyle", Plain));
        cfg.definitions.push("WITH_FREESTYLE");
    }
    if opts.with_hydra {
        cfg.subdirectories.push("hydra");
    }
    cfg
}

pub fn all_files() -> Vec<&'static str> {
    SOURCES.iter().chain(HEADERS).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base_config_has_no_optional_features() {
        let cfg = configure(BuildOptions::default());
        assert!(cfg.definitions.is_empty());
        assert!(cfg.subdirectories.is_empty());
        assert_eq!(cfg.libraries.len(), LIBRARIES.len());
        assert!(cfg.libraries.iter().any(|l| l.name == "bf::imbuf"
            && l.visibility == LinkVisibility::Public));
    }
    #[test]
    fn features_add_their_pieces() {
        let cfg = configure(BuildOptions { with_python: true, with_freestyle: true, with_hydra: true });
        assert_eq!(cfg.definitions, ["WITH_PYTHON", "WITH_FREESTYLE"]);
        assert!(cfg.includes.contains(&"../python"));
        assert!(cfg.includes.contains(&"../freestyle"));
        assert!(cfg.libraries.iter().any(|l| l.name == "bf_freestyle"));
        assert_eq!(cfg.subdirectories, ["hydra"]);
    }
    #[test]
    fn sources_and_headers_are_disjoint_and_complete() {
        assert_eq!(all_files().len(), 26);
        for s in SOURCES { assert!(s.ends_with(".cc")); }
    }
}
