//! Build description for the BVH library, as data: include dirs, sources,
//! headers, link libraries and the feature switches that extend them.
//! Own-word descriptor mirror of the CMake lists.
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "cycles_bvh";
pub const INCLUDE_DIRS: &[&str] = &[".."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

pub const SOURCES: &[&str] = &[
    "octree.cpp", "bvh.cpp", "bvh2.cpp", "binning.cpp", "build.cpp",
    "embree.cpp", "hiprt.cpp", "multi.cpp", "node.cpp", "optix.cpp",
    "sort.cpp", "split.cpp", "unaligned.cpp",
];
pub const SOURCES_METAL: &[&str] = &["metal.mm"];
pub const HEADERS: &[&str] = &[
    "octree.h", "bvh.h", "bvh2.h", "binning.h", "build.h", "embree.h",
    "hiprt.h", "multi.h", "node.h", "optix.h", "params.h", "sort.h",
    "split.h", "unaligned.h", "metal.h",
];
pub const BASE_LIBRARIES: &[&str] = &[
    "PUBLIC cycles_scene", "PUBLIC cycles_util",
    "PUBLIC bf::dependencies::optional::embree",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_cycles_device_metal: bool,
    pub with_embree: bool,
    pub embree_sycl_support: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryDescription {
    pub name: &'static str,
    pub include_dirs: Vec<&'static str>,
    pub system_include_dirs: Vec<&'static str>,
    pub sources: Vec<&'static str>,
    pub headers: Vec<&'static str>,
    pub libraries: Vec<String>,
    pub definitions: Vec<&'static str>,
}
/// Resolve the conditional lists the way the build script would.
pub fn describe(opts: BuildOptions, embree_libraries: &[&str], sycl_libraries: &[&str])
    -> LibraryDescription {
    let mut sources: Vec<&str> = SOURCES.to_vec();
    let mut definitions = Vec::new();
    if opts.with_cycles_device_metal {
        sources.extend_from_slice(SOURCES_METAL);
        definitions.push("WITH_METAL");
    }
    let mut libraries: Vec<String> = BASE_LIBRARIES.iter().map(|s| s.to_string()).collect();
    if opts.with_embree {
        libraries.extend(embree_libraries.iter().map(|s| s.to_string()));
        if opts.embree_sycl_support {
            libraries.extend(sycl_libraries.iter().map(|s| s.to_string()));
        }
    }
    LibraryDescription { name: LIBRARY_NAME, include_dirs: INCLUDE_DIRS.to_vec(),
        system_include_dirs: SYSTEM_INCLUDE_DIRS.to_vec(), sources,
        headers: HEADERS.to_vec(), libraries, definitions }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plain_build_has_no_metal_or_embree_libs() {
        let d = describe(BuildOptions::default(), &["embree4"], &["sycl"]);
        assert_eq!(d.sources.len(), SOURCES.len());
        assert!(d.definitions.is_empty() && d.libraries.len() == BASE_LIBRARIES.len());
    }
    #[test] fn switches_extend_lists() {
        let d = describe(BuildOptions { with_cycles_device_metal: true,
            with_embree: true, embree_sycl_support: true }, &["embree4"], &["sycl"]);
        assert!(d.sources.contains(&"metal.mm") && d.definitions == ["WITH_METAL"]);
        assert!(d.libraries.iter().any(|l| l == "embree4")
            && d.libraries.iter().any(|l| l == "sycl"));
    }
}
