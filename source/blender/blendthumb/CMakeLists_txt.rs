//! Rust port of upstream Blender file `source/blender/blendthumb/CMakeLists.txt` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written-partial: CMake execution, codesign post-build step recorded as actions";


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform { Windows, Apple, Unix, Other }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlan {
    pub include_dirs: Vec<&'static str>,
    pub system_include_dirs: Vec<&'static str>,
    pub shared_src: Vec<&'static str>,
    pub target_name: Option<&'static str>,
    pub target_kind: Option<&'static str>, // "SHARED" | "MACOSX_BUNDLE" | "executable"
    pub extra_src: Vec<&'static str>,
    pub link_libs: Vec<&'static str>,
    pub properties: Vec<(&'static str, &'static str)>,
    pub link_options: Vec<&'static str>,
    pub post_build_actions: Vec<&'static str>,
}

pub fn build_plan(platform: Platform, with_buildinfo: bool) -> BuildPlan {
    let mut shared_src = vec!["src/blendthumb.hh", "src/blendthumb_extract.cc", "src/blendthumb_png.cc"];
    if with_buildinfo { shared_src.push("$<TARGET_OBJECTS:buildinfoobj>"); }
    let mut p = BuildPlan {
        include_dirs: vec!["../blenlib", "../blenloader_core", "../makesdna", "../../../intern/guardedalloc"],
        system_include_dirs: vec!["${ZLIB_INCLUDE_DIRS}"],
        shared_src, target_name: None, target_kind: None, extra_src: vec![],
        link_libs: vec![], properties: vec![], link_options: vec![], post_build_actions: vec![],
    };
    match platform {
        Platform::Windows => {
            p.target_name = Some("BlendThumb"); p.target_kind = Some("SHARED");
            p.extra_src = vec!["src/blendthumb_win32.cc", "src/blendthumb_win32.def",
                               "src/blendthumb_win32.rc", "src/blendthumb_win32_dll.cc"];
            p.link_libs = vec!["bf_blenlib", "bf_blenloader_core", "dbghelp.lib", "Version.lib", "Comctl32.lib"];
            // /OPT:ref drops unused blenlib shared-lib deps that break loading in debug.
            p.properties = vec![("LINK_FLAGS", "/OPT:ref"),
                                ("LINK_FLAGS_DEBUG", "/NODEFAULTLIB:msvcrt"),
                                ("VS_GLOBAL_VcpkgEnabled", "false")];
        }
        Platform::Apple => {
            p.target_name = Some("blender-thumbnailer"); p.target_kind = Some("MACOSX_BUNDLE");
            p.extra_src = vec!["src/thumbnail_provider.h", "src/thumbnail_provider.mm"];
            p.link_libs = vec!["bf_blenlib", "bf_blenloader_core", "-e _NSExtensionMain",
                               "-framework QuickLookThumbnailing"];
            p.properties = vec![("INSTALL_RPATH", "@loader_path/../../../../Resources/lib"),
                                ("XCODE_ATTRIBUTE_CODE_SIGN_IDENTITY", "")];
            p.link_options = vec!["LINKER:-no_adhoc_codesign"];
            p.post_build_actions = vec!["codesign --deep --force --sign - --entitlements ${CMAKE_SOURCE_DIR}/release/darwin/thumbnailer_entitlements.plist --timestamp=none $<TARGET_BUNDLE_DIR:blender-thumbnailer>"];
        }
        Platform::Unix => {
            p.target_name = Some("blender-thumbnailer"); p.target_kind = Some("executable");
            p.extra_src = vec!["src/blender_thumbnailer.cc"];
            p.link_libs = vec!["bf_blenlib", "bf_blenloader_core", "bf::dependencies::pthreads"];
        }
        Platform::Other => {}
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn win_dll() {
        let p = build_plan(Platform::Windows, false);
        assert_eq!(p.target_name, Some("BlendThumb"));
        assert!(p.properties.contains(&("LINK_FLAGS", "/OPT:ref")));
    }
    #[test] fn buildinfo_appended() {
        assert!(build_plan(Platform::Unix, true).shared_src.iter().any(|s| s.contains("buildinfoobj")));
        assert_eq!(build_plan(Platform::Other, false).target_name, None);
    }
}
