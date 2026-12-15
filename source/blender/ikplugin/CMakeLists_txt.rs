//! Rust mirror of `source/blender/ikplugin/CMakeLists.txt` (7d892b4e).
//! Build description of `bf_ikplugin`: always the dispatch layer, plus
//! legacy/iTaSC plugin units behind WITH_IK_SOLVER / WITH_IK_ITASC.

pub const ORIGINAL_PATH: &str = "source/blender/ikplugin/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IkBuildOptions { pub with_ik_solver: bool, pub with_ik_itasc: bool }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IkLibrarySpec {
    pub name: &'static str,
    pub sources: Vec<&'static str>,
    pub include_dirs: Vec<&'static str>,
    pub system_include_dirs: Vec<&'static str>,
    pub link_libraries: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
    pub remove_extra_strict_flags: bool,
}

pub fn ikplugin_library(opts: IkBuildOptions) -> IkLibrarySpec {
    let mut spec = IkLibrarySpec {
        name: "bf_ikplugin",
        sources: vec!["intern/ikplugin_api.cc", "BIK_api.h", "intern/ikplugin_api.h"],
        include_dirs: vec!["."],
        system_include_dirs: Vec::new(),
        link_libraries: vec!["bf::blenkernel", "bf::blenlib", "bf::dna", "bf::intern::guardedalloc"],
        definitions: Vec::new(),
        remove_extra_strict_flags: true,
    };
    if opts.with_ik_solver {
        spec.link_libraries.push("bf_intern_iksolver");
        spec.include_dirs.push("../../../intern/iksolver/extern");
        spec.sources.extend(["intern/iksolver_plugin.cc", "intern/iksolver_plugin.h"]);
        spec.definitions.push("WITH_IK_SOLVER");
    }
    if opts.with_ik_itasc {
        spec.link_libraries.push("bf_intern_itasc");
        spec.include_dirs.push("../../../intern/itasc");
        spec.sources.extend(["intern/itasc_plugin.cc", "intern/itasc_plugin.h"]);
        spec.definitions.push("WITH_IK_ITASC");
    }
    spec
}

impl IkLibrarySpec {
    /// Zero backends => plugin table is only its null sentinel, BIK_* no-op.
    pub fn backend_count(&self) -> usize { self.definitions.len() }
    pub fn has_source(&self, path: &str) -> bool { self.sources.contains(&path) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variants() {
        let both = ikplugin_library(IkBuildOptions { with_ik_solver: true, with_ik_itasc: true });
        assert_eq!((both.backend_count(), both.sources.len()), (2, 7));
        let none = ikplugin_library(IkBuildOptions::default());
        assert_eq!((none.backend_count(), none.sources.len()), (0, 3));
        let legacy = ikplugin_library(IkBuildOptions { with_ik_solver: true, with_ik_itasc: false });
        assert!(!legacy.has_source("intern/itasc_plugin.cc"));
        assert_eq!(legacy.definitions, vec!["WITH_IK_SOLVER"]);
    }
}
