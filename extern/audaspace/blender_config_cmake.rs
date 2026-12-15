//! Blender's Audaspace build configuration (non-cache variables).
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/blender_config.cmake` (49 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/blender_config.cmake";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Inputs Blender passes in from its own options.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BlenderOptions {
    pub with_codec_ffmpeg: bool,
    pub with_fftw3: bool,
    pub with_codec_sndfile: bool,
    pub with_rubberband: bool,
    pub with_jack: bool, pub with_jack_dynload: bool,
    pub with_pulseaudio: bool, pub with_pulseaudio_dynload: bool,
    pub with_pipewire: bool, pub with_pipewire_dynload: bool,
    pub with_openal: bool,
    pub with_sdl_audio: bool,
    pub with_python_numpy: bool,
}
/// The resulting Audaspace configuration. Deliberately NOT cache variables,
/// so they do not leak into Blender's main CMake configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct AudaspaceConfig {
    pub standalone: bool, pub build_demos: bool, pub shared_library: bool,
    pub with_c: bool, pub with_docs: bool, pub with_binding_docs: bool,
    pub with_ffmpeg: bool, pub with_fftw: bool, pub with_libsndfile: bool,
    pub with_rubberband: bool, pub separate_c: bool, pub with_python_module: bool,
    pub plugins: [bool; 9], // coreaudio, ffmpeg, jack, libsndfile, openal, pipewire, pulseaudio, sdl, wasapi
    pub dynload_jack: bool, pub dynload_pulseaudio: bool, pub dynload_pipewire: bool,
    pub default_plugin_path: &'static str,
    pub ffmpeg_found: bool, pub jack_found: bool, pub libsndfile_found: bool,
    pub openal_found: bool, pub libpulse_found: bool,
    pub pythonlibs_found: bool, pub numpy_found: bool,
    pub with_sdl: bool, pub sdl_found: bool, pub use_sdl3: bool,
}
pub fn configure(opts: &BlenderOptions) -> AudaspaceConfig {
    AudaspaceConfig {
        standalone: false, build_demos: false, shared_library: false,
        with_c: false, with_docs: false, with_binding_docs: false,
        with_ffmpeg: opts.with_codec_ffmpeg,
        with_fftw: opts.with_fftw3,
        with_libsndfile: opts.with_codec_sndfile,
        with_rubberband: opts.with_rubberband,
        separate_c: false, with_python_module: false,
        plugins: [false; 9],
        dynload_jack: opts.with_jack_dynload,
        dynload_pulseaudio: opts.with_pulseaudio_dynload,
        dynload_pipewire: opts.with_pipewire_dynload,
        default_plugin_path: "plugins",
        ffmpeg_found: opts.with_codec_ffmpeg,
        jack_found: opts.with_jack,
        libsndfile_found: opts.with_codec_sndfile,
        openal_found: opts.with_openal,
        libpulse_found: opts.with_pulseaudio,
        pythonlibs_found: true,
        numpy_found: opts.with_python_numpy,
        with_sdl: opts.with_sdl_audio,
        sdl_found: opts.with_sdl_audio,
        use_sdl3: opts.with_sdl_audio,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn mapping() {
        let cfg = configure(&BlenderOptions { with_codec_ffmpeg: true,
            with_sdl_audio: true, ..Default::default() });
        assert!(cfg.with_ffmpeg && cfg.ffmpeg_found);
        assert!(cfg.with_sdl && cfg.use_sdl3);
        assert!(!cfg.standalone && cfg.plugins.iter().all(|p| !p));
        assert!(cfg.pythonlibs_found);
    }
}
