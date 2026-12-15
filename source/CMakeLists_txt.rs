//! Rust model of upstream `source/CMakeLists.txt` (Blender, GPL-2.0-or-later).
//!
//! Thin dispatch file: an optional legacy-OpenGL define, optional
//! Clang-Tidy wiring for the four C-family languages, then the single
//! `blender` subdirectory. Everything else lives under `source/blender`.

pub const ORIGINAL_PATH: &str = "source/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

/// The only subdirectory, added unconditionally.
pub const SUBDIRECTORIES: &[&str] = &["blender"];

/// Define added when `WITH_LEGACY_OPENGL` is on.
pub const LEGACY_OPENGL_DEFINE: &str = "-DWITH_LEGACY_OPENGL";

/// Extra argument passed to Clang-Tidy so unknown warning options in the
/// compile commands do not become errors.
pub const CLANG_TIDY_EXTRA_ARGS: &[&str] = &["--extra-arg=-Wno-error=unknown-warning-option"];

/// CMake variables wired to the Clang-Tidy command, one per language.
pub const CLANG_TIDY_VARIABLES: &[&str] = &[
    "CMAKE_C_CLANG_TIDY",
    "CMAKE_CXX_CLANG_TIDY",
    "CMAKE_OBJC_CLANG_TIDY",
    "CMAKE_OBJCXX_CLANG_TIDY",
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_legacy_opengl: bool,
    pub with_clang_tidy: bool,
    pub msvc: bool,
}

/// Global compile definitions this file adds.
pub fn compile_definitions(o: &BuildOptions) -> Vec<&'static str> {
    if o.with_legacy_opengl {
        vec![LEGACY_OPENGL_DEFINE]
    } else {
        Vec::new()
    }
}

/// Clang-Tidy configuration when enabled: the package is required
/// (`find_package(ClangTidy REQUIRED)`), and each language variable gets
/// the executable plus the extra args as a semicolon-joined list.
/// MSVC builds never get Clang-Tidy from here, even when requested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClangTidyConfig {
    /// Package search is REQUIRED: configuration fails when not found.
    pub package_required: bool,
    /// (variable, value) assignments in original order.
    pub assignments: Vec<(&'static str, String)>,
}

pub fn clang_tidy_config(o: &BuildOptions, clang_tidy_executable: &str) -> Option<ClangTidyConfig> {
    if !o.with_clang_tidy || o.msvc {
        return None;
    }
    let value = format!(
        "{};{}",
        clang_tidy_executable,
        CLANG_TIDY_EXTRA_ARGS.join(";")
    );
    Some(ClangTidyConfig {
        package_required: true,
        assignments: CLANG_TIDY_VARIABLES
            .iter()
            .map(|&var| (var, value.clone()))
            .collect(),
    })
}

/// Ordered subdirectories (always just `blender`).
pub fn selected_subdirs(_o: &BuildOptions) -> Vec<&'static str> {
    SUBDIRECTORIES.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_opengl_define_is_opt_in() {
        let off = BuildOptions::default();
        assert!(compile_definitions(&off).is_empty());
        let on = BuildOptions {
            with_legacy_opengl: true,
            ..Default::default()
        };
        assert_eq!(compile_definitions(&on), vec!["-DWITH_LEGACY_OPENGL"]);
    }

    #[test]
    fn clang_tidy_wires_four_languages_but_never_msvc() {
        let o = BuildOptions {
            with_clang_tidy: true,
            ..Default::default()
        };
        let cfg = clang_tidy_config(&o, "/usr/bin/clang-tidy").unwrap();
        assert!(cfg.package_required);
        assert_eq!(cfg.assignments.len(), 4);
        assert_eq!(
            cfg.assignments[1],
            (
                "CMAKE_CXX_CLANG_TIDY",
                "/usr/bin/clang-tidy;--extra-arg=-Wno-error=unknown-warning-option".to_string()
            )
        );
        let msvc = BuildOptions {
            with_clang_tidy: true,
            msvc: true,
            ..Default::default()
        };
        assert!(clang_tidy_config(&msvc, "/usr/bin/clang-tidy").is_none());
        assert!(clang_tidy_config(&BuildOptions::default(), "x").is_none());
    }

    #[test]
    fn always_descends_into_blender() {
        assert_eq!(selected_subdirs(&BuildOptions::default()), vec!["blender"]);
    }
}
