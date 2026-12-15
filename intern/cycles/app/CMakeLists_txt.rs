//! Cycles standalone/precompute executable build rules as data.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written-partial: CMake execution is modelled as data, not run";

pub const INCLUDE_DIRS: &[&str] = &[".."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const BASE_LIBRARIES: &[&str] = &[
    "cycles_device", "cycles_kernel", "cycles_scene", "cycles_session",
    "cycles_bvh", "cycles_subd", "cycles_graph", "cycles_util",
];
pub const STANDALONE_SOURCES: &[&str] = &[
    "cycles_standalone.cpp", "cycles_xml.cpp", "cycles_xml.h",
    "oiio_output_driver.cpp", "oiio_output_driver.h",
];
pub const GUI_SOURCES: &[&str] = &[
    "opengl/display_driver.cpp", "opengl/display_driver.h",
    "opengl/shader.cpp", "opengl/shader.h",
    "opengl/window.cpp", "opengl/window.h",
];
pub const PRECOMPUTE_SOURCES: &[&str] = &["cycles_precompute.cpp"];
pub const APPLE_SDL_FRAMEWORKS: &[&str] = &[
    "AudioToolbox", "AudioUnit", "Cocoa", "CoreAudio", "CoreHaptics",
    "CoreVideo", "ForceFeedback", "GameController",
];

#[derive(Clone, Debug, Default)]
pub struct AppBuildInputs {
    pub with_osl: bool,
    pub standalone_repository: bool,
    pub standalone: bool,
    pub standalone_gui: bool,
    pub with_usd: bool,
    pub apple: bool,
    pub install_prefix: String,
    pub usd_library_dir: String,
    pub precompute: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Executable {
    pub name: &'static str,
    pub sources: Vec<&'static str>,
    pub libraries: Vec<String>,
    pub install_destination: String,
    pub runtime_output_directory: Option<String>,
    pub link_flags: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppBuild {
    pub libraries: Vec<String>,
    pub definitions: Vec<&'static str>,
    pub executables: Vec<Executable>,
    pub tests: Vec<(&'static str, String)>,
    pub directory_installs: Vec<(String, String)>,
    pub install_libraries_for: Vec<&'static str>,
}

pub fn configure(input: &AppBuildInputs) -> AppBuild {
    let mut build = AppBuild::default();
    let mut lib: Vec<String> = BASE_LIBRARIES.iter().map(|s| s.to_string()).collect();
    if input.with_osl { lib.push("cycles_kernel_osl".into()); }
    lib.push(if input.standalone_repository { "extern_sky" } else { "bf_intern_sky" }.into());
    if input.standalone && input.standalone_gui {
        lib.push("bf::dependencies::epoxy".into());
        lib.push("bf::dependencies::optional::sdl".into());
    }
    if input.with_usd {
        build.definitions.extend([
            "__TBB_show_deprecation_message_atomic_H",
            "__TBB_show_deprecation_message_task_H",
        ]);
        lib.push("cycles_hydra".into());
        lib.push("bf::dependencies::optional::usd".into());
    }
    lib.push("<external libraries>".into()); // cycles_external_libraries_append
    build.libraries = lib.clone();

    let (output_dir, install_dir) = if input.apple && !input.standalone_repository {
        (Some("Blender.app/Contents/MacOS".to_string()),
         "Blender.app/Contents/MacOS".to_string())
    } else { (None, input.install_prefix.clone()) };

    if input.standalone {
        let mut sources = STANDALONE_SOURCES.to_vec();
        if input.standalone_gui { sources.extend(GUI_SOURCES); }
        let link_flags = if input.apple && input.standalone_gui {
            APPLE_SDL_FRAMEWORKS.iter().map(|f| format!(" -framework {f}")).collect()
        } else { String::new() };
        build.executables.push(Executable {
            name: "cycles", sources, libraries: lib,
            install_destination: install_dir.clone(),
            runtime_output_directory: output_dir.clone(), link_flags,
        });
        if input.standalone_repository {
            build.install_libraries_for.push("cycles");
            if input.with_usd && !input.usd_library_dir.is_empty() {
                build.directory_installs.push((
                    format!("{}/usd", input.usd_library_dir), input.install_prefix.clone()));
                build.directory_installs.push((
                    format!("{}/../plugin/usd", input.usd_library_dir),
                    input.install_prefix.clone()));
            }
        }
        build.tests.push(("cycles_version", "cycles --version".into()));
    }
    if input.precompute {
        let mut libraries = vec![
            "cycles_util".to_string(),
            "bf::dependencies::openimageio".into(),
            "bf::dependencies::optional::tbb".into(),
            "bf::dependencies::optional::osl".into(),
        ];
        if !input.standalone_repository {
            libraries.push("bf::intern::guardedalloc".into());
        }
        build.executables.push(Executable {
            name: "cycles_precompute", sources: PRECOMPUTE_SOURCES.to_vec(),
            libraries, install_destination: install_dir,
            runtime_output_directory: output_dir, link_flags: String::new(),
        });
    }
    build
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standalone_gui_usd() {
        let build = configure(&AppBuildInputs { standalone: true,
            standalone_gui: true, with_usd: true, with_osl: true,
            install_prefix: "/usr".into(), ..Default::default() });
        assert_eq!(build.executables[0].sources.len(), 11);
        assert!(build.libraries.iter().any(|l| l == "cycles_kernel_osl"));
        assert_eq!(build.tests[0].0, "cycles_version");
    }
    #[test]
    fn precompute_only() {
        let build = configure(&AppBuildInputs { precompute: true, ..Default::default() });
        assert_eq!(build.executables[0].name, "cycles_precompute");
        assert!(build.executables[0].libraries.iter()
            .any(|l| l == "bf::intern::guardedalloc"));
    }
}
