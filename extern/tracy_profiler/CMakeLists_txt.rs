//! Rust equivalent of upstream `extern/tracy_profiler/CMakeLists.txt`
//! (Blender Foundation, GPL-2.0-or-later): the build description for
//! the Tracy profiler GUI, fetched and built as an external project.
//!
//! Unlike the other `extern/` libraries this is not linked into
//! Blender: it declares two `ExternalProject` targets that clone the
//! Tracy repository at a pinned commit and build its `profiler`
//! sub-directory, installing into the top of the Blender build
//! directory. Both targets are `EXCLUDE_FROM_ALL`, so developers build
//! them manually (`make tracy_profiler` / `ninja tracy_profiler`):
//! `tracy_profiler` uses the default (Wayland-capable) backend and
//! `tracy_profiler_x11` passes `LEGACY=ON` for the legacy X11 backend.
//! The target name deliberately lacks the usual `extern_` prefix
//! because it is meant to be typed by hand. The pinned Tracy commit
//! must be kept in sync with the Tracy client dependency version in
//! `build_files/build_environment/cmake/versions.cmake`.
//!
//! This module models that description as data and can render it back
//! to equivalent CMake text.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/tracy_profiler/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Git repository the Tracy profiler is cloned from.
pub const TRACY_GIT_REPOSITORY: &str = "https://github.com/wolfpld/tracy.git";
/// Pinned Tracy commit (`TRACY_GIT_TAG`). Keep in sync with the Tracy
/// client dependency in
/// `build_files/build_environment/cmake/versions.cmake`.
pub const TRACY_GIT_TAG: &str = "a64b9a20294d59421a2f57aeca3c6383d8c48169";
/// Sub-directory of the Tracy checkout that is configured and built.
pub const TRACY_SOURCE_SUBDIR: &str = "profiler";
/// Install directory expression (`TRACY_INSTALL_DIR`): the top of the
/// Blender build directory, so the profiler binary lands next to the
/// Blender binary.
pub const TRACY_INSTALL_DIR: &str = "${CMAKE_BINARY_DIR}";

/// One `add_tracy_profiler(...)` invocation: an external-project
/// target building the Tracy profiler GUI.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProfilerTarget {
    /// Target name, typed manually by developers (hence no `extern_`
    /// prefix).
    pub name: &'static str,
    /// `LEGACY` CMake option: true selects the legacy X11 backend.
    pub use_legacy_x11_backend: bool,
    /// Excluded from the default build (`EXCLUDE_FROM_ALL TRUE`).
    pub exclude_from_all: bool,
}

impl ProfilerTarget {
    /// External-project prefix directory expression for this target.
    pub fn prefix(&self) -> String {
        format!("${{CMAKE_BINARY_DIR}}/{}", self.name)
    }

    /// `CMAKE_ARGS` passed to the Tracy configure step, as written
    /// upstream (build type is forwarded from the Blender build).
    pub fn cmake_args(&self) -> Vec<String> {
        vec![
            format!("-DCMAKE_INSTALL_PREFIX:PATH={TRACY_INSTALL_DIR}"),
            "-DCMAKE_DEBUG_POSTFIX=_d".to_string(),
            "-DCMAKE_BUILD_TYPE=${CMAKE_BUILD_TYPE}".to_string(),
            format!(
                "-DLEGACY={}",
                if self.use_legacy_x11_backend { "ON" } else { "OFF" }
            ),
        ]
    }

    /// Render this target's `add_tracy_profiler(...)` call.
    pub fn render_call(&self) -> String {
        format!(
            "add_tracy_profiler({} {})\n",
            self.name,
            if self.use_legacy_x11_backend { "ON" } else { "OFF" }
        )
    }
}

/// The default profiler target (Wayland-capable backend).
pub const TRACY_PROFILER: ProfilerTarget = ProfilerTarget {
    name: "tracy_profiler",
    use_legacy_x11_backend: false,
    exclude_from_all: true,
};

/// The legacy-X11-backend profiler target variant.
pub const TRACY_PROFILER_X11: ProfilerTarget = ProfilerTarget {
    name: "tracy_profiler_x11",
    use_legacy_x11_backend: true,
    exclude_from_all: true,
};

/// Both profiler targets declared by the CMake file, in order.
pub const TARGETS: &[ProfilerTarget] = &[TRACY_PROFILER, TRACY_PROFILER_X11];

/// Render the equivalent CMake declaration, including the
/// `add_tracy_profiler` function definition.
pub fn render_cmake() -> String {
    let mut out = String::new();
    out.push_str("include(ExternalProject)\n\n");
    out.push_str(&format!("set(TRACY_INSTALL_DIR {TRACY_INSTALL_DIR})\n"));
    out.push_str(
        "# NOTE: Keep version in sync with the tracy client dependency in \
         build_files/build_environment/cmake/versions.cmake.\n",
    );
    out.push_str(&format!("set(TRACY_GIT_TAG {TRACY_GIT_TAG})\n\n"));
    out.push_str(
        "function(add_tracy_profiler target_name use_legacy_x11_backend)\n    \
         ExternalProject_Add(${target_name}\n      \
         GIT_REPOSITORY https://github.com/wolfpld/tracy.git\n      \
         GIT_TAG ${TRACY_GIT_TAG}\n\n      \
         PREFIX ${CMAKE_BINARY_DIR}/${target_name}\n      \
         SOURCE_SUBDIR profiler\n      \
         EXCLUDE_FROM_ALL TRUE\n\n      \
         INSTALL_DIR ${TRACY_INSTALL_DIR}\n\n      \
         BUILD_COMMAND ${CMAKE_COMMAND} --build . --config $<CONFIG>\n\n      \
         CMAKE_ARGS\n        \
         -DCMAKE_INSTALL_PREFIX:PATH=${TRACY_INSTALL_DIR}\n        \
         -DCMAKE_DEBUG_POSTFIX=_d\n        \
         -DCMAKE_BUILD_TYPE=${CMAKE_BUILD_TYPE}\n        \
         -DLEGACY=${use_legacy_x11_backend}\n    )\nendfunction()\n\n",
    );
    for target in TARGETS {
        out.push_str(&target.render_call());
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_manual_targets() {
        assert_eq!(TARGETS.len(), 2);
        assert!(TARGETS.iter().all(|t| t.exclude_from_all));
        assert!(!TRACY_PROFILER.use_legacy_x11_backend);
        assert!(TRACY_PROFILER_X11.use_legacy_x11_backend);
        assert_eq!(TRACY_PROFILER.prefix(), "${CMAKE_BINARY_DIR}/tracy_profiler");
    }

    #[test]
    fn cmake_args_forward_build_type_and_backend() {
        let args = TRACY_PROFILER_X11.cmake_args();
        assert!(args.iter().any(|a| a == "-DLEGACY=ON"));
        assert!(args.iter().any(|a| a == "-DCMAKE_BUILD_TYPE=${CMAKE_BUILD_TYPE}"));
        assert!(args.iter().any(|a| a == "-DCMAKE_DEBUG_POSTFIX=_d"));
        assert!(TRACY_PROFILER.cmake_args().iter().any(|a| a == "-DLEGACY=OFF"));
    }

    #[test]
    fn rendered_cmake_keeps_key_facts() {
        let text = render_cmake();
        assert!(text.contains(TRACY_GIT_TAG));
        assert!(text.contains("EXCLUDE_FROM_ALL TRUE"));
        assert!(text.contains("add_tracy_profiler(tracy_profiler OFF)"));
        assert!(text.contains("add_tracy_profiler(tracy_profiler_x11 ON)"));
    }
}
