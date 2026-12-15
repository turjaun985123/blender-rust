//! Rust model of upstream `CMakeLists.txt` (Blender, GPL-2.0-or-later).
//!
//! The original is the top-level build configuration: early sanity checks,
//! ~180 `WITH_*` build options with platform-conditional declaration, cache
//! variables, option dependency/incompatibility rules, compiler warning-flag
//! tables per compiler family, Ninja job-pool heuristics, subdirectory and
//! include selection, and the first-run configuration report. This module
//! reproduces that as data tables (extracted in full, in original order,
//! each row carrying its original line number and enclosing condition) plus
//! decision functions for the checks and derivations. CMake side effects
//! (cache writes, `try_compile` flag probing, package searches, printing)
//! are recorded as action rows rather than executed; the `.cmake` files it
//! includes are modelled in their own modules.

pub const ORIGINAL_PATH: &str = "CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 2724;
pub const STATUS: &str = "written";

/// Minimum CMake version demanded before anything else runs.
pub const CMAKE_MINIMUM_VERSION: (u32, u32) = (3, 21);
/// Project name passed to `project(...)`; testing is enabled right after.
pub const PROJECT_NAME: &str = "Blender";
/// Policies set to NEW when the running CMake knows them:
/// CMP0144 (uppercase `<Package>_ROOT` for find_package) and
/// CMP0177 (normalized install destinations).
pub const POLICIES_SET_NEW: &[&str] = &["CMP0144", "CMP0177"];
/// Module search path appended early, relative to the source root.
pub const CMAKE_MODULE_PATH_APPEND: &str = "build_files/cmake/Modules";
/// Default build type when `CMAKE_BUILD_TYPE_INIT` is undefined (advanced).
pub const DEFAULT_BUILD_TYPE_INIT: &str = "Release";
/// Default install message verbosity when undefined.
pub const DEFAULT_INSTALL_MESSAGE: &str = "LAZY";
/// C++ standard: 20, required, no compiler extensions.
pub const CXX_STANDARD: u32 = 20;
/// Minimum Python version when `WITH_PYTHON` and a version is already known.
pub const PYTHON_MINIMUM_VERSION: (u32, u32) = (3, 13);
/// Minimum compiler versions checked up front (GCC / non-Apple Clang /
/// MSVC internal version number for VS2019 16.9.16).
pub const GCC_MINIMUM_VERSION: (u32, u32, u32) = (14, 0, 0);
pub const CLANG_MINIMUM_VERSION: (u32, u32) = (17, 0);
pub const MSVC_MINIMUM_INTERNAL_VERSION: u32 = 1928;
/// A `startup.blend` smaller than this is an LFS pointer file, not data.
pub const STARTUP_BLEND_MINIMUM_BYTES: u64 = 1024;
/// CMake 3.28.2 breaks PCH+unity builds, so unity is forced off there.
pub const UNITY_BUILD_BROKEN_CMAKE: (u32, u32, u32) = (3, 28, 2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionDefault {
    On,
    Off,
    /// Default computed from the platform/options just before declaration;
    /// the text states the rule.
    Dynamic(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildOption {
    pub line: u32,
    pub name: &'static str,
    pub description: &'static str,
    pub default: OptionDefault,
    pub advanced: bool,
    /// Enclosing condition(s) at declaration; empty means unconditional.
    /// `else of (...)` / `elseif after:` mark the branch taken.
    pub guard: &'static str,
}

/// Every `option(...)` declaration, in original order. Names declared under
/// several platform branches appear once per branch (e.g. the thumbnailer
/// and the Vulkan backend), exactly as in the original.
pub const OPTIONS: &[BuildOption] = &[
    BuildOption { line: 184, name: "WITH_BLENDER", description: "Build Blender (disable to build only Cycles stand-alone).", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 188, name: "WITH_BLENDER_THUMBNAILER", description: "Build \"BlendThumb.dll\" helper for Windows explorer integration to support extracting thumbnails from `.blend` files.", default: OptionDefault::On, advanced: false, guard: "WIN32" },
    BuildOption { line: 194, name: "WITH_BLENDER_THUMBNAILER", description: "Build stand-alone \"blender-thumbnailer\" command-line thumbnail extraction utility, intended for use by file-managers to extract PNG images from `.blend` files.", default: OptionDefault::On, advanced: false, guard: "(UNIX AND NOT APPLE) [elseif after: WIN32]" },
    BuildOption { line: 200, name: "WITH_BLENDER_THUMBNAILER", description: "Build \"blender-thumbnailer.appex\" extension for Finder/QuickLook thumbnail support for blend files.", default: OptionDefault::On, advanced: false, guard: "(APPLE) [elseif after: (UNIX AND NOT APPLE) [elseif after: WIN32]]" },
    BuildOption { line: 207, name: "WITH_INTERNATIONAL", description: "Enable I18N (UI translation)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 209, name: "WITH_PYTHON", description: "Enable Embedded Python API (only disable for development)", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 210, name: "WITH_PYTHON_SECURITY", description: "Disable execution of scripts within blend files by default", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 217, name: "WITH_PYTHON_SAFETY", description: "Enable internal API error checking to track invalid data to prevent a crash on access (at the expense of some efficiency, only enable for development).", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 223, name: "WITH_PYTHON_MODULE", description: "Enable building as a Python module which runs without a user interface, like running regular Blender in background mode. This installs to PYTHON_SITE_PACKAGES (or CMAKE_INSTALL_PREFIX if WITH_INSTALL_PORTABLE is enabled).", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 230, name: "WITH_BUILDINFO", description: "Include extra build details (only disable for development & faster builds)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 250, name: "WITH_UNITY_BUILD", description: "Enable unity build for modules that support it to improve compile times. WARNING: this option allows files to be built without all necessary headers! This option should be disabled before manipulating or removing headers.", default: OptionDefault::On, advanced: true, guard: "NOT ${CMAKE_VERSION} VERSION_EQUAL 3.28.2" },
    BuildOption { line: 263, name: "WITH_COMPILER_PRECOMPILED_HEADERS", description: "Use pre-compiled headers to speed up compilation.", default: OptionDefault::On, advanced: true, guard: "COMMAND target_precompile_headers" },
    BuildOption { line: 284, name: "WITH_OPTIMIZED_BUILD_TOOLS", description: "Enable optimizations even on Debug builds for executables used for the build process", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 290, name: "WITH_IK_ITASC", description: "Enable ITASC IK solver (only disable for development & for incompatible C++ compilers)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 294, name: "WITH_IK_SOLVER", description: "Enable Legacy IK solver (only disable for development)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 298, name: "WITH_FFTW3", description: "Enable FFTW3 support (Used for ocean sim, compositor glare & convolve, and audio effects)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 299, name: "WITH_PUGIXML", description: "Enable PugiXML support (Used for OpenImageIO, Grease Pencil SVG export)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 300, name: "WITH_BULLET", description: "Enable Bullet (Physics Engine)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 301, name: "WITH_SYSTEM_BULLET", description: "Use the system's Bullet library (currently unsupported due to missing features in upstream)", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 307, name: "WITH_XR_OPENXR", description: "Enable VR features through the OpenXR specification", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 309, name: "WITH_GMP", description: "Enable features depending on GMP (Exact Boolean)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 310, name: "WITH_MANIFOLD", description: "Enable features depending on Manifold (Fast Robust Boolean)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 312, name: "WITH_OPENIMAGEDENOISE", description: "Enable OpenImageDenoise (Cycles denoiser and the compositor Denoise node)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 314, name: "WITH_DLSS", description: "Enable NVIDIA DLSS Ray Reconstruction support", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 316, name: "WITH_OPENSUBDIV", description: "Enable OpenSubdiv for surface subdivision", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 318, name: "WITH_POTRACE", description: "Enable features relying on Potrace", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 319, name: "WITH_OPENVDB", description: "Enable features relying on OpenVDB", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 320, name: "WITH_OPENVDB_BLOSC", description: "Enable blosc compression for OpenVDB (only enable if OpenVDB was built with blosc support)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 324, name: "WITH_OPENVDB_3_ABI_COMPATIBLE", description: "Assume OpenVDB library has been compiled with version 3 ABI compatibility", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 329, name: "WITH_NANOVDB", description: "Enable usage of NanoVDB data structure for rendering on the GPU", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 330, name: "WITH_HARU", description: "Enable features relying on Libharu (Grease Pencil PDF export)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 333, name: "WITH_GHOST_DEBUG", description: "Enable debugging output for the GHOST library", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 336, name: "WITH_GHOST_SDL", description: "Enable building Blender against SDL for windowing rather than the native APIs", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 343, name: "WITH_GHOST_X11", description: "Enable building Blender against X11 for windowing", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    BuildOption { line: 346, name: "WITH_GHOST_WAYLAND", description: "Enable building Blender against Wayland for windowing", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    BuildOption { line: 350, name: "WITH_GHOST_DBUS", description: "Enable reading desktop settings over DBUS, such as the light/dark theme preference. Requires the `dbus-1` headers at build time.", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT (APPLE OR HAIKU) && WITH_GHOST_WAYLAND" },
    BuildOption { line: 358, name: "WITH_GHOST_DBUS_DYNLOAD", description: "Enable runtime dynamic loading of `libdbus` (avoids a link time dependency)", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    BuildOption { line: 365, name: "WITH_GHOST_CSD", description: "Enable client side decorations with Wayland", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT (APPLE OR HAIKU) && WITH_GHOST_WAYLAND" },
    BuildOption { line: 368, name: "WITH_GHOST_WAYLAND_DYNLOAD", description: "Enable runtime dynamic loading of WAYLAND libraries", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT (APPLE OR HAIKU) && WITH_GHOST_WAYLAND" },
    BuildOption { line: 385, name: "WITH_GHOST_XDND", description: "Enable drag'n'drop support on X11 using XDND protocol", default: OptionDefault::On, advanced: false, guard: "WITH_GHOST_X11" },
    BuildOption { line: 389, name: "WITH_HEADLESS", description: "Build without graphical support (renderfarm, server mode only)", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 392, name: "WITH_QUADRIFLOW", description: "Build with QuadriFlow remesher support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 394, name: "WITH_AUDASPACE", description: "Build with Audaspace (base Blender audio library)", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 395, name: "WITH_SYSTEM_AUDASPACE", description: "Build with external Audaspace library installed on the system", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 396, name: "WITH_RUBBERBAND", description: "Build with Rubber Band for audio time-stretching and pitch-scaling (used by Audaspace)", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 409, name: "WITH_X11_XINPUT", description: "Enable X11 Xinput (tablet support and Unicode input)", default: OptionDefault::On, advanced: false, guard: "WITH_GHOST_X11" },
    BuildOption { line: 410, name: "WITH_X11_XFIXES", description: "Enable X11 XWayland cursor warping workaround", default: OptionDefault::On, advanced: false, guard: "WITH_GHOST_X11" },
    BuildOption { line: 414, name: "WITH_SYSTEM_FREETYPE", description: "Use the FreeType library provided by the operating system", default: OptionDefault::Off, advanced: false, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 423, name: "WITH_CPU_CHECK", description: "Report when a CPU is not compatible on startup instead of failing to start with an inscrutable error.", default: OptionDefault::On, advanced: true, guard: "(NOT WITH_PYTHON_MODULE) AND ( (WIN32 AND (CMAKE_SYSTEM_PROCESSOR STREQUAL AMD64 )) OR (WIN32 AND (CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 )) OR ((UNIX AND NOT APPLE) AND (CMAKE_SYSTEM_PROCESSOR STREQUAL x86_64 )))" },
    BuildOption { line: 434, name: "WITH_MOD_FLUID", description: "Enable Mantaflow Fluid Simulation Framework", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 435, name: "WITH_MOD_REMESH", description: "Enable Remesh Modifier", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 436, name: "WITH_MOD_OCEANSIM", description: "Enable Ocean Modifier", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 439, name: "WITH_UV_SLIM", description: "Enable the SLIM UV unwrapping solver", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 442, name: "WITH_IMAGE_OPENJPEG", description: "Enable OpenJpeg Support (http://www.openjpeg.org)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 443, name: "WITH_IMAGE_CINEON", description: "Enable CINEON and DPX Image Support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 444, name: "WITH_IMAGE_WEBP", description: "Enable WebP Image Support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 447, name: "WITH_CODEC_FFMPEG", description: "Enable FFmpeg Support (http://ffmpeg.org)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 448, name: "WITH_CODEC_SNDFILE", description: "Enable libsndfile Support (http://www.mega-nerd.com/libsndfile)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 451, name: "WITH_ALEMBIC", description: "Enable Alembic Support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 454, name: "WITH_USD", description: "Enable Universal Scene Description (USD) Support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 457, name: "WITH_MATERIALX", description: "Enable MaterialX Support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 460, name: "WITH_HYDRA", description: "Enable Hydra render engine", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 463, name: "WITH_STORM_TESTS_VULKAN", description: "Enable Storm tests using the Vulkan backend. Requires WITH_HYDRA.", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 470, name: "WITH_FRIBIDI", description: "Enable features relying on FriBidi", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 471, name: "WITH_HARFBUZZ", description: "Enable features relying on HarfBuzz", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 474, name: "WITH_IO_WAVEFRONT_OBJ", description: "Enable Wavefront-OBJ 3D file format support (*.obj)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 475, name: "WITH_IO_PLY", description: "Enable PLY 3D file format support (*.ply)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 476, name: "WITH_IO_STL", description: "Enable STL 3D file format support (*.stl)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 477, name: "WITH_IO_FBX", description: "Enable FBX 3D file format support (*.fbx)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 478, name: "WITH_IO_GREASE_PENCIL", description: "Enable Grease Pencil file format IO (*.svg, *.pdf)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 479, name: "WITH_IO_SPZ", description: "Enable SPZ compressed 3D gaussian splats file format support (*.spz)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 482, name: "WITH_SDL_AUDIO", description: "Enable SDL audio support", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 483, name: "WITH_OPENAL", description: "Enable OpenAL Support (http://www.openal.org)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 485, name: "WITH_COREAUDIO", description: "Enable CoreAudio for audio support on macOS", default: OptionDefault::On, advanced: false, guard: "APPLE" },
    BuildOption { line: 494, name: "WITH_JACK", description: "Enable JACK Support (http://www.jackaudio.org)", default: OptionDefault::Dynamic("ON except on Apple, where OFF"), advanced: false, guard: "NOT WIN32" },
    BuildOption { line: 496, name: "WITH_JACK_DYNLOAD", description: "Enable runtime dynamic loading of JACK libraries", default: OptionDefault::Off, advanced: false, guard: "NOT WIN32" },
    BuildOption { line: 501, name: "WITH_PULSEAUDIO", description: "Enable PulseAudio for audio support on Linux/Unix", default: OptionDefault::On, advanced: false, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 502, name: "WITH_PULSEAUDIO_DYNLOAD", description: "Enable runtime dynamic loading of PulseAudio libraries", default: OptionDefault::Off, advanced: false, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 503, name: "WITH_PIPEWIRE", description: "Enable PipeWire for audio support on Linux/Unix", default: OptionDefault::On, advanced: false, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 504, name: "WITH_PIPEWIRE_DYNLOAD", description: "Enable runtime dynamic loading of PipeWire libraries", default: OptionDefault::Off, advanced: false, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 510, name: "WITH_WASAPI", description: "Enable Windows Audio Session API for audio support on Windows", default: OptionDefault::On, advanced: false, guard: "WIN32" },
    BuildOption { line: 516, name: "WITH_DRACO", description: "Enable Draco mesh compression library (used by the glTF add-on)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 517, name: "WITH_MESHOPTIMIZER", description: "Enable meshoptimizer compression library (used by the glTF add-on)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 518, name: "WITH_KTX", description: "Enable KTX texture support (used by the glTF add-on)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 521, name: "WITH_LIBMV", description: "Enable Libmv structure from motion library", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 524, name: "WITH_SYSTEM_GFLAGS", description: "Use system-wide Gflags instead of a bundled one", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 525, name: "WITH_SYSTEM_GLOG", description: "Use system-wide Glog instead of a bundled one", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 530, name: "WITH_FREESTYLE", description: "Enable Freestyle (advanced edges rendering)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 533, name: "WITH_JOLT", description: "Enable the Jolt Physics library", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 536, name: "WITH_OPENTIMELINEIO", description: "Enable Video Sequencer OpenTimelineIO support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 543, name: "WITH_LIBS_PRECOMPILED", description: "Detect and link against pre-compiled libraries (typically found under \"lib/<platform>/\"). Disabling this option will use the system libraries although cached paths that point to pre-compiled libraries will be left as-is.", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 551, name: "WITH_STATIC_LIBS", description: "Try to link with static libraries, as much as possible, to make Blender more portable across distributions", default: OptionDefault::Off, advanced: false, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 560, name: "WITH_INPUT_IME", description: "Enable Input Method Editor (IME) for complex Asian character input", default: OptionDefault::On, advanced: false, guard: "WIN32 OR APPLE OR ((UNIX AND (NOT HAIKU)) AND WITH_GHOST_WAYLAND)" },
    BuildOption { line: 564, name: "WITH_INPUT_NDOF", description: "Enable NDOF input devices (SpaceNavigator and friends)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 568, name: "WITH_INSTALL_PORTABLE", description: "Install a redistributable runtime into CMAKE_INSTALL_PREFIX (otherwise use a system directory layout, or install into PYTHON_SITE_PACKAGES for WITH_PYTHON_MODULE)", default: OptionDefault::On, advanced: false, guard: "UNIX AND (NOT APPLE OR WITH_PYTHON_MODULE)" },
    BuildOption { line: 578, name: "WITH_PYTHON_INSTALL", description: "Copy Python into the Blender install directory", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 580, name: "WITH_INSTALL_COPYRIGHT", description: "Copy the official Blender Authors copyright.txt into the Blender install directory", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 587, name: "WITH_PYTHON_NUMPY", description: "Include NumPy in Blender (used by Audaspace and Mantaflow)", default: OptionDefault::On, advanced: false, guard: "(WITH_AUDASPACE AND NOT WITH_SYSTEM_AUDASPACE) OR WITH_MOD_FLUID" },
    BuildOption { line: 601, name: "WITH_PYTHON_INSTALL_NUMPY", description: "Copy system NumPy into the Blender install directory", default: OptionDefault::On, advanced: false, guard: "WITH_PYTHON_INSTALL" },
    BuildOption { line: 604, name: "WITH_PYTHON_INSTALL_REQUESTS", description: "Copy system requests into the Blender install directory", default: OptionDefault::On, advanced: false, guard: "WITH_PYTHON_INSTALL && UNIX AND NOT APPLE" },
    BuildOption { line: 614, name: "WITH_PYTHON_INSTALL_ZSTANDARD", description: "Copy Zstandard Python module into the Blender install directory", default: OptionDefault::On, advanced: false, guard: "WITH_PYTHON_INSTALL" },
    BuildOption { line: 621, name: "WITH_COMPILER_SIMD", description: "Add the recommended Blender default SIMD flags to the compiler's C_FLAGS/CXX_FLAGS", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 628, name: "WITH_EMBREE", description: "Build Cycles with Embree support, and use Embree BVH in Blender", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 632, name: "WITH_CYCLES", description: "Enable Cycles Render Engine", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 633, name: "WITH_CYCLES_OSL", description: "Build Cycles with OpenShadingLanguage support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 634, name: "WITH_CYCLES_PATH_GUIDING", description: "Build Cycles with path guiding support", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 635, name: "WITH_CYCLES_DEBUG", description: "Build Cycles with options useful for debugging (e.g., MIS)", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 637, name: "WITH_CYCLES_STANDALONE", description: "Build Cycles standalone application", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 638, name: "WITH_CYCLES_STANDALONE_GUI", description: "Build Cycles standalone with GUI", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 639, name: "WITH_CYCLES_PRECOMPUTE", description: "Build Cycles data precomputation tool", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 641, name: "WITH_CYCLES_HYDRA_RENDER_DELEGATE", description: "Build Cycles Hydra render delegate", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 643, name: "WITH_CYCLES_PARALLEL_DEVICE_KERNEL_BUILD", description: "Build Cycles kernels of different devices in parallel (faster, but uses more memory)", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 647, name: "WITH_CYCLES_DEBUG_NAN", description: "Build Cycles with additional asserts for detecting NaNs and invalid values", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 651, name: "WITH_CYCLES_NATIVE_ONLY", description: "Build Cycles with native kernel only (which fits the current CPU, use for development only)", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 655, name: "WITH_CYCLES_KERNEL_ASAN", description: "Build Cycles kernels with address sanitizer when WITH_COMPILER_ASAN is on, even if it's very slow", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 663, name: "WITH_CYCLES_TEST_OSL", description: "Run additional Cycles tests with OSL enabled", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 676, name: "WITH_CYCLES_DEVICE_CUDA", description: "Enable Cycles NVIDIA CUDA compute support", default: OptionDefault::On, advanced: true, guard: "NOT APPLE" },
    BuildOption { line: 677, name: "WITH_CYCLES_DEVICE_OPTIX", description: "Enable Cycles NVIDIA OptiX support", default: OptionDefault::On, advanced: false, guard: "NOT APPLE" },
    BuildOption { line: 680, name: "WITH_CYCLES_CUDA_BINARIES", description: "Build Cycles NVIDIA CUDA binaries", default: OptionDefault::Off, advanced: false, guard: "NOT APPLE" },
    BuildOption { line: 685, name: "WITH_CYCLES_CUDA_BUILD_SERIAL", description: "Build cubins one after another (useful on machines with limited RAM)", default: OptionDefault::Off, advanced: true, guard: "NOT APPLE" },
    BuildOption { line: 689, name: "WITH_CUDA_DYNLOAD", description: "Dynamically load CUDA libraries at runtime (for developers, makes cuda-gdb work)", default: OptionDefault::On, advanced: true, guard: "NOT APPLE" },
    BuildOption { line: 713, name: "WITH_CYCLES_DEVICE_HIP", description: "Enable Cycles AMD HIP support", default: OptionDefault::On, advanced: true, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    BuildOption { line: 714, name: "WITH_CYCLES_HIP_BINARIES", description: "Build Cycles AMD HIP binaries", default: OptionDefault::Off, advanced: false, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    BuildOption { line: 728, name: "WITH_CYCLES_DEVICE_HIPRT", description: "Enable Cycles AMD HIPRT support", default: OptionDefault::Off, advanced: true, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    BuildOption { line: 734, name: "WITH_CYCLES_DEVICE_METAL", description: "Enable Cycles Apple Metal compute support", default: OptionDefault::On, advanced: false, guard: "APPLE" },
    BuildOption { line: 741, name: "WITH_CYCLES_DEVICE_ONEAPI", description: "Enable Cycles oneAPI compute support", default: OptionDefault::Off, advanced: false, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    BuildOption { line: 742, name: "WITH_CYCLES_ONEAPI_BINARIES", description: "Enable Ahead-Of-Time compilation for Cycles oneAPI device", default: OptionDefault::Off, advanced: false, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    BuildOption { line: 746, name: "WITH_CYCLES_ONEAPI_SOFTWARE_TEXTURING", description: "Use software texture lookup and interpolation instead of GPU hardware samplers", default: OptionDefault::Off, advanced: true, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    BuildOption { line: 769, name: "WITH_DRAW_DEBUG", description: "Add extra debug capabilities to Draw Manager", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 773, name: "WITH_LLVM", description: "Use LLVM", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 774, name: "LLVM_STATIC", description: "Link with LLVM static libraries", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 776, name: "WITH_CLANG", description: "Use Clang", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 779, name: "WITH_MEM_JEMALLOC", description: "Enable malloc replacement (https://jemalloc.net)", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 784, name: "WITH_MEM_VALGRIND", description: "Enable extended valgrind support for better reporting", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 787, name: "WITH_ASSERT_ABORT", description: "Call abort() when raising an assertion through BLI_assert()", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 790, name: "WITH_ASSERT_RELEASE", description: "Build with asserts enabled even for non-debug configurations", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 794, name: "WITH_CLANG_TIDY", description: "Use Clang Tidy to analyze the source code (only enable for development on Linux/macOS, or Windows using the Visual Studio IDE)", default: OptionDefault::Off, advanced: true, guard: "UNIX OR (CMAKE_GENERATOR MATCHES ^Visual Studio.+ )" },
    BuildOption { line: 802, name: "WITH_TBB", description: "Enable multi-threading. TBB is also required for features such as Cycles, OpenVDB and USD", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 809, name: "WITH_TBB_MALLOC_PROXY", description: "Enable the TBB malloc replacement", default: OptionDefault::On, advanced: false, guard: "WIN32 AND NOT CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64" },
    BuildOption { line: 815, name: "WITH_EXPERIMENTAL_FEATURES", description: "Enable experimental features (alpha builds only, forced OFF for beta/rc/release)", default: OptionDefault::On, advanced: false, guard: "" },
    BuildOption { line: 828, name: "WITH_GTESTS", description: "Enable GTest unit testing", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 829, name: "WITH_GPU_RENDER_TESTS", description: "Enable GPU render related unit testing (EEVEE, Workbench, Hydra Storm and Grease Pencil)", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 833, name: "WITH_GPU_RENDER_TESTS_VULKAN", description: "Enable GPU render related unit testing using Vulkan", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 838, name: "WITH_GPU_RENDER_TESTS_HEADED", description: "Enable GPU render related unit testing that doesn't work in background mode. These tests require an environment with a display server to run. Requires WITH_GPU_RENDER_TESTS.", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 845, name: "WITH_GPU_BACKEND_TESTS", description: "Enable GPU backend related unit testing", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 849, name: "WITH_GPU_DRAW_TESTS", description: "Enable GPU drawing related unit testing (draw manager)", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 853, name: "WITH_GPU_COMPOSITOR_TESTS", description: "Enable regression testing for GPU compositor", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 854, name: "WITH_GPU_MESH_PAINT_TESTS", description: "Enable visual render-based regression testing for mesh painting", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 858, name: "WITH_UI_TESTS", description: "Enable user-interface tests (Experimental)", default: OptionDefault::Off, advanced: false, guard: "" },
    BuildOption { line: 870, name: "WITH_UI_TESTS_HEADLESS", description: "Enable user-interface tests using a headless display server. Currently this depends on WITH_GHOST_WAYLAND and the weston compositor (Experimental)", default: OptionDefault::Dynamic("ON when WITH_GHOST_WAYLAND, else OFF"), advanced: false, guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    BuildOption { line: 878, name: "WITH_LINUX_OFFICIAL_RELEASE_TESTS", description: "Enable sanity check tests for the linux official release. These tests are only relevant for checking that our official Linux releases are portable and packaged properly. For example, that we don't link to any unexpected system libraries.", default: OptionDefault::Off, advanced: false, guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    BuildOption { line: 890, name: "WITH_UI_TESTS_VULKAN", description: "Enable UI tests using the Vulkan backend. Requires WITH_UI_TESTS and WITH_GPU_RENDER_TESTS_VULKAN.", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 897, name: "WITH_TESTS_EXPERIMENTAL", description: "Run tests marked as experimental. These tests are labeled as such due to long runtime, flakey results, or other issues that make them unsuitable for blocking a build on.", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 908, name: "WITH_TESTS_BATCHED", description: "Run multiple tests in a single Blender invocation, for faster test execution", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 914, name: "WITH_TESTS_SINGLE_BINARY", description: "Link GTest tests into a single binary. For faster overall build and less disk space, but slower individual test build", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 927, name: "WITH_SYSTEM_PYTHON_TESTS", description: "Enable tests validating some build-related scripts against the 'system' version of Python (buildbots currently can use significantly older versions of Python than Blender's)", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 945, name: "WITH_DOC_MANPAGE", description: "Create a manual page (Unix manpage)", default: OptionDefault::Off, advanced: false, guard: "UNIX AND NOT APPLE" },
    BuildOption { line: 950, name: "WITH_RENDERDOC", description: "Use RenderDoc API to capture frames", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 952, name: "WITH_GPU_SHADER_ASSERT", description: "Globally enable in-shader asserts. (Requires a debug build or setting GPU_FORCE_ENABLE_SHADER_PRINTF to 1)", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 963, name: "WITH_GPU_SHADER_CPP_COMPILATION", description: "Compile shaders using C++. Allows testing shader compilation offline and enables C++ IDE support for shader code", default: OptionDefault::On, advanced: true, guard: "" },
    BuildOption { line: 972, name: "WITH_TRACY", description: "Enable profiling via the Tracy Frame Profiler. This option adds a `tracy_profiler` target for building the profiler GUI front-end. Requires internet access.", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 983, name: "WITH_OPENGL_BACKEND", description: "Enable OpenGL support as graphics backend", default: OptionDefault::On, advanced: true, guard: "NOT APPLE" },
    BuildOption { line: 991, name: "WITH_VULKAN_BACKEND", description: "Enable Vulkan as graphics backend", default: OptionDefault::On, advanced: true, guard: "NOT APPLE" },
    BuildOption { line: 994, name: "WITH_VULKAN_BACKEND", description: "Enable Vulkan as graphics backend (development option)", default: OptionDefault::Off, advanced: true, guard: "else of (NOT APPLE)" },
    BuildOption { line: 1011, name: "WITH_STRSIZE_DEBUG", description: "Ensure string operations on fixed size buffers (works well with \"WITH_COMPILER_ASAN\" & valgrind to detect incorrect buffer size arguments)", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 1020, name: "WITH_LINKER_LLD", description: "Use ld.lld linker which is usually faster than ld.bfd", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT APPLE && (CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang )" },
    BuildOption { line: 1022, name: "WITH_LINKER_MOLD", description: "Use ld.mold linker which is usually faster than ld.bfd & ld.lld", default: OptionDefault::On, advanced: true, guard: "UNIX AND NOT APPLE && (CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang )" },
    BuildOption { line: 1027, name: "WITH_COMPILER_ASAN", description: "Build and link against address sanitizer (only for Debug & RelWithDebInfo targets).", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 1032, name: "WITH_COMPILER_ASAN_EXTERN", description: "Build `extern` dependencies with address sanitizer when WITH_COMPILER_ASAN is on. Can cause linking issues due to too large binary size.", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 1050, name: "WITH_COMPILER_CODE_COVERAGE", description: "Build and link with code coverage support (only for Debug targets).", default: OptionDefault::Off, advanced: true, guard: "" },
    BuildOption { line: 1182, name: "WITH_COMPILER_SHORT_FILE_MACRO", description: "Make paths in macros like __FILE__ relative to top level source and build directories.", default: OptionDefault::On, advanced: true, guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang )" },
    BuildOption { line: 1191, name: "WITH_WINDOWS_FIND_MODULES", description: "Use find_package to locate libraries", default: OptionDefault::Off, advanced: true, guard: "WIN32" },
    BuildOption { line: 1215, name: "WITH_WINDOWS_BUNDLE_CRT", description: "Bundle the C runtime for install free distribution.", default: OptionDefault::On, advanced: true, guard: "WIN32" },
    BuildOption { line: 1223, name: "WITH_WINDOWS_EXTERNAL_MANIFEST", description: "Use external manifest files", default: OptionDefault::Off, advanced: true, guard: "WIN32" },
    BuildOption { line: 1226, name: "WITH_WINDOWS_SCCACHE", description: "Use sccache to speed up builds (Ninja builder only)", default: OptionDefault::Off, advanced: true, guard: "WIN32" },
    BuildOption { line: 1229, name: "WITH_WINDOWS_RELEASE_PDB", description: "Generate a pdb file for client side stacktraces for release builds", default: OptionDefault::On, advanced: true, guard: "WIN32" },
    BuildOption { line: 1235, name: "WITH_WINDOWS_RELEASE_STRIPPED_PDB", description: "Use a stripped PDB file for release builds", default: OptionDefault::On, advanced: true, guard: "WIN32" },
    BuildOption { line: 1241, name: "IDE_GROUP_SOURCES_IN_FOLDERS", description: "Organize the source files in filters matching the source directory.", default: OptionDefault::On, advanced: true, guard: "WIN32 OR XCODE" },
    BuildOption { line: 1247, name: "IDE_GROUP_PROJECTS_IN_FOLDERS", description: "Organize the projects according to source directory structure.", default: OptionDefault::On, advanced: true, guard: "WIN32 OR XCODE" },
    BuildOption { line: 1260, name: "WITH_COMPILER_CCACHE", description: "Use ccache to improve rebuild times (Works with Ninja, Makefiles and Xcode)", default: OptionDefault::Off, advanced: true, guard: "UNIX" },
    BuildOption { line: 1269, name: "WITH_NINJA_POOL_JOBS", description: "Enable Ninja pools of jobs, to try to ease building on machines with 16GB of RAM or less (if not yet defined, will try to set best values based on detected machine specifications).", default: OptionDefault::On, advanced: true, guard: "${CMAKE_GENERATOR} MATCHES Ninja" },
    BuildOption { line: 1329, name: "WITH_LEGACY_MACOS_X64_LINKER", description: "Use legacy macOS linker on x64 platform. Minutes slower, but emits fewer warnings.", default: OptionDefault::Off, advanced: true, guard: "APPLE" },
    BuildOption { line: 1339, name: "WITH_STRICT_BUILD_OPTIONS", description: "When requirements for a build option are not met, error instead of disabling the option.", default: OptionDefault::Off, advanced: false, guard: "" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheVar {
    pub line: u32,
    pub name: &'static str,
    /// Initial value as written (may reference other variables).
    pub value: &'static str,
    pub cache_type: &'static str,
    pub description: &'static str,
    pub force: bool,
    pub advanced: bool,
    pub guard: &'static str,
}

/// Every `set(... CACHE ...)` variable, in original order.
pub const CACHE_VARS: &[CacheVar] = &[
    CacheVar { line: 150, name: "EXECUTABLE_OUTPUT_PATH", value: "${CMAKE_BINARY_DIR}/bin", cache_type: "INTERNAL", description: "", force: true, advanced: false, guard: "" },
    CacheVar { line: 151, name: "LIBRARY_OUTPUT_PATH", value: "${CMAKE_BINARY_DIR}/lib", cache_type: "INTERNAL", description: "", force: true, advanced: false, guard: "" },
    CacheVar { line: 155, name: "TESTS_OUTPUT_DIR", value: "${EXECUTABLE_OUTPUT_PATH}/tests/$<CONFIG>/", cache_type: "INTERNAL", description: "", force: true, advanced: false, guard: "GENERATOR_IS_MULTI_CONFIG" },
    CacheVar { line: 157, name: "TESTS_OUTPUT_DIR", value: "${EXECUTABLE_OUTPUT_PATH}/tests/", cache_type: "INTERNAL", description: "", force: true, advanced: false, guard: "else of (GENERATOR_IS_MULTI_CONFIG)" },
    CacheVar { line: 178, name: "CMAKE_OPTIMIZE_DEPENDENCIES", value: "ON", cache_type: "INTERNAL", description: "", force: false, advanced: false, guard: "" },
    CacheVar { line: 234, name: "BUILDINFO_OVERRIDE_DATE", value: "", cache_type: "STRING", description: "Use instead of the current date for reproducible builds (empty string disables this option)", force: false, advanced: true, guard: "" },
    CacheVar { line: 237, name: "BUILDINFO_OVERRIDE_TIME", value: "", cache_type: "STRING", description: "Use instead of the current time for reproducible builds (empty string disables this option)", force: false, advanced: true, guard: "" },
    CacheVar { line: 240, name: "CPACK_OVERRIDE_PACKAGENAME", value: "", cache_type: "STRING", description: "Use instead of the standard packagename (empty string disables this option)", force: false, advanced: true, guard: "" },
    CacheVar { line: 371, name: "WITH_GHOST_WAYLAND_APP_ID", value: "", cache_type: "STRING", description: "The application ID used for Blender (the default is used when empty). This can be used to differentiate Blender instances by version or branch for example.", force: false, advanced: true, guard: "UNIX AND NOT (APPLE OR HAIKU) && WITH_GHOST_WAYLAND" },
    CacheVar { line: 593, name: "PYTHON_NUMPY_PATH", value: "", cache_type: "PATH", description: "Path to python site-packages or dist-packages containing 'numpy' module", force: false, advanced: true, guard: "(WITH_PYTHON_INSTALL OR WITH_PYTHON_NUMPY) [elseif after: WIN32 OR APPLE]" },
    CacheVar { line: 597, name: "PYTHON_NUMPY_INCLUDE_DIRS", value: "", cache_type: "PATH", description: "Path to the include directory of the NumPy module", force: false, advanced: true, guard: "(WITH_PYTHON_INSTALL OR WITH_PYTHON_NUMPY) [elseif after: WIN32 OR APPLE]" },
    CacheVar { line: 608, name: "PYTHON_REQUESTS_PATH", value: "", cache_type: "PATH", description: "Path to python site-packages or dist-packages containing 'requests' module", force: false, advanced: true, guard: "WITH_PYTHON_INSTALL && UNIX AND NOT APPLE" },
    CacheVar { line: 615, name: "PYTHON_ZSTANDARD_PATH", value: "", cache_type: "PATH", description: "Path to python site-packages or dist-packages containing 'zstandard' module", force: false, advanced: true, guard: "WITH_PYTHON_INSTALL" },
    CacheVar { line: 659, name: "CYCLES_TEST_DEVICES", value: "CPU", cache_type: "STRING", description: "Run regression tests on the specified device types (CPU CUDA OPTIX HIP HIP-RT METAL METAL-RT ONEAPI ONEAPI-RT)", force: false, advanced: true, guard: "" },
    CacheVar { line: 681, name: "CYCLES_CUDA_BINARIES_ARCH", value: "sm_50 sm_52 sm_60 sm_70 sm_75 sm_86 sm_120 compute_75", cache_type: "STRING", description: "CUDA architectures to build binaries for", force: false, advanced: true, guard: "NOT APPLE" },
    CacheVar { line: 694, name: "OPTIX_ROOT_DIR", value: "", cache_type: "PATH", description: "Path to the OptiX SDK root directory, for building Cycles OptiX kernels.", force: false, advanced: true, guard: "NOT APPLE" },
    CacheVar { line: 697, name: "CYCLES_RUNTIME_OPTIX_ROOT_DIR", value: "", cache_type: "PATH", description: "Path to the OptiX SDK root directory. When set, this path will be used at runtime to compile OptiX kernels.", force: false, advanced: true, guard: "NOT APPLE" },
    CacheVar { line: 717, name: "CYCLES_HIP_BINARIES_ARCH", value: "gfx1010 gfx1011 gfx1012 gfx1030 gfx1031 gfx1032 gfx1034 gfx1035 gfx1036 gfx1100 gfx1101 gfx1102 gfx1103 gfx1150 gfx1151 gfx1152 gfx1153 gfx1200 gfx1201", cache_type: "STRING", description: "AMD HIP architectures to build binaries for", force: false, advanced: true, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    CacheVar { line: 756, name: "CYCLES_ONEAPI_INTEL_BINARIES_ARCH", value: "dg2 mtl arl-h bmg lnl ptl", cache_type: "STRING", description: "oneAPI Intel GPU architectures to build binaries for", force: false, advanced: true, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    CacheVar { line: 759, name: "CYCLES_ONEAPI_SYCL_TARGETS", value: "spir64 spir64_gen", cache_type: "STRING", description: "oneAPI targets to build AOT binaries for", force: false, advanced: true, guard: "NOT APPLE AND NOT (WIN32 AND CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 ) AND NOT (UNIX AND CMAKE_SYSTEM_PROCESSOR STREQUAL aarch64 )" },
    CacheVar { line: 922, name: "TEST_PYTHON_EXE", value: "", cache_type: "PATH", description: "Python executable to run unit tests", force: false, advanced: true, guard: "" },
    CacheVar { line: 939, name: "TEST_SYSTEM_PYTHON_EXE", value: "", cache_type: "PATH", description: "Python executable used to run 'system python' tests", force: false, advanced: true, guard: "" },
    CacheVar { line: 1081, name: "COMPILER_CODE_COVERAGE_CFLAGS", value: "${_code_coverage_defaults}", cache_type: "STRING", description: "C flags for code coverage", force: false, advanced: true, guard: "WITH_COMPILER_CODE_COVERAGE && WITH_COMPILER_CODE_COVERAGE" },
    CacheVar { line: 1086, name: "COMPILER_CODE_COVERAGE_CXXFLAGS", value: "${_code_coverage_defaults}", cache_type: "STRING", description: "C++ flags for code coverage", force: false, advanced: true, guard: "WITH_COMPILER_CODE_COVERAGE && WITH_COMPILER_CODE_COVERAGE" },
    CacheVar { line: 1093, name: "COMPILER_CODE_COVERAGE_DATA_DIR", value: "${_code_coverage_dir_default}", cache_type: "STRING", description: "Directory for code coverage data", force: false, advanced: true, guard: "WITH_COMPILER_CODE_COVERAGE && WITH_COMPILER_CODE_COVERAGE && CMAKE_C_COMPILER_ID MATCHES Clang" },
    CacheVar { line: 1141, name: "COMPILER_ASAN_CFLAGS", value: "${_asan_defaults}", cache_type: "STRING", description: "C flags for address sanitizer", force: false, advanced: true, guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN" },
    CacheVar { line: 1143, name: "COMPILER_ASAN_CXXFLAGS", value: "${_asan_defaults}", cache_type: "STRING", description: "C++ flags for address sanitizer", force: false, advanced: true, guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN" },
    CacheVar { line: 1278, name: "POSTINSTALL_SCRIPT", value: "", cache_type: "FILEPATH", description: "Run given CMake script after installation process", force: false, advanced: true, guard: "" },
    CacheVar { line: 1281, name: "POSTCONFIGURE_SCRIPT", value: "", cache_type: "FILEPATH", description: "Run given CMake script as the last step of CMake configuration", force: false, advanced: true, guard: "" },
    CacheVar { line: 1294, name: "CMAKE_INSTALL_PREFIX", value: "${EXECUTABLE_OUTPUT_PATH}/\\${BUILD_TYPE}", cache_type: "PATH", description: "default install path", force: true, advanced: false, guard: "CMAKE_INSTALL_PREFIX_INITIALIZED_TO_DEFAULT && WIN32" },
    CacheVar { line: 1299, name: "CMAKE_INSTALL_PREFIX", value: "${EXECUTABLE_OUTPUT_PATH}/\\${BUILD_TYPE}", cache_type: "PATH", description: "default install path", force: true, advanced: false, guard: "CMAKE_INSTALL_PREFIX_INITIALIZED_TO_DEFAULT && (APPLE) [elseif after: WIN32]" },
    CacheVar { line: 1305, name: "CMAKE_INSTALL_PREFIX", value: "${EXECUTABLE_OUTPUT_PATH}", cache_type: "PATH", description: "default install path", force: true, advanced: false, guard: "CMAKE_INSTALL_PREFIX_INITIALIZED_TO_DEFAULT && else of ((APPLE) [elseif after: WIN32]) && WITH_INSTALL_PORTABLE" },
    CacheVar { line: 1758, name: "NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS", value: "0", cache_type: "STRING", description: "Define the maximum number of concurrent regular compilation jobs, for ninja build system. Keep at '0' to automatically compute optimal values for each build.", force: true, advanced: true, guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NOT NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS" },
    CacheVar { line: 1767, name: "NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS", value: "0", cache_type: "STRING", description: "Define the maximum number of concurrent memory-heavy compilation jobs, for ninja build system. Keep at '0' to automatically compute optimal values for each build.", force: true, advanced: true, guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NOT NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS" },
    CacheVar { line: 1776, name: "NINJA_MAX_NUM_PARALLEL_LINK_JOBS", value: "0", cache_type: "STRING", description: "Define the maximum number of concurrent link jobs, for ninja build system. Keep at '0' to automatically compute optimal values for each build.", force: true, advanced: true, guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NOT NINJA_MAX_NUM_PARALLEL_LINK_JOBS" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlainSet {
    pub line: u32,
    pub name: &'static str,
    /// Value tokens joined by spaces (empty string for `set(X "")` / `set(X)`).
    pub value: &'static str,
    pub guard: &'static str,
}

/// Every non-cache `set(...)`, in original order: forced option values for
/// platforms where the option is not declared, flag-list initialisation,
/// include/library variables for Bullet/GFlags/GLog/Audaspace, MSVC warning
/// list, ASAN/coverage flag assembly, Ninja pool bookkeeping, and so on.
pub const PLAIN_SETS: &[PlainSet] = &[
    PlainSet { line: 32, name: "FIRST_RUN", value: "TRUE", guard: "NOT EXECUTABLE_OUTPUT_PATH" },
    PlainSet { line: 34, name: "FIRST_RUN", value: "FALSE", guard: "else of (NOT EXECUTABLE_OUTPUT_PATH)" },
    PlainSet { line: 41, name: "CMAKE_BUILD_TYPE_INIT", value: "Release", guard: "NOT DEFINED CMAKE_BUILD_TYPE_INIT" },
    PlainSet { line: 49, name: "CMAKE_INSTALL_MESSAGE", value: "LAZY", guard: "NOT DEFINED CMAKE_INSTALL_MESSAGE" },
    PlainSet { line: 258, name: "WITH_UNITY_BUILD", value: "OFF", guard: "else of (NOT ${CMAKE_VERSION} VERSION_EQUAL 3.28.2)" },
    PlainSet { line: 275, name: "WITH_COMPILER_PRECOMPILED_HEADERS", value: "OFF", guard: "COMMAND target_precompile_headers && WITH_CLANG_TIDY AND ((CMAKE_C_COMPILER_ID STREQUAL GNU ) OR APPLE) && WITH_COMPILER_PRECOMPILED_HEADERS" },
    PlainSet { line: 280, name: "CMAKE_DISABLE_PRECOMPILE_HEADERS", value: "ON", guard: "COMMAND target_precompile_headers && NOT WITH_COMPILER_PRECOMPILED_HEADERS" },
    PlainSet { line: 381, name: "WITH_GHOST_CSD", value: "OFF", guard: "NOT DEFINED WITH_GHOST_CSD" },
    PlainSet { line: 416, name: "WITH_SYSTEM_FREETYPE", value: "OFF", guard: "else of (UNIX AND NOT APPLE)" },
    PlainSet { line: 430, name: "WITH_CPU_CHECK", value: "OFF", guard: "else of ((NOT WITH_PYTHON_MODULE) AND ( (WIN32 AND (CMAKE_SYSTEM_PROCESSOR STREQUAL AMD64 )) OR (WIN32 AND (CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64 )) OR ((UNIX AND NOT APPLE) AND (CMAKE_SYSTEM_PROCESSOR STREQUAL x86_64 ))))" },
    PlainSet { line: 487, name: "WITH_COREAUDIO", value: "OFF", guard: "else of (APPLE)" },
    PlainSet { line: 490, name: "_option_default", value: "ON", guard: "NOT WIN32" },
    PlainSet { line: 492, name: "_option_default", value: "OFF", guard: "NOT WIN32 && APPLE" },
    PlainSet { line: 498, name: "WITH_JACK", value: "OFF", guard: "else of (NOT WIN32)" },
    PlainSet { line: 506, name: "WITH_PULSEAUDIO", value: "OFF", guard: "else of (UNIX AND NOT APPLE)" },
    PlainSet { line: 507, name: "WITH_PIPEWIRE", value: "OFF", guard: "else of (UNIX AND NOT APPLE)" },
    PlainSet { line: 512, name: "WITH_WASAPI", value: "OFF", guard: "else of (WIN32)" },
    PlainSet { line: 562, name: "WITH_INPUT_IME", value: "OFF", guard: "else of (WIN32 OR APPLE OR ((UNIX AND (NOT HAIKU)) AND WITH_GHOST_WAYLAND))" },
    PlainSet { line: 575, name: "WITH_INSTALL_PORTABLE", value: "ON", guard: "else of (UNIX AND (NOT APPLE OR WITH_PYTHON_MODULE))" },
    PlainSet { line: 822, name: "WITH_EXPERIMENTAL_FEATURES", value: "ON", guard: "${BLENDER_VERSION_CYCLE} STREQUAL alpha AND WITH_EXPERIMENTAL_FEATURES" },
    PlainSet { line: 824, name: "WITH_EXPERIMENTAL_FEATURES", value: "OFF", guard: "else of (${BLENDER_VERSION_CYCLE} STREQUAL alpha AND WITH_EXPERIMENTAL_FEATURES)" },
    PlainSet { line: 866, name: "_option_default", value: "OFF", guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    PlainSet { line: 868, name: "_option_default", value: "ON", guard: "UNIX AND NOT (APPLE OR HAIKU) && WITH_GHOST_WAYLAND" },
    PlainSet { line: 885, name: "WITH_UI_TESTS_HEADLESS", value: "OFF", guard: "else of (UNIX AND NOT (APPLE OR HAIKU))" },
    PlainSet { line: 887, name: "WITH_LINUX_OFFICIAL_RELEASE_TESTS", value: "OFF", guard: "else of (UNIX AND NOT (APPLE OR HAIKU))" },
    PlainSet { line: 986, name: "WITH_OPENGL_BACKEND", value: "OFF", guard: "else of (NOT APPLE)" },
    PlainSet { line: 1001, name: "WITH_METAL_BACKEND", value: "ON", guard: "APPLE" },
    PlainSet { line: 1003, name: "WITH_METAL_BACKEND", value: "OFF", guard: "else of (APPLE)" },
    PlainSet { line: 1008, name: "CPACK_INSTALL_PREFIX", value: "${CMAKE_GENERIC_PROGRAM_FILES}/", guard: "WIN32" },
    PlainSet { line: 1058, name: "_code_coverage_defaults", value: "--coverage", guard: "WITH_COMPILER_CODE_COVERAGE && CMAKE_C_COMPILER_ID STREQUAL GNU" },
    PlainSet { line: 1068, name: "WITH_COMPILER_CODE_COVERAGE", value: "OFF", guard: "WITH_COMPILER_CODE_COVERAGE && (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU] && NOT LLVM_COV OR NOT LLVM_PROFDATA" },
    PlainSet { line: 1070, name: "_code_coverage_defaults", value: "-fprofile-instr-generate -fcoverage-mapping", guard: "WITH_COMPILER_CODE_COVERAGE && (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU] && else of (NOT LLVM_COV OR NOT LLVM_PROFDATA)" },
    PlainSet { line: 1076, name: "WITH_COMPILER_CODE_COVERAGE", value: "OFF", guard: "WITH_COMPILER_CODE_COVERAGE && else of ((CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU])" },
    PlainSet { line: 1092, name: "_code_coverage_dir_default", value: "${CMAKE_BINARY_DIR}/coverage", guard: "WITH_COMPILER_CODE_COVERAGE && WITH_COMPILER_CODE_COVERAGE && CMAKE_C_COMPILER_ID MATCHES Clang" },
    PlainSet { line: 1105, name: "_asan_defaults", value: "-fsanitize=address -fsanitize=bool -fsanitize=bounds -fsanitize=enum -fsanitize=float-cast-overflow -fsanitize=float-divide-by-zero -fsanitize=nonnull-attribute -fsanitize=returns-nonnull-attribute -fsanitize=signed-integer-overflow -fsanitize=undefined -fsanitize=vla-bound -fno-sanitize=alignment", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN" },
    PlainSet { line: 1125, name: "_asan_defaults", value: "${_asan_defaults}", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && MSVC" },
    PlainSet { line: 1131, name: "_asan_defaults", value: "${_asan_defaults}", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && (APPLE) [elseif after: MSVC] && CMAKE_BUILD_TYPE STREQUAL Debug OR GENERATOR_IS_MULTI_CONFIG" },
    PlainSet { line: 1206, name: "WINDOWS_PYTHON_DEBUG", value: "OFF", guard: "WIN32 && WINDOWS_PYTHON_DEBUG" },
    PlainSet { line: 1221, name: "WITH_WINDOWS_BUNDLE_CRT", value: "OFF", guard: "WIN32 && WITH_WINDOWS_BUNDLE_CRT AND CMAKE_VERSION VERSION_LESS 4.2.0 AND MSVC_VERSION GREATER_EQUAL 1950" },
    PlainSet { line: 1396, name: "WITH_CYCLES_OSL", value: "OFF", guard: "NOT WITH_CYCLES" },
    PlainSet { line: 1403, name: "CMAKE_SKIP_BUILD_RPATH", value: "TRUE", guard: "WITH_INSTALL_PORTABLE && UNIX AND (NOT APPLE OR WITH_PYTHON_MODULE)" },
    PlainSet { line: 1437, name: "AUDASPACE_C_INCLUDE_DIRS", value: "${CMAKE_SOURCE_DIR}/extern/audaspace/include ${CMAKE_BINARY_DIR}/extern/audaspace", guard: "WITH_AUDASPACE && NOT WITH_SYSTEM_AUDASPACE" },
    PlainSet { line: 1441, name: "AUDASPACE_PY_INCLUDE_DIRS", value: "${CMAKE_SOURCE_DIR}/extern/audaspace/bindings", guard: "WITH_AUDASPACE && NOT WITH_SYSTEM_AUDASPACE" },
    PlainSet { line: 1456, name: "WITH_CUDA_DYNLOAD", value: "ON", guard: "WITH_CYCLES AND WITH_CYCLES_DEVICE_CUDA AND NOT WITH_CUDA_DYNLOAD && NOT CUDA_FOUND" },
    PlainSet { line: 1462, name: "WITH_HIP_DYNLOAD", value: "ON", guard: "WITH_CYCLES_DEVICE_HIP" },
    PlainSet { line: 1492, name: "WITH_BINRELOC", value: "OFF", guard: "" },
    PlainSet { line: 1495, name: "EXETYPE", value: "", guard: "" },
    PlainSet { line: 1499, name: "WITH_SDL", value: "OFF", guard: "" },
    PlainSet { line: 1501, name: "WITH_SDL", value: "ON", guard: "WITH_SDL_AUDIO OR WITH_GHOST_SDL OR WITH_CYCLES_STANDALONE_GUI" },
    PlainSet { line: 1505, name: "PLATFORM_CFLAGS", value: "", guard: "" },
    PlainSet { line: 1508, name: "C_WARNINGS", value: "", guard: "" },
    PlainSet { line: 1509, name: "CXX_WARNINGS", value: "", guard: "" },
    PlainSet { line: 1515, name: "C_REMOVE_STRICT_FLAGS", value: "", guard: "" },
    PlainSet { line: 1516, name: "CXX_REMOVE_STRICT_FLAGS", value: "", guard: "" },
    PlainSet { line: 1517, name: "C_AND_CXX_REMOVE_STRICT_FLAGS", value: "", guard: "" },
    PlainSet { line: 1520, name: "PLATFORM_LINKLIBS", value: "", guard: "" },
    PlainSet { line: 1525, name: "PLATFORM_LINKFLAGS", value: "", guard: "" },
    PlainSet { line: 1526, name: "PLATFORM_LINKFLAGS_DEBUG", value: "", guard: "" },
    PlainSet { line: 1527, name: "PLATFORM_LINKFLAGS_RELEASE", value: "", guard: "" },
    PlainSet { line: 1528, name: "PLATFORM_LINKFLAGS_EXECUTABLE", value: "", guard: "" },
    PlainSet { line: 1556, name: "COMPILER_ASAN_LINKER_FLAGS", value: "/FUNCTIONPADMIN:6", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && MSVC" },
    PlainSet { line: 1561, name: "_is_CONFIG_DEBUG", value: "$<OR:$<CONFIG:Debug>,$<CONFIG:RelWithDebInfo>>", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    PlainSet { line: 1586, name: "PLATFORM_LINKLIBS", value: "${PLATFORM_LINKLIBS};${COMPILER_ASAN_LIBRARY}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && (COMPILER_ASAN_LIBRARY) [elseif after: APPLE AND COMPILER_ASAN_LIBRARY]" },
    PlainSet { line: 1587, name: "PLATFORM_LINKFLAGS", value: "${COMPILER_ASAN_LIBRARY}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && (COMPILER_ASAN_LIBRARY) [elseif after: APPLE AND COMPILER_ASAN_LIBRARY]" },
    PlainSet { line: 1588, name: "PLATFORM_LINKFLAGS_DEBUG", value: "${COMPILER_ASAN_LIBRARY}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && (COMPILER_ASAN_LIBRARY) [elseif after: APPLE AND COMPILER_ASAN_LIBRARY]" },
    PlainSet { line: 1590, name: "PLATFORM_LINKFLAGS", value: "${PLATFORM_LINKFLAGS} ${COMPILER_ASAN_LINKER_FLAGS}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && (COMPILER_ASAN_LIBRARY) [elseif after: APPLE AND COMPILER_ASAN_LIBRARY] && DEFINED COMPILER_ASAN_LINKER_FLAGS" },
    PlainSet { line: 1591, name: "PLATFORM_LINKFLAGS_DEBUG", value: "${PLATFORM_LINKFLAGS_DEBUG} ${COMPILER_ASAN_LINKER_FLAGS}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && (COMPILER_ASAN_LIBRARY) [elseif after: APPLE AND COMPILER_ASAN_LIBRARY] && DEFINED COMPILER_ASAN_LINKER_FLAGS" },
    PlainSet { line: 1620, name: "COMPILER_SIMD_FLAGS", value: "", guard: "WITH_COMPILER_SIMD" },
    PlainSet { line: 1643, name: "OPENJPEG_DEFINES", value: "-DOPJ_STATIC", guard: "WITH_IMAGE_OPENJPEG && WIN32" },
    PlainSet { line: 1645, name: "OPENJPEG_DEFINES", value: "", guard: "WITH_IMAGE_OPENJPEG && else of (WIN32)" },
    PlainSet { line: 1688, name: "BULLET_INCLUDE_DIRS", value: "${CMAKE_SOURCE_DIR}/extern/bullet2/src", guard: "WITH_BULLET && else of (WITH_SYSTEM_BULLET)" },
    PlainSet { line: 1689, name: "BULLET_LIBRARIES", value: "extern_bullet", guard: "WITH_BULLET && else of (WITH_SYSTEM_BULLET)" },
    PlainSet { line: 1711, name: "GFLAGS_DEFINES", value: "", guard: "WITH_LIBMV OR WITH_GTESTS && WITH_SYSTEM_GFLAGS" },
    PlainSet { line: 1713, name: "GFLAGS_DEFINES", value: "-DGFLAGS_DLL_DEFINE_FLAG= -DGFLAGS_DLL_DECLARE_FLAG= -DGFLAGS_DLL_DECL=", guard: "WITH_LIBMV OR WITH_GTESTS && else of (WITH_SYSTEM_GFLAGS)" },
    PlainSet { line: 1718, name: "GFLAGS_NAMESPACE", value: "gflags", guard: "WITH_LIBMV OR WITH_GTESTS && else of (WITH_SYSTEM_GFLAGS)" },
    PlainSet { line: 1719, name: "GFLAGS_LIBRARIES", value: "extern_gflags", guard: "WITH_LIBMV OR WITH_GTESTS && else of (WITH_SYSTEM_GFLAGS)" },
    PlainSet { line: 1720, name: "GFLAGS_INCLUDE_DIRS", value: "${PROJECT_SOURCE_DIR}/extern/gflags/src", guard: "WITH_LIBMV OR WITH_GTESTS && else of (WITH_SYSTEM_GFLAGS)" },
    PlainSet { line: 1729, name: "GLOG_DEFINES", value: "", guard: "WITH_LIBMV OR WITH_GTESTS && WITH_SYSTEM_GLOG" },
    PlainSet { line: 1731, name: "GLOG_DEFINES", value: "-DGOOGLE_GLOG_DLL_DECL=", guard: "WITH_LIBMV OR WITH_GTESTS && else of (WITH_SYSTEM_GLOG)" },
    PlainSet { line: 1734, name: "GLOG_LIBRARIES", value: "extern_glog", guard: "WITH_LIBMV OR WITH_GTESTS && else of (WITH_SYSTEM_GLOG)" },
    PlainSet { line: 1736, name: "GLOG_INCLUDE_DIRS", value: "${CMAKE_SOURCE_DIR}/extern/glog/src/windows", guard: "WITH_LIBMV OR WITH_GTESTS && else of (WITH_SYSTEM_GLOG) && WIN32" },
    PlainSet { line: 1738, name: "GLOG_INCLUDE_DIRS", value: "${CMAKE_SOURCE_DIR}/extern/glog/include", guard: "WITH_LIBMV OR WITH_GTESTS && else of (WITH_SYSTEM_GLOG) && else of (WIN32)" },
    PlainSet { line: 1791, name: "_link_jobs", value: "0", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    PlainSet { line: 1793, name: "_link_jobs", value: "${NINJA_MAX_NUM_PARALLEL_LINK_JOBS}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NINJA_MAX_NUM_PARALLEL_LINK_JOBS" },
    PlainSet { line: 1803, name: "_link_mem", value: "10000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1" },
    PlainSet { line: 1805, name: "_link_mem", value: "30000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1 && WITH_COMPILER_ASAN" },
    PlainSet { line: 1807, name: "_link_mem", value: "20000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1 && (${CMAKE_BUILD_TYPE} STREQUAL Debug) [elseif after: WITH_COMPILER_ASAN]" },
    PlainSet { line: 1813, name: "_link_jobs_max", value: "2", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1 && ${_NUM_CORES} GREATER 7" },
    PlainSet { line: 1815, name: "_link_jobs_max", value: "1", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1 && else of (${_NUM_CORES} GREATER 7)" },
    PlainSet { line: 1820, name: "_link_jobs", value: "${_link_jobs_max}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1 && ${_link_jobs} GREATER ${_link_jobs_max}" },
    PlainSet { line: 1822, name: "_link_jobs", value: "1", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1 && (${_link_jobs} LESS 1) [elseif after: ${_link_jobs} GREATER ${_link_jobs_max}]" },
    PlainSet { line: 1836, name: "CMAKE_JOB_POOL_LINK", value: "link_job_pool", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    PlainSet { line: 1838, name: "_compile_heavy_jobs", value: "0", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    PlainSet { line: 1840, name: "_compile_heavy_jobs", value: "${NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS" },
    PlainSet { line: 1852, name: "_compile_heavy_mem", value: "2000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1" },
    PlainSet { line: 1855, name: "_compile_heavy_mem", value: "6000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1 && WITH_COMPILER_ASAN && CMAKE_VERSION VERSION_GREATER_EQUAL 4.2.0" },
    PlainSet { line: 1857, name: "_compile_heavy_mem", value: "15000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1 && WITH_COMPILER_ASAN && else of (CMAKE_VERSION VERSION_GREATER_EQUAL 4.2.0)" },
    PlainSet { line: 1860, name: "_compile_heavy_mem", value: "2000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1 && (${CMAKE_BUILD_TYPE} STREQUAL Debug) [elseif after: WITH_COMPILER_ASAN]" },
    PlainSet { line: 1873, name: "_compile_heavy_jobs_max", value: "${_NUM_CORES}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1 && else of (${_NUM_CORES} GREATER 3)" },
    PlainSet { line: 1876, name: "_compile_heavy_jobs", value: "${_compile_heavy_jobs_max}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1 && ${_compile_heavy_jobs} GREATER ${_compile_heavy_jobs_max}" },
    PlainSet { line: 1878, name: "_compile_heavy_jobs", value: "1", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1 && (${_compile_heavy_jobs} LESS 1) [elseif after: ${_compile_heavy_jobs} GREATER ${_compile_heavy_jobs_max}]" },
    PlainSet { line: 1894, name: "_compile_jobs", value: "0", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    PlainSet { line: 1896, name: "_compile_jobs", value: "${NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS" },
    PlainSet { line: 1918, name: "_compile_mem", value: "500", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1" },
    PlainSet { line: 1921, name: "_compile_mem", value: "1000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1 && WITH_COMPILER_ASAN && CMAKE_VERSION VERSION_GREATER_EQUAL 4.2.0" },
    PlainSet { line: 1923, name: "_compile_mem", value: "4000", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1 && WITH_COMPILER_ASAN && else of (CMAKE_VERSION VERSION_GREATER_EQUAL 4.2.0)" },
    PlainSet { line: 1926, name: "_compile_mem", value: "500", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1 && (${CMAKE_BUILD_TYPE} STREQUAL Debug) [elseif after: WITH_COMPILER_ASAN]" },
    PlainSet { line: 1936, name: "_compile_jobs_max", value: "${_NUM_CORES}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1 && else of (${_NUM_CORES} GREATER 3)" },
    PlainSet { line: 1939, name: "_compile_jobs", value: "${_compile_jobs_max}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1 && ${_compile_jobs} GREATER ${_compile_jobs_max}" },
    PlainSet { line: 1941, name: "_compile_jobs", value: "1", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1 && (${_compile_jobs} LESS 1) [elseif after: ${_compile_jobs} GREATER ${_compile_jobs_max}]" },
    PlainSet { line: 1955, name: "CMAKE_JOB_POOL_COMPILE", value: "compile_job_pool", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    PlainSet { line: 2154, name: "_Wall_flag", value: "/W3", guard: "(CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU] && MSVC_CLANG" },
    PlainSet { line: 2156, name: "_Wall_flag", value: "-Wall", guard: "(CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU] && else of (MSVC_CLANG)" },
    PlainSet { line: 2285, name: "_WARNINGS", value: "/W3 /w34062 /w34100 /w34115 /w34189 /w35038 /wd4018 /wd4146 /wd4065 /wd4127 /wd4181 /wd4200 /wd4244 /wd4267 /wd4305 /wd4800 /wd4828 /wd4996 /wd4661 /we4013 /we4133 /we4431 /we4033", guard: "(CMAKE_C_COMPILER_ID STREQUAL MSVC) [elseif after: (CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]]" },
    PlainSet { line: 2316, name: "C_WARNINGS", value: "${_WARNINGS}", guard: "(CMAKE_C_COMPILER_ID STREQUAL MSVC) [elseif after: (CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]]" },
    PlainSet { line: 2317, name: "CXX_WARNINGS", value: "${_WARNINGS}", guard: "(CMAKE_C_COMPILER_ID STREQUAL MSVC) [elseif after: (CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]]" },
    PlainSet { line: 2324, name: "CMAKE_XCODE_ATTRIBUTE_GCC_WARN_64_TO_32_BIT_CONVERSION", value: "NO", guard: "XCODE" },
    PlainSet { line: 2345, name: "_numpy_include", value: "_core/include", guard: "WITH_PYTHON && ((WITH_PYTHON_INSTALL AND WITH_PYTHON_INSTALL_NUMPY) OR WITH_PYTHON_NUMPY) [elseif after: WIN32] && ( ${PYTHON_NUMPY_PATH} STREQUAL  ) OR (${PYTHON_NUMPY_PATH} MATCHES NOTFOUND)" },
    PlainSet { line: 2365, name: "CMAKE_CXX_STANDARD", value: "20", guard: "" },
    PlainSet { line: 2367, name: "CMAKE_CXX_STANDARD_REQUIRED", value: "ON", guard: "" },
    PlainSet { line: 2369, name: "CMAKE_CXX_EXTENSIONS", value: "OFF", guard: "" },
    PlainSet { line: 2383, name: "_is_new_c", value: "TRUE", guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    PlainSet { line: 2385, name: "_is_new_c", value: "FALSE", guard: "WITH_COMPILER_SHORT_FILE_MACRO && DEFINED CACHE{C_MACRO_PREFIX_MAP}" },
    PlainSet { line: 2387, name: "_is_new_cxx", value: "TRUE", guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    PlainSet { line: 2389, name: "_is_new_cxx", value: "FALSE", guard: "WITH_COMPILER_SHORT_FILE_MACRO && DEFINED CACHE{CXX_MACRO_PREFIX_MAP}" },
    PlainSet { line: 2393, name: "C_PREFIX_MAP_FLAGS", value: "", guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    PlainSet { line: 2394, name: "CXX_PREFIX_MAP_FLAGS", value: "", guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    PlainSet { line: 2414, name: "WITH_COMPILER_SHORT_FILE_MACRO", value: "OFF", guard: "WITH_COMPILER_SHORT_FILE_MACRO && C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP && APPLE && XCODE AND ${XCODE_VERSION} VERSION_LESS 12.0" },
    PlainSet { line: 2421, name: "PLATFORM_CFLAGS_FMACRO_PREFIX_MAP", value: "-fmacro-prefix-map=\"${_src_dir}\"=\"\" -fmacro-prefix-map=\"${_bin_dir}\"=\"\"", guard: "WITH_COMPILER_SHORT_FILE_MACRO && C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP && WITH_COMPILER_SHORT_FILE_MACRO" },
    PlainSet { line: 2435, name: "WITH_COMPILER_SHORT_FILE_MACRO", value: "OFF", guard: "WITH_COMPILER_SHORT_FILE_MACRO && else of (C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP)" },
    PlainSet { line: 2445, name: "CMAKE_C_FLAGS", value: "${C_WARNINGS} ${CMAKE_C_FLAGS} ${PLATFORM_CFLAGS}", guard: "" },
    PlainSet { line: 2446, name: "CMAKE_CXX_FLAGS", value: "${CXX_WARNINGS} ${CMAKE_CXX_FLAGS} ${PLATFORM_CFLAGS}", guard: "" },
    PlainSet { line: 2556, name: "_config_msg", value: "Blender Configuration =====================", guard: "FIRST_RUN" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleKind {
    /// `set_and_warn_dependency(first, second, OFF)`: second needs first.
    Dependency,
    /// `set_and_warn_incompatible(first, second, OFF)`: not both on.
    Incompatible,
    /// `set_and_warn_library_found(name, found_var, feature)`: feature is
    /// disabled when the library was not found. Here `first` is the library
    /// display name, `second` the found-variable, `forced` the feature.
    LibraryFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptionRule {
    pub line: u32,
    pub kind: RuleKind,
    pub first: &'static str,
    pub second: &'static str,
    pub forced: &'static str,
    pub guard: &'static str,
}

/// All dependency / incompatibility / library-found rules, in original order.
pub const OPTION_RULES: &[OptionRule] = &[
    OptionRule { line: 404, kind: RuleKind::Dependency, first: "WITH_AUDASPACE", second: "WITH_SYSTEM_AUDASPACE", forced: "OFF", guard: "" },
    OptionRule { line: 405, kind: RuleKind::Dependency, first: "WITH_AUDASPACE", second: "WITH_RUBBERBAND", forced: "OFF", guard: "" },
    OptionRule { line: 406, kind: RuleKind::Incompatible, first: "WITH_SYSTEM_AUDASPACE", second: "WITH_RUBBERBAND", forced: "OFF", guard: "" },
    OptionRule { line: 1042, kind: RuleKind::Incompatible, first: "WITH_COMPILER_ASAN", second: "WITH_TBB_MALLOC_PROXY", forced: "OFF", guard: "DEFINED WITH_TBB_MALLOC_PROXY" },
    OptionRule { line: 1045, kind: RuleKind::Incompatible, first: "WITH_COMPILER_ASAN", second: "WITH_MEM_JEMALLOC", forced: "OFF", guard: "DEFINED WITH_MEM_JEMALLOC" },
    OptionRule { line: 1047, kind: RuleKind::Incompatible, first: "WITH_COMPILER_ASAN", second: "WITH_MEM_VALGRIND", forced: "OFF", guard: "" },
    OptionRule { line: 1048, kind: RuleKind::Incompatible, first: "WITH_COMPILER_ASAN_EXTERN", second: "WITH_MEM_VALGRIND", forced: "OFF", guard: "" },
    OptionRule { line: 1354, kind: RuleKind::Dependency, first: "WITH_COMPILER_SIMD", second: "WITH_CPU_CHECK", forced: "OFF", guard: "" },
    OptionRule { line: 1356, kind: RuleKind::Dependency, first: "WITH_AUDASPACE", second: "WITH_OPENAL", forced: "OFF", guard: "" },
    OptionRule { line: 1357, kind: RuleKind::Dependency, first: "WITH_AUDASPACE", second: "WITH_COREAUDIO", forced: "OFF", guard: "" },
    OptionRule { line: 1358, kind: RuleKind::Dependency, first: "WITH_AUDASPACE", second: "WITH_JACK", forced: "OFF", guard: "" },
    OptionRule { line: 1359, kind: RuleKind::Dependency, first: "WITH_AUDASPACE", second: "WITH_PULSEAUDIO", forced: "OFF", guard: "" },
    OptionRule { line: 1360, kind: RuleKind::Dependency, first: "WITH_AUDASPACE", second: "WITH_SDL_AUDIO", forced: "OFF", guard: "" },
    OptionRule { line: 1361, kind: RuleKind::Dependency, first: "WITH_AUDASPACE", second: "WITH_WASAPI", forced: "OFF", guard: "" },
    OptionRule { line: 1368, kind: RuleKind::Dependency, first: "WITH_PYTHON", second: "WITH_CYCLES", forced: "OFF", guard: "" },
    OptionRule { line: 1369, kind: RuleKind::Dependency, first: "WITH_PYTHON", second: "WITH_DRACO", forced: "OFF", guard: "" },
    OptionRule { line: 1370, kind: RuleKind::Dependency, first: "WITH_PYTHON", second: "WITH_MESHOPTIMIZER", forced: "OFF", guard: "" },
    OptionRule { line: 1371, kind: RuleKind::Dependency, first: "WITH_PYTHON", second: "WITH_KTX", forced: "OFF", guard: "" },
    OptionRule { line: 1372, kind: RuleKind::Dependency, first: "WITH_PYTHON", second: "WITH_MOD_FLUID", forced: "OFF", guard: "" },
    OptionRule { line: 1375, kind: RuleKind::Dependency, first: "WITH_PUGIXML", second: "WITH_CYCLES_OSL", forced: "OFF", guard: "WITH_CYCLES" },
    OptionRule { line: 1376, kind: RuleKind::Dependency, first: "WITH_PUGIXML", second: "WITH_CYCLES_STANDALONE", forced: "OFF", guard: "WITH_CYCLES" },
    OptionRule { line: 1377, kind: RuleKind::Dependency, first: "WITH_CYCLES_OSL", second: "WITH_CYCLES_TEST_OSL", forced: "OFF", guard: "WITH_CYCLES" },
    OptionRule { line: 1380, kind: RuleKind::Dependency, first: "WITH_TBB", second: "WITH_CYCLES", forced: "OFF", guard: "" },
    OptionRule { line: 1381, kind: RuleKind::Dependency, first: "WITH_TBB", second: "WITH_USD", forced: "OFF", guard: "" },
    OptionRule { line: 1382, kind: RuleKind::Dependency, first: "WITH_TBB", second: "WITH_OPENVDB", forced: "OFF", guard: "" },
    OptionRule { line: 1383, kind: RuleKind::Dependency, first: "WITH_TBB", second: "WITH_MOD_FLUID", forced: "OFF", guard: "" },
    OptionRule { line: 1386, kind: RuleKind::Dependency, first: "WITH_OPENVDB", second: "WITH_NANOVDB", forced: "OFF", guard: "" },
    OptionRule { line: 1389, kind: RuleKind::Dependency, first: "WITH_USD", second: "WITH_HYDRA", forced: "OFF", guard: "" },
    OptionRule { line: 1392, kind: RuleKind::Dependency, first: "WITH_FFTW3", second: "WITH_MOD_OCEANSIM", forced: "OFF", guard: "" },
    OptionRule { line: 1393, kind: RuleKind::Dependency, first: "WITH_FFTW3", second: "WITH_RUBBERBAND", forced: "OFF", guard: "" },
    OptionRule { line: 1408, kind: RuleKind::Incompatible, first: "WITH_HEADLESS", second: "WITH_GHOST_WAYLAND", forced: "OFF", guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    OptionRule { line: 1409, kind: RuleKind::Incompatible, first: "WITH_HEADLESS", second: "WITH_GHOST_X11", forced: "OFF", guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    OptionRule { line: 1412, kind: RuleKind::Dependency, first: "WITH_GHOST_WAYLAND", second: "WITH_GHOST_DBUS", forced: "OFF", guard: "UNIX AND NOT (APPLE OR HAIKU) && DEFINED WITH_GHOST_DBUS" },
    OptionRule { line: 1413, kind: RuleKind::Incompatible, first: "WITH_HEADLESS", second: "WITH_GHOST_DBUS", forced: "OFF", guard: "UNIX AND NOT (APPLE OR HAIKU) && DEFINED WITH_GHOST_DBUS" },
    OptionRule { line: 1416, kind: RuleKind::Incompatible, first: "WITH_HEADLESS", second: "WITH_GHOST_SDL", forced: "OFF", guard: "" },
    OptionRule { line: 1419, kind: RuleKind::Incompatible, first: "WITH_HEADLESS", second: "WITH_INPUT_IME", forced: "OFF", guard: "WITH_INPUT_IME" },
    OptionRule { line: 1420, kind: RuleKind::Incompatible, first: "WITH_GHOST_SDL", second: "WITH_INPUT_IME", forced: "OFF", guard: "WITH_INPUT_IME" },
    OptionRule { line: 1423, kind: RuleKind::Incompatible, first: "WITH_HEADLESS", second: "WITH_XR_OPENXR", forced: "OFF", guard: "" },
    OptionRule { line: 1424, kind: RuleKind::Incompatible, first: "WITH_GHOST_SDL", second: "WITH_XR_OPENXR", forced: "OFF", guard: "" },
    OptionRule { line: 1427, kind: RuleKind::Dependency, first: "WITH_GHOST_WAYLAND", second: "WITH_UI_TESTS_HEADLESS", forced: "OFF", guard: "WITH_UI_TESTS_HEADLESS" },
    OptionRule { line: 1432, kind: RuleKind::LibraryFound, first: "Git", second: "GIT_FOUND", forced: "WITH_BUILDINFO", guard: "WITH_BUILDINFO" },
    OptionRule { line: 1686, kind: RuleKind::LibraryFound, first: "Bullet", second: "BULLET_FOUND", forced: "WITH_BULLET", guard: "WITH_BULLET && WITH_SYSTEM_BULLET" },
    OptionRule { line: 1698, kind: RuleKind::Incompatible, first: "WITH_PYTHON_MODULE", second: "WITH_GTESTS", forced: "OFF", guard: "" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedPath {
    pub line: u32,
    pub path: &'static str,
    pub guard: &'static str,
}

/// `add_subdirectory(...)` calls in order. Note `tests` is unconditional and
/// `source/creator` comes after it, both outside the Blender/Cycles branch.
pub const SUBDIRECTORIES: &[GuardedPath] = &[
    GuardedPath { line: 2499, path: "intern", guard: "WITH_BLENDER" },
    GuardedPath { line: 2500, path: "extern", guard: "WITH_BLENDER" },
    GuardedPath { line: 2504, path: "source", guard: "WITH_BLENDER" },
    GuardedPath { line: 2506, path: "intern/guardedalloc", guard: "(WITH_CYCLES_STANDALONE OR WITH_CYCLES_HYDRA_RENDER_DELEGATE) [elseif after: WITH_BLENDER]" },
    GuardedPath { line: 2507, path: "intern/libc_compat", guard: "(WITH_CYCLES_STANDALONE OR WITH_CYCLES_HYDRA_RENDER_DELEGATE) [elseif after: WITH_BLENDER]" },
    GuardedPath { line: 2508, path: "intern/sky", guard: "(WITH_CYCLES_STANDALONE OR WITH_CYCLES_HYDRA_RENDER_DELEGATE) [elseif after: WITH_BLENDER]" },
    GuardedPath { line: 2510, path: "intern/cycles", guard: "(WITH_CYCLES_STANDALONE OR WITH_CYCLES_HYDRA_RENDER_DELEGATE) [elseif after: WITH_BLENDER]" },
    GuardedPath { line: 2512, path: "extern/cuew", guard: "(WITH_CYCLES_STANDALONE OR WITH_CYCLES_HYDRA_RENDER_DELEGATE) [elseif after: WITH_BLENDER] && WITH_CUDA_DYNLOAD" },
    GuardedPath { line: 2515, path: "extern/hipew", guard: "(WITH_CYCLES_STANDALONE OR WITH_CYCLES_HYDRA_RENDER_DELEGATE) [elseif after: WITH_BLENDER] && WITH_HIP_DYNLOAD" },
    GuardedPath { line: 2523, path: "tests", guard: "" },
    GuardedPath { line: 2530, path: "source/creator", guard: "WITH_BLENDER" },
];

/// `include(...)` calls in order; the last is the user post-configure script.
pub const INCLUDES: &[GuardedPath] = &[
    GuardedPath { line: 79, path: "build_files/cmake/macros.cmake", guard: "" },
    GuardedPath { line: 144, path: "build_files/cmake/have_features.cmake", guard: "" },
    GuardedPath { line: 1327, path: "build_files/cmake/platform/platform_apple_xcode.cmake", guard: "APPLE" },
    GuardedPath { line: 1606, path: "build_files/cmake/platform/platform_unix.cmake", guard: "UNIX AND NOT APPLE" },
    GuardedPath { line: 1608, path: "build_files/cmake/platform/platform_win32.cmake", guard: "(WIN32) [elseif after: UNIX AND NOT APPLE]" },
    GuardedPath { line: 1610, path: "build_files/cmake/platform/platform_apple.cmake", guard: "(APPLE) [elseif after: (WIN32) [elseif after: UNIX AND NOT APPLE]]" },
    GuardedPath { line: 1665, path: "build_files/cmake/compiler_ccache_max_size_check.cmake", guard: "WITH_COMPILER_CCACHE" },
    GuardedPath { line: 1746, path: "build_files/cmake/platform/dependency_targets.cmake", guard: "" },
    GuardedPath { line: 2493, path: "build_files/cmake/testing.cmake", guard: "" },
    GuardedPath { line: 2542, path: "build_files/cmake/packaging.cmake", guard: "" },
    GuardedPath { line: 2548, path: "build_files/cmake/generate_datamodels.cmake", guard: "" },
    GuardedPath { line: 2723, path: "${POSTCONFIGURE_SCRIPT}", guard: "POSTCONFIGURE_SCRIPT" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    C,
    Cxx,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagBlock {
    pub line: u32,
    pub lang: Lang,
    /// List variable the checked flags are appended to.
    pub list_var: &'static str,
    /// (check-variable name, flag) pairs; a flag is only kept when the
    /// compiler accepts it (probed by the macros in macros.cmake).
    pub pairs: &'static [(&'static str, &'static str)],
    pub guard: &'static str,
}

/// All `add_check_c/cxx_compiler_flags(...)` blocks: GNU, then Clang
/// (incl. AppleClang/clang-cl), then Intel, then the short-file-macro
/// prefix-map probes. MSVC uses a plain warning list instead (below).
pub const FLAG_BLOCKS: &[FlagBlock] = &[
    FlagBlock { line: 1970, lang: Lang::C, list_var: "C_WARNINGS", pairs: &[("C_WARN_ALL", "-Wall"), ("C_WARN_ERROR_IMPLICIT_FUNCTION_DECLARATION", "-Werror=implicit-function-declaration"), ("C_WARN_STRICT_PROTOTYPES", "-Wstrict-prototypes"), ("C_WARN_ERROR_RETURN_TYPE", "-Werror=return-type"), ("C_WARN_ERROR_VLA", "-Werror=vla"), ("C_WARN_MISSING_PROTOTYPES", "-Wmissing-prototypes"), ("C_WARN_NO_CHAR_SUBSCRIPTS", "-Wno-char-subscripts"), ("C_WARN_NO_UNKNOWN_PRAGMAS", "-Wno-unknown-pragmas"), ("C_WARN_POINTER_ARITH", "-Wpointer-arith"), ("C_WARN_UNUSED_PARAMETER", "-Wunused-parameter"), ("C_WARN_WRITE_STRINGS", "-Wwrite-strings"), ("C_WARN_LOGICAL_OP", "-Wlogical-op"), ("C_WARN_UNDEF", "-Wundef"), ("C_WARN_INIT_SELF", "-Winit-self"), ("C_WARN_MISSING_INCLUDE_DIRS", "-Wmissing-include-dirs"), ("C_WARN_NO_DIV_BY_ZERO", "-Wno-div-by-zero"), ("C_WARN_TYPE_LIMITS", "-Wtype-limits"), ("C_WARN_FORMAT_SIGN", "-Wformat-signedness"), ("C_WARN_RESTRICT", "-Wrestrict"), ("C_WARN_NO_STRINGOP_OVERREAD", "-Wno-stringop-overread"), ("C_WARN_NO_STRINGOP_OVERFLOW", "-Wno-stringop-overflow"), ("C_WARN_NO_NULL", "-Wnonnull"), ("C_WARN_ABSOLUTE_VALUE", "-Wabsolute-value"), ("C_WARN_UNINITIALIZED", "-Wuninitialized"), ("C_WARN_REDUNDANT_DECLS", "-Wredundant-decls"), ("C_WARN_SHADOW", "-Wshadow"), ("C_WARN_IMPLICIT_FALLTHROUGH", "-Wimplicit-fallthrough=5")], guard: "CMAKE_C_COMPILER_ID STREQUAL GNU" },
    FlagBlock { line: 2019, lang: Lang::C, list_var: "C_WARNINGS", pairs: &[("C_WARN_NO_ERROR_UNUSED_BUT_SET_VARIABLE", "-Wno-error=unused-but-set-variable")], guard: "CMAKE_C_COMPILER_ID STREQUAL GNU && NOT APPLE" },
    FlagBlock { line: 2025, lang: Lang::Cxx, list_var: "CXX_WARNINGS", pairs: &[("CXX_WARN_UNINITIALIZED", "-Wuninitialized"), ("CXX_WARN_REDUNDANT_DECLS", "-Wredundant-decls"), ("CXX_WARN_ALL", "-Wall"), ("CXX_WARN_NO_INVALID_OFFSETOF", "-Wno-invalid-offsetof"), ("CXX_WARN_NO_SIGN_COMPARE", "-Wno-sign-compare"), ("CXX_WARN_LOGICAL_OP", "-Wlogical-op"), ("CXX_WARN_INIT_SELF", "-Winit-self"), ("CXX_WARN_MISSING_INCLUDE_DIRS", "-Wmissing-include-dirs"), ("CXX_WARN_NO_DIV_BY_ZERO", "-Wno-div-by-zero"), ("CXX_WARN_TYPE_LIMITS", "-Wtype-limits"), ("CXX_WARN_ERROR_RETURN_TYPE", "-Werror=return-type"), ("CXX_WARN_NO_CHAR_SUBSCRIPTS", "-Wno-char-subscripts"), ("CXX_WARN_NO_UNKNOWN_PRAGMAS", "-Wno-unknown-pragmas"), ("CXX_WARN_POINTER_ARITH", "-Wpointer-arith"), ("CXX_WARN_UNUSED_PARAMETER", "-Wunused-parameter"), ("CXX_WARN_WRITE_STRINGS", "-Wwrite-strings"), ("CXX_WARN_UNDEF", "-Wundef"), ("CXX_WARN_COMMA_SUBSCRIPT", "-Wcomma-subscript"), ("CXX_WARN_FORMAT_SIGN", "-Wformat-signedness"), ("CXX_WARN_RESTRICT", "-Wrestrict"), ("CXX_WARN_NO_SUGGEST_OVERRIDE", "-Wno-suggest-override"), ("CXX_WARN_UNINITIALIZED", "-Wuninitialized"), ("CXX_WARN_NO_STRINGOP_OVERREAD", "-Wno-stringop-overread"), ("CXX_WARN_NO_STRINGOP_OVERFLOW", "-Wno-stringop-overflow"), ("CXX_WARN_IMPLICIT_FALLTHROUGH", "-Wimplicit-fallthrough=5")], guard: "CMAKE_C_COMPILER_ID STREQUAL GNU" },
    FlagBlock { line: 2074, lang: Lang::Cxx, list_var: "CXX_WARNINGS", pairs: &[("CXX_WARN_NO_PSABI", "-Wno-psabi")], guard: "CMAKE_C_COMPILER_ID STREQUAL GNU && ${CMAKE_SYSTEM_PROCESSOR} STREQUAL aarch64" },
    FlagBlock { line: 2082, lang: Lang::Cxx, list_var: "CXX_WARNINGS", pairs: &[("CXX_WARN_UNDEF", "-Wundef"), ("CXX_WARN_MISSING_DECLARATIONS", "-Wmissing-declarations")], guard: "CMAKE_C_COMPILER_ID STREQUAL GNU && NOT APPLE" },
    FlagBlock { line: 2101, lang: Lang::C, list_var: "C_AND_CXX_REMOVE_STRICT_FLAGS", pairs: &[("C_AND_CXX_WARN_NO_DEPRECATED_DECLARATIONS", "-Wno-deprecated-declarations"), ("C_AND_CXX_WARN_NO_UNUSED_PARAMETER", "-Wno-unused-parameter"), ("C_AND_CXX_WARN_NO_UNUSED_FUNCTION", "-Wno-unused-function"), ("C_AND_CXX_WARN_NO_TYPE_LIMITS", "-Wno-type-limits"), ("C_AND_CXX_WARN_NO_INT_IN_BOOL_CONTEXT", "-Wno-int-in-bool-context"), ("C_AND_CXX_WARN_NO_FORMAT", "-Wno-format"), ("C_AND_CXX_WARN_NO_SWITCH", "-Wno-switch"), ("C_AND_CXX_WARN_NO_UNUSED_VARIABLE", "-Wno-unused-variable"), ("C_AND_CXX_WARN_NO_UNUSED_BUT_SET_VARIABLE", "-Wno-unused-but-set-variable"), ("C_AND_CXX_WARN_NO_UNINITIALIZED", "-Wno-uninitialized"), ("C_AND_CXX_WARN_NO_IMPLICIT_FALLTHROUGH", "-Wno-implicit-fallthrough")], guard: "CMAKE_C_COMPILER_ID STREQUAL GNU" },
    FlagBlock { line: 2118, lang: Lang::Cxx, list_var: "CXX_REMOVE_STRICT_FLAGS", pairs: &[("CXX_WARN_NO_CLASS_MEMACCESS", "-Wno-class-memaccess"), ("CXX_WARN_NO_COMMENT", "-Wno-comment"), ("CXX_WARN_NO_UNUSED_TYPEDEFS", "-Wno-unused-local-typedefs"), ("CXX_WARN_NO_REORDER", "-Wno-reorder")], guard: "CMAKE_C_COMPILER_ID STREQUAL GNU" },
    FlagBlock { line: 2129, lang: Lang::C, list_var: "C_AND_CXX_REMOVE_STRICT_FLAGS", pairs: &[("C_AND_CXX_WARN_NO_ERROR_UNUSED_BUT_SET_VARIABLE", "-Wno-error=unused-but-set-variable")], guard: "CMAKE_C_COMPILER_ID STREQUAL GNU && NOT APPLE" },
    FlagBlock { line: 2159, lang: Lang::C, list_var: "C_WARNINGS", pairs: &[("C_WARN_ALL", "${_Wall_flag}"), ("C_WARN_ERROR_IMPLICIT_FUNCTION_DECLARATION", "-Werror=implicit-function-declaration"), ("C_WARN_ERROR_RETURN_TYPE", "-Werror=return-type"), ("C_WARN_NO_AUTOLOGICAL_COMPARE", "-Wno-tautological-compare"), ("C_WARN_NO_UNKNOWN_PRAGMAS", "-Wno-unknown-pragmas"), ("C_WARN_NO_CHAR_SUBSCRIPTS", "-Wno-char-subscripts"), ("C_WARN_STRICT_PROTOTYPES", "-Wstrict-prototypes"), ("C_WARN_MISSING_PROTOTYPES", "-Wmissing-prototypes"), ("C_WARN_UNUSED_PARAMETER", "-Wunused-parameter"), ("C_WARN_UNDEF", "-Wundef"), ("C_WARN_UNDEF_PREFIX", "-Wundef-prefix"), ("C_WARN_ERROR_UNGUARDED_AVAILABILITY_NEW", "-Werror=unguarded-availability-new")], guard: "(CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    FlagBlock { line: 2178, lang: Lang::Cxx, list_var: "CXX_WARNINGS", pairs: &[("CXX_WARN_ALL", "${_Wall_flag}"), ("CXX_WARN_NO_AUTOLOGICAL_COMPARE", "-Wno-tautological-compare"), ("CXX_WARN_NO_UNKNOWN_PRAGMAS", "-Wno-unknown-pragmas"), ("CXX_WARN_NO_CHAR_SUBSCRIPTS", "-Wno-char-subscripts"), ("CXX_WARN_NO_OVERLOADED_VIRTUAL", "-Wno-overloaded-virtual"), ("CXX_WARN_NO_SIGN_COMPARE", "-Wno-sign-compare"), ("CXX_WARN_NO_INVALID_OFFSETOF", "-Wno-invalid-offsetof"), ("CXX_WARN_NO_SUGGEST_OVERRIDE", "-Wno-suggest-override"), ("CXX_WARN_UNDEF", "-Wundef"), ("CXX_WARN_UNDEF_PREFIX", "-Wundef-prefix"), ("CXX_WARN_UNUSED_PARAMETER", "-Wunused-parameter"), ("CXX_WARN_MISMATCHED_TAGS", "-Wmismatched-tags"), ("CXX_WARN_ERROR_UNGUARDED_AVAILABILITY_NEW", "-Werror=unguarded-availability-new")], guard: "(CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    FlagBlock { line: 2214, lang: Lang::C, list_var: "C_AND_CXX_REMOVE_STRICT_FLAGS", pairs: &[("C_AND_CXX_WARN_NO_UNUSED_PARAMETER", "-Wno-unused-parameter"), ("C_AND_CXX_WARN_NO_UNUSED_VARIABLE", "-Wno-unused-variable"), ("C_AND_CXX_WARN_NO_UNUSED_MACROS", "-Wno-unused-macros"), ("C_AND_CXX_WARN_NO_MISLEADING_INDENTATION", "-Wno-misleading-indentation"), ("C_AND_CXX_WARN_NO_MISSING_VARIABLE_DECLARATIONS", "-Wno-missing-variable-declarations"), ("C_AND_CXX_WARN_NO_INCOMPAT_PTR_DISCARD_QUAL", "-Wno-incompatible-pointer-types-discards-qualifiers"), ("C_AND_CXX_WARN_NO_UNUSED_FUNCTION", "-Wno-unused-function"), ("C_AND_CXX_WARN_NO_INT_TO_VOID_POINTER_CAST", "-Wno-int-to-void-pointer-cast"), ("C_AND_CXX_WARN_NO_MISSING_PROTOTYPES", "-Wno-missing-prototypes"), ("C_AND_CXX_WARN_NO_DUPLICATE_ENUM", "-Wno-duplicate-enum"), ("C_AND_CXX_WARN_NO_UNDEF", "-Wno-undef"), ("C_AND_CXX_WARN_NO_MISSING_NORETURN", "-Wno-missing-noreturn"), ("C_AND_CXX_WARN_NO_UNUSED_BUT_SET_VARIABLE", "-Wno-unused-but-set-variable"), ("C_AND_CXX_WARN_NO_DEPRECATED_DECLARATIONS", "-Wno-deprecated-declarations"), ("C_AND_CXX_WARN_NO_STRICT_PROTOTYPES", "-Wno-strict-prototypes"), ("C_AND_CXX_WARN_NO_BITWISE_INSTEAD_OF_LOGICAL", "-Wno-bitwise-instead-of-logical"), ("C_AND_CXX_WARN_NO_IMPLICIT_CONST_INT_FLOAT_CONVERSION", "-Wno-implicit-const-int-float-conversion"), ("C_AND_CXX_WARN_NO_SINGLE_BIT_BITFIELD_CONSTANT_CONVERSION", "-Wno-single-bit-bitfield-constant-conversion")], guard: "(CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    FlagBlock { line: 2238, lang: Lang::Cxx, list_var: "CXX_REMOVE_STRICT_FLAGS", pairs: &[("CXX_WARN_NO_NONTRIVIAL_MEMCALL", "-Wno-nontrivial-memcall"), ("CXX_WARN_NO_UNUSED_PARAMETER", "-Wno-unused-parameter"), ("CXX_WARN_NO_UNUSED_PRIVATE_FIELD", "-Wno-unused-private-field"), ("CXX_WARN_NO_CXX11_NARROWING", "-Wno-c++11-narrowing"), ("CXX_WARN_NO_NON_VIRTUAL_DTOR", "-Wno-non-virtual-dtor"), ("CXX_WARN_NO_UNUSED_MACROS", "-Wno-unused-macros"), ("CXX_WARN_NO_UNUSED_VARIABLE", "-Wno-unused-variable"), ("CXX_WARN_NO_REORDER", "-Wno-reorder"), ("CXX_WARN_NO_COMMENT", "-Wno-comment"), ("CXX_WARN_NO_UNUSED_TYPEDEFS", "-Wno-unused-local-typedefs"), ("CXX_WARN_NO_UNDEFINED_VAR_TEMPLATE", "-Wno-undefined-var-template"), ("CXX_WARN_NO_INSTANTIATION_AFTER_SPECIALIZATION", "-Wno-instantiation-after-specialization"), ("CXX_WARN_NO_MISLEADING_INDENTATION", "-Wno-misleading-indentation"), ("CXX_WARN_NO_BITWISE_INSTEAD_OF_LOGICAL", "-Wno-bitwise-instead-of-logical"), ("CXX_WARN_NO_IMPLICIT_CONST_INT_FLOAT_CONVERSION", "-Wno-implicit-const-int-float-conversion"), ("CXX_WARN_NO_UNDEF", "-Wno-undef"), ("CXX_WARN_NO_UNDEF_PREFIX", "-Wno-undef-prefix"), ("CXX_WARN_NO_INCONSISTENT_MISSING_OVERRIDE", "-Wno-inconsistent-missing-override")], guard: "(CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    FlagBlock { line: 2264, lang: Lang::C, list_var: "C_WARNINGS", pairs: &[("C_WARN_ALL", "-Wall"), ("C_WARN_POINTER_ARITH", "-Wpointer-arith"), ("C_WARN_NO_UNKNOWN_PRAGMAS", "-Wno-unknown-pragmas")], guard: "(CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]" },
    FlagBlock { line: 2272, lang: Lang::Cxx, list_var: "CXX_WARNINGS", pairs: &[("CXX_WARN_ALL", "-Wall"), ("CXX_WARN_NO_INVALID_OFFSETOF", "-Wno-invalid-offsetof"), ("CXX_WARN_NO_SIGN_COMPARE", "-Wno-sign-compare")], guard: "(CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]" },
    FlagBlock { line: 2395, lang: Lang::C, list_var: "C_PREFIX_MAP_FLAGS", pairs: &[("C_MACRO_PREFIX_MAP", "-fmacro-prefix-map=foo=bar")], guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    FlagBlock { line: 2399, lang: Lang::Cxx, list_var: "CXX_PREFIX_MAP_FLAGS", pairs: &[("CXX_MACRO_PREFIX_MAP", "-fmacro-prefix-map=foo=bar")], guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
];

/// MSVC warning flags (shared by C and C++), in original order.
pub const MSVC_WARNINGS: &[&str] = &[
    "/W3",
    "/w34062",
    "/w34100",
    "/w34115",
    "/w34189",
    "/w35038",
    "/wd4018",
    "/wd4146",
    "/wd4065",
    "/wd4127",
    "/wd4181",
    "/wd4200",
    "/wd4244",
    "/wd4267",
    "/wd4305",
    "/wd4800",
    "/wd4828",
    "/wd4996",
    "/wd4661",
    "/we4013",
    "/we4133",
    "/we4431",
    "/we4033",
];

/// Extra warning-disabling string appended for the Intel compiler (C and C++).
pub const INTEL_DISABLED_WARNINGS: &str =
    " -wd188,186,144,913,556,858,597,177,1292,167,279,592,94,2722,3199";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoKind {
    Text,
    Option,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfoEntry {
    pub line: u32,
    pub kind: InfoKind,
    pub name: &'static str,
    pub guard: &'static str,
}

/// The first-run configuration report sequence (`info_cfg_text` headings and
/// `info_cfg_option` rows), in original order with their guards.
pub const INFO_REPORT: &[InfoEntry] = &[
    InfoEntry { line: 2582, kind: InfoKind::Text, name: "Build Options:", guard: "FIRST_RUN" },
    InfoEntry { line: 2583, kind: InfoKind::Option, name: "WITH_ALEMBIC", guard: "FIRST_RUN" },
    InfoEntry { line: 2584, kind: InfoKind::Option, name: "WITH_BULLET", guard: "FIRST_RUN" },
    InfoEntry { line: 2585, kind: InfoKind::Option, name: "WITH_CLANG", guard: "FIRST_RUN" },
    InfoEntry { line: 2586, kind: InfoKind::Option, name: "WITH_CYCLES", guard: "FIRST_RUN" },
    InfoEntry { line: 2587, kind: InfoKind::Option, name: "WITH_FFTW3", guard: "FIRST_RUN" },
    InfoEntry { line: 2588, kind: InfoKind::Option, name: "WITH_FREESTYLE", guard: "FIRST_RUN" },
    InfoEntry { line: 2589, kind: InfoKind::Option, name: "WITH_GMP", guard: "FIRST_RUN" },
    InfoEntry { line: 2590, kind: InfoKind::Option, name: "WITH_HARU", guard: "FIRST_RUN" },
    InfoEntry { line: 2591, kind: InfoKind::Option, name: "WITH_IK_ITASC", guard: "FIRST_RUN" },
    InfoEntry { line: 2592, kind: InfoKind::Option, name: "WITH_IK_SOLVER", guard: "FIRST_RUN" },
    InfoEntry { line: 2593, kind: InfoKind::Option, name: "WITH_INPUT_NDOF", guard: "FIRST_RUN" },
    InfoEntry { line: 2594, kind: InfoKind::Option, name: "WITH_INPUT_IME", guard: "FIRST_RUN" },
    InfoEntry { line: 2595, kind: InfoKind::Option, name: "WITH_INTERNATIONAL", guard: "FIRST_RUN" },
    InfoEntry { line: 2596, kind: InfoKind::Option, name: "WITH_JOLT", guard: "FIRST_RUN" },
    InfoEntry { line: 2597, kind: InfoKind::Option, name: "WITH_MANIFOLD", guard: "FIRST_RUN" },
    InfoEntry { line: 2598, kind: InfoKind::Option, name: "WITH_MATERIALX", guard: "FIRST_RUN" },
    InfoEntry { line: 2599, kind: InfoKind::Option, name: "WITH_OPENIMAGEDENOISE", guard: "FIRST_RUN" },
    InfoEntry { line: 2600, kind: InfoKind::Option, name: "WITH_OPENSUBDIV", guard: "FIRST_RUN" },
    InfoEntry { line: 2601, kind: InfoKind::Option, name: "WITH_OPENTIMELINEIO", guard: "FIRST_RUN" },
    InfoEntry { line: 2602, kind: InfoKind::Option, name: "WITH_OPENVDB", guard: "FIRST_RUN" },
    InfoEntry { line: 2603, kind: InfoKind::Option, name: "WITH_POTRACE", guard: "FIRST_RUN" },
    InfoEntry { line: 2604, kind: InfoKind::Option, name: "WITH_PUGIXML", guard: "FIRST_RUN" },
    InfoEntry { line: 2605, kind: InfoKind::Option, name: "WITH_QUADRIFLOW", guard: "FIRST_RUN" },
    InfoEntry { line: 2606, kind: InfoKind::Option, name: "WITH_TBB", guard: "FIRST_RUN" },
    InfoEntry { line: 2607, kind: InfoKind::Option, name: "WITH_USD", guard: "FIRST_RUN" },
    InfoEntry { line: 2608, kind: InfoKind::Option, name: "WITH_XR_OPENXR", guard: "FIRST_RUN" },
    InfoEntry { line: 2610, kind: InfoKind::Text, name: "Compiler Options:", guard: "FIRST_RUN" },
    InfoEntry { line: 2611, kind: InfoKind::Option, name: "WITH_BUILDINFO", guard: "FIRST_RUN" },
    InfoEntry { line: 2612, kind: InfoKind::Option, name: "WITH_OPTIMIZED_BUILD_TOOLS", guard: "FIRST_RUN" },
    InfoEntry { line: 2614, kind: InfoKind::Text, name: "System Options:", guard: "FIRST_RUN" },
    InfoEntry { line: 2615, kind: InfoKind::Option, name: "WITH_INSTALL_PORTABLE", guard: "FIRST_RUN" },
    InfoEntry { line: 2616, kind: InfoKind::Option, name: "WITH_MEM_JEMALLOC", guard: "FIRST_RUN" },
    InfoEntry { line: 2617, kind: InfoKind::Option, name: "WITH_TBB_MALLOC_PROXY", guard: "FIRST_RUN" },
    InfoEntry { line: 2618, kind: InfoKind::Option, name: "WITH_MEM_VALGRIND", guard: "FIRST_RUN" },
    InfoEntry { line: 2620, kind: InfoKind::Text, name: "GHOST Options:", guard: "FIRST_RUN" },
    InfoEntry { line: 2621, kind: InfoKind::Option, name: "WITH_GHOST_DEBUG", guard: "FIRST_RUN" },
    InfoEntry { line: 2622, kind: InfoKind::Option, name: "WITH_GHOST_SDL", guard: "FIRST_RUN" },
    InfoEntry { line: 2624, kind: InfoKind::Option, name: "WITH_GHOST_X11", guard: "FIRST_RUN && UNIX AND NOT APPLE" },
    InfoEntry { line: 2625, kind: InfoKind::Option, name: "WITH_GHOST_WAYLAND", guard: "FIRST_RUN && UNIX AND NOT APPLE" },
    InfoEntry { line: 2627, kind: InfoKind::Option, name: "WITH_GHOST_XDND", guard: "FIRST_RUN && UNIX AND NOT APPLE && WITH_GHOST_X11" },
    InfoEntry { line: 2628, kind: InfoKind::Option, name: "WITH_X11_XFIXES", guard: "FIRST_RUN && UNIX AND NOT APPLE && WITH_GHOST_X11" },
    InfoEntry { line: 2629, kind: InfoKind::Option, name: "WITH_X11_XINPUT", guard: "FIRST_RUN && UNIX AND NOT APPLE && WITH_GHOST_X11" },
    InfoEntry { line: 2632, kind: InfoKind::Option, name: "WITH_GHOST_WAYLAND_DYNLOAD", guard: "FIRST_RUN && UNIX AND NOT APPLE && WITH_GHOST_WAYLAND" },
    InfoEntry { line: 2634, kind: InfoKind::Option, name: "WITH_GHOST_DBUS", guard: "FIRST_RUN && UNIX AND NOT APPLE" },
    InfoEntry { line: 2636, kind: InfoKind::Option, name: "WITH_GHOST_DBUS_DYNLOAD", guard: "FIRST_RUN && UNIX AND NOT APPLE && WITH_GHOST_DBUS" },
    InfoEntry { line: 2640, kind: InfoKind::Text, name: "Profiling Options:", guard: "FIRST_RUN" },
    InfoEntry { line: 2641, kind: InfoKind::Option, name: "WITH_TRACY", guard: "FIRST_RUN" },
    InfoEntry { line: 2643, kind: InfoKind::Text, name: "Image Formats:", guard: "FIRST_RUN" },
    InfoEntry { line: 2644, kind: InfoKind::Option, name: "WITH_IMAGE_CINEON", guard: "FIRST_RUN" },
    InfoEntry { line: 2645, kind: InfoKind::Option, name: "WITH_IMAGE_OPENJPEG", guard: "FIRST_RUN" },
    InfoEntry { line: 2647, kind: InfoKind::Text, name: "Audio:", guard: "FIRST_RUN" },
    InfoEntry { line: 2648, kind: InfoKind::Option, name: "WITH_AUDASPACE", guard: "FIRST_RUN" },
    InfoEntry { line: 2649, kind: InfoKind::Option, name: "WITH_RUBBERBAND", guard: "FIRST_RUN" },
    InfoEntry { line: 2650, kind: InfoKind::Option, name: "WITH_CODEC_FFMPEG", guard: "FIRST_RUN" },
    InfoEntry { line: 2651, kind: InfoKind::Option, name: "WITH_CODEC_SNDFILE", guard: "FIRST_RUN" },
    InfoEntry { line: 2652, kind: InfoKind::Option, name: "WITH_COREAUDIO", guard: "FIRST_RUN" },
    InfoEntry { line: 2653, kind: InfoKind::Option, name: "WITH_JACK", guard: "FIRST_RUN" },
    InfoEntry { line: 2654, kind: InfoKind::Option, name: "WITH_JACK_DYNLOAD", guard: "FIRST_RUN" },
    InfoEntry { line: 2655, kind: InfoKind::Option, name: "WITH_OPENAL", guard: "FIRST_RUN" },
    InfoEntry { line: 2656, kind: InfoKind::Option, name: "WITH_PULSEAUDIO", guard: "FIRST_RUN" },
    InfoEntry { line: 2657, kind: InfoKind::Option, name: "WITH_PULSEAUDIO_DYNLOAD", guard: "FIRST_RUN" },
    InfoEntry { line: 2658, kind: InfoKind::Option, name: "WITH_SDL_AUDIO", guard: "FIRST_RUN" },
    InfoEntry { line: 2659, kind: InfoKind::Option, name: "WITH_WASAPI", guard: "FIRST_RUN" },
    InfoEntry { line: 2662, kind: InfoKind::Text, name: "Python:", guard: "FIRST_RUN && WITH_PYTHON" },
    InfoEntry { line: 2663, kind: InfoKind::Option, name: "WITH_PYTHON_INSTALL", guard: "FIRST_RUN && WITH_PYTHON" },
    InfoEntry { line: 2665, kind: InfoKind::Option, name: "WITH_PYTHON_INSTALL_NUMPY", guard: "FIRST_RUN && WITH_PYTHON && WITH_PYTHON_INSTALL" },
    InfoEntry { line: 2666, kind: InfoKind::Option, name: "WITH_PYTHON_INSTALL_ZSTANDARD", guard: "FIRST_RUN && WITH_PYTHON && WITH_PYTHON_INSTALL" },
    InfoEntry { line: 2668, kind: InfoKind::Option, name: "WITH_PYTHON_MODULE", guard: "FIRST_RUN && WITH_PYTHON" },
    InfoEntry { line: 2669, kind: InfoKind::Option, name: "WITH_PYTHON_SAFETY", guard: "FIRST_RUN && WITH_PYTHON" },
    InfoEntry { line: 2672, kind: InfoKind::Text, name: "Modifiers:", guard: "FIRST_RUN" },
    InfoEntry { line: 2673, kind: InfoKind::Option, name: "WITH_MOD_FLUID", guard: "FIRST_RUN" },
    InfoEntry { line: 2674, kind: InfoKind::Option, name: "WITH_MOD_OCEANSIM", guard: "FIRST_RUN" },
    InfoEntry { line: 2675, kind: InfoKind::Option, name: "WITH_MOD_REMESH", guard: "FIRST_RUN" },
    InfoEntry { line: 2677, kind: InfoKind::Text, name: "Rendering:", guard: "FIRST_RUN" },
    InfoEntry { line: 2678, kind: InfoKind::Option, name: "WITH_HYDRA", guard: "FIRST_RUN" },
    InfoEntry { line: 2681, kind: InfoKind::Text, name: "Rendering (Cycles):", guard: "FIRST_RUN && WITH_CYCLES" },
    InfoEntry { line: 2682, kind: InfoKind::Option, name: "WITH_CYCLES_OSL", guard: "FIRST_RUN && WITH_CYCLES" },
    InfoEntry { line: 2683, kind: InfoKind::Option, name: "WITH_EMBREE", guard: "FIRST_RUN && WITH_CYCLES" },
    InfoEntry { line: 2684, kind: InfoKind::Option, name: "WITH_CYCLES_PATH_GUIDING", guard: "FIRST_RUN && WITH_CYCLES" },
    InfoEntry { line: 2686, kind: InfoKind::Option, name: "WITH_CYCLES_DEVICE_OPTIX", guard: "FIRST_RUN && WITH_CYCLES && NOT APPLE" },
    InfoEntry { line: 2687, kind: InfoKind::Option, name: "WITH_CYCLES_DEVICE_CUDA", guard: "FIRST_RUN && WITH_CYCLES && NOT APPLE" },
    InfoEntry { line: 2688, kind: InfoKind::Option, name: "WITH_CYCLES_CUDA_BINARIES", guard: "FIRST_RUN && WITH_CYCLES && NOT APPLE" },
    InfoEntry { line: 2689, kind: InfoKind::Option, name: "WITH_CYCLES_DEVICE_ONEAPI", guard: "FIRST_RUN && WITH_CYCLES && NOT APPLE" },
    InfoEntry { line: 2690, kind: InfoKind::Option, name: "WITH_CYCLES_ONEAPI_BINARIES", guard: "FIRST_RUN && WITH_CYCLES && NOT APPLE" },
    InfoEntry { line: 2691, kind: InfoKind::Option, name: "WITH_CYCLES_DEVICE_HIP", guard: "FIRST_RUN && WITH_CYCLES && NOT APPLE" },
    InfoEntry { line: 2692, kind: InfoKind::Option, name: "WITH_CYCLES_HIP_BINARIES", guard: "FIRST_RUN && WITH_CYCLES && NOT APPLE" },
    InfoEntry { line: 2693, kind: InfoKind::Option, name: "WITH_CYCLES_DEVICE_HIPRT", guard: "FIRST_RUN && WITH_CYCLES && NOT APPLE" },
    InfoEntry { line: 2697, kind: InfoKind::Text, name: "Tests:", guard: "FIRST_RUN" },
    InfoEntry { line: 2698, kind: InfoKind::Option, name: "WITH_GTESTS", guard: "FIRST_RUN" },
    InfoEntry { line: 2699, kind: InfoKind::Option, name: "CYCLES_TEST_DEVICES", guard: "FIRST_RUN" },
    InfoEntry { line: 2700, kind: InfoKind::Option, name: "WITH_CYCLES_TEST_OSL", guard: "FIRST_RUN" },
    InfoEntry { line: 2701, kind: InfoKind::Option, name: "WITH_GPU_RENDER_TESTS", guard: "FIRST_RUN" },
    InfoEntry { line: 2702, kind: InfoKind::Option, name: "WITH_GPU_BACKEND_TESTS", guard: "FIRST_RUN" },
    InfoEntry { line: 2703, kind: InfoKind::Option, name: "WITH_GPU_DRAW_TESTS", guard: "FIRST_RUN" },
    InfoEntry { line: 2704, kind: InfoKind::Option, name: "WITH_GPU_COMPOSITOR_TESTS", guard: "FIRST_RUN" },
    InfoEntry { line: 2705, kind: InfoKind::Option, name: "WITH_GPU_MESH_PAINT_TESTS", guard: "FIRST_RUN" },
    InfoEntry { line: 2706, kind: InfoKind::Option, name: "WITH_UI_TESTS", guard: "FIRST_RUN" },
    InfoEntry { line: 2707, kind: InfoKind::Option, name: "WITH_UI_TESTS_HEADLESS", guard: "FIRST_RUN" },
    InfoEntry { line: 2708, kind: InfoKind::Option, name: "WITH_UI_TESTS_VULKAN", guard: "FIRST_RUN" },
    InfoEntry { line: 2709, kind: InfoKind::Option, name: "WITH_GPU_RENDER_TESTS_VULKAN", guard: "FIRST_RUN" },
    InfoEntry { line: 2710, kind: InfoKind::Option, name: "WITH_LINUX_OFFICIAL_RELEASE_TESTS", guard: "FIRST_RUN" },
    InfoEntry { line: 2712, kind: InfoKind::Text, name: "", guard: "FIRST_RUN" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message {
    pub line: u32,
    /// FATAL_ERROR / WARNING / STATUS / DEBUG.
    pub kind: &'static str,
    pub text: &'static str,
    pub guard: &'static str,
}

/// Every `message(...)` call, in original order.
pub const MESSAGES: &[Message] = &[
    Message { line: 13, kind: "FATAL_ERROR", text: "CMake generation for blender is not allowed within the source directory! Remove \"${CMAKE_SOURCE_DIR}/CMakeCache.txt\" then try again from another directory, e.g.:  rm -rf CMakeCache.txt CMakeFiles cd .. mkdir cmake-make cd cmake-make cmake ../blender  Alternately define WITH_IN_SOURCE_BUILD to force this option (not recommended!)", guard: "${CMAKE_SOURCE_DIR} STREQUAL ${CMAKE_BINARY_DIR} && NOT DEFINED WITH_IN_SOURCE_BUILD" },
    Message { line: 90, kind: "FATAL_ERROR", text: "Detected incomplete startup blend, likely due to missing Git LFS checkout. Running \"make update\" or \"git lfs pull\" may resolve the issue.", guard: "EXISTS ${CMAKE_SOURCE_DIR}/release/datafiles/startup.blend && ${startup_size} LESS 1024" },
    Message { line: 106, kind: "FATAL_ERROR", text: "The minimum supported version of GCC is 14.0.0, found C compiler: ${CMAKE_C_COMPILER_VERSION}", guard: "CMAKE_C_COMPILER_ID STREQUAL GNU && ${CMAKE_C_COMPILER_VERSION} VERSION_LESS 14.0.0" },
    Message { line: 112, kind: "FATAL_ERROR", text: "The minimum supported version of GCC is 14.0.0, found C++ compiler: ${CMAKE_CXX_COMPILER_VERSION}", guard: "CMAKE_C_COMPILER_ID STREQUAL GNU && ${CMAKE_CXX_COMPILER_VERSION} VERSION_LESS 14.0.0" },
    Message { line: 120, kind: "FATAL_ERROR", text: "The minimum supported version of CLANG is 17.0, found C compiler: ${CMAKE_C_COMPILER_VERSION}", guard: "(CMAKE_C_COMPILER_ID MATCHES Clang AND NOT CMAKE_C_COMPILER_ID MATCHES AppleClang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU] && ${CMAKE_C_COMPILER_VERSION} VERSION_LESS 17.0" },
    Message { line: 126, kind: "FATAL_ERROR", text: "The minimum supported version of CLANG is 17.0, found C++ compiler: ${CMAKE_CXX_COMPILER_VERSION}", guard: "(CMAKE_C_COMPILER_ID MATCHES Clang AND NOT CMAKE_C_COMPILER_ID MATCHES AppleClang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU] && ${CMAKE_CXX_COMPILER_VERSION} VERSION_LESS 17.0" },
    Message { line: 137, kind: "FATAL_ERROR", text: "The minimum supported version of MSVC is 2019 (16.9.16)", guard: "(CMAKE_CXX_COMPILER_ID STREQUAL MSVC) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang AND NOT CMAKE_C_COMPILER_ID MATCHES AppleClang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]] && MSVC_VERSION VERSION_LESS 1928" },
    Message { line: 271, kind: "STATUS", text: "Clang-Tidy and the current compiler's precompiled headers are incompatible, disabling precompiled headers.", guard: "COMMAND target_precompile_headers && WITH_CLANG_TIDY AND ((CMAKE_C_COMPILER_ID STREQUAL GNU ) OR APPLE) && WITH_COMPILER_PRECOMPILED_HEADERS" },
    Message { line: 1064, kind: "WARNING", text: "Could not find code coverage tools, disabling code coverage. You may explicitly specify LLVM_COV and LLVM_PROFDATA to work around this warning.", guard: "WITH_COMPILER_CODE_COVERAGE && (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU] && NOT LLVM_COV OR NOT LLVM_PROFDATA" },
    Message { line: 1073, kind: "WARNING", text: "Unsupported compiler ${CMAKE_C_COMPILER_ID} for WITH_COMPILER_CODE_COVERAGE, disabling.", guard: "WITH_COMPILER_CODE_COVERAGE && else of ((CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU])" },
    Message { line: 1205, kind: "WARNING", text: "Unsupported python version for VS debugger, disabling WINDOWS_PYTHON_DEBUG", guard: "WIN32 && WINDOWS_PYTHON_DEBUG" },
    Message { line: 1220, kind: "WARNING", text: "VS2026 not supported on this CMAKE version: WITH_WINDOWS_BUNDLE_CRT will be disabled", guard: "WIN32 && WITH_WINDOWS_BUNDLE_CRT AND CMAKE_VERSION VERSION_LESS 4.2.0 AND MSVC_VERSION GREATER_EQUAL 1950" },
    Message { line: 1345, kind: "FATAL_ERROR", text: "At least one of WITH_BLENDER or WITH_CYCLES_STANDALONE or WITH_CYCLES_HYDRA_RENDER_DELEGATE must be enabled, nothing to do!", guard: "NOT WITH_BLENDER AND NOT WITH_CYCLES_STANDALONE AND NOT WITH_CYCLES_HYDRA_RENDER_DELEGATE" },
    Message { line: 1365, kind: "FATAL_ERROR", text: "WITH_PYTHON_MODULE requires WITH_PYTHON_INSTALL to be OFF", guard: "WITH_PYTHON_MODULE AND WITH_PYTHON_INSTALL" },
    Message { line: 1451, kind: "STATUS", text: "CUDA toolkit not found, using dynamic runtime loading of libraries (WITH_CUDA_DYNLOAD) instead", guard: "WITH_CYCLES AND WITH_CYCLES_DEVICE_CUDA AND NOT WITH_CUDA_DYNLOAD && NOT CUDA_FOUND" },
    Message { line: 1479, kind: "FATAL_ERROR", text: "At least Python 3.13 is required to build, but found Python ${PYTHON_VERSION}", guard: "WITH_PYTHON && DEFINED PYTHON_VERSION && ${PYTHON_VERSION} VERSION_LESS 3.13" },
    Message { line: 1635, kind: "FATAL_ERROR", text: "Blender does not support building on Big Endian systems", guard: "CMAKE_CXX_BYTE_ORDER STREQUAL BIG_ENDIAN" },
    Message { line: 1657, kind: "DEBUG", text: "Forcing Eigen to use their own allocator code because `WITH_COMPILER_ASAN` is enabled but `WITH_COMPILER_ASAN_EXTERN` is disabled, which can cause mismatch usages of Eigen allocators.", guard: "WITH_COMPILER_ASAN AND NOT WITH_COMPILER_ASAN_EXTERN" },
    Message { line: 1708, kind: "FATAL_ERROR", text: "System wide Gflags is requested but was not found", guard: "WITH_LIBMV OR WITH_GTESTS && WITH_SYSTEM_GFLAGS && NOT GFLAGS_FOUND" },
    Message { line: 1726, kind: "FATAL_ERROR", text: "System wide Glog is requested but was not found", guard: "WITH_LIBMV OR WITH_GTESTS && WITH_SYSTEM_GLOG && NOT GLOG_FOUND" },
    Message { line: 1755, kind: "STATUS", text: "Using NINJA_POOL_JOBS:", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Message { line: 1794, kind: "STATUS", text: "NINJA_MAX_NUM_PARALLEL_LINK_JOBS: max concurrent linking jobs (from settings): ${_link_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NINJA_MAX_NUM_PARALLEL_LINK_JOBS" },
    Message { line: 1825, kind: "STATUS", text: "NINJA_MAX_NUM_PARALLEL_LINK_JOBS: max concurrent linking jobs (computed): ${_link_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1" },
    Message { line: 1841, kind: "STATUS", text: "NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS: max concurrent heavy compile jobs (from settings): ${_compile_heavy_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS" },
    Message { line: 1881, kind: "STATUS", text: "NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS: max concurrent heavy compile jobs (computed): ${_compile_heavy_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1" },
    Message { line: 1897, kind: "STATUS", text: "NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS: max concurrent regular compile jobs (from settings): ${_compile_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS" },
    Message { line: 1944, kind: "STATUS", text: "NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS: max concurrent regular compile jobs (computed): ${_compile_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1" },
    Message { line: 2332, kind: "FATAL_ERROR", text: "Missing: \"${PYTHON_INCLUDE_DIR}/Python.h\", Set the cache entry 'PYTHON_INCLUDE_DIR' to point to a valid python include path. Containing Python.h for python version \"${PYTHON_VERSION}\"", guard: "WITH_PYTHON && NOT EXISTS ${PYTHON_INCLUDE_DIR}/Python.h" },
    Message { line: 2408, kind: "WARNING", text: "-fmacro-prefix-map flag is NOT supported by Clang shipped with Xcode-${XCODE_VERSION}. Some Xcode functionality in Product menu may not work. Disabling WITH_COMPILER_SHORT_FILE_MACRO.", guard: "WITH_COMPILER_SHORT_FILE_MACRO && C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP && APPLE && XCODE AND ${XCODE_VERSION} VERSION_LESS 12.0" },
    Message { line: 2429, kind: "WARNING", text: "-fmacro-prefix-map flag is NOT supported by C/C++ compiler. Disabling WITH_COMPILER_SHORT_FILE_MACRO.", guard: "WITH_COMPILER_SHORT_FILE_MACRO && else of (C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP) && _is_new_c OR _is_new_cxx" },
    Message { line: 2579, kind: "STATUS", text: "C Compiler: \"${CMAKE_C_COMPILER_ID}\"", guard: "FIRST_RUN" },
    Message { line: 2580, kind: "STATUS", text: "C++ Compiler: \"${CMAKE_CXX_COMPILER_ID}\"", guard: "FIRST_RUN" },
    Message { line: 2714, kind: "STATUS", text: "${_config_msg}", guard: "FIRST_RUN" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    pub line: u32,
    pub kind: &'static str,
    pub args: &'static str,
    pub guard: &'static str,
}

/// Package/program/library searches, in original order.
pub const FIND_ACTIONS: &[Action] = &[
    Action { line: 1061, kind: "find_program", args: "LLVM_COV llvm-cov ${COMPILER_DIRECTORY} NO_DEFAULT_PATH", guard: "WITH_COMPILER_CODE_COVERAGE && (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    Action { line: 1062, kind: "find_program", args: "LLVM_PROFDATA llvm-profdata ${COMPILER_DIRECTORY} NO_DEFAULT_PATH", guard: "WITH_COMPILER_CODE_COVERAGE && (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    Action { line: 1149, kind: "find_library", args: "COMPILER_ASAN_LIBRARY NAMES clang_rt.asan-x86_64 PATHS [HKEY_LOCAL_MACHINE\\\\SOFTWARE\\\\Wow6432Node\\\\LLVM\\\\LLVM;]/lib/clang/7.0.0/lib/windows [HKEY_LOCAL_MACHINE\\\\SOFTWARE\\\\Wow6432Node\\\\LLVM\\\\LLVM;]/lib/clang/6.0.0/lib/windows", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && MSVC" },
    Action { line: 1162, kind: "find_library", args: "COMPILER_ASAN_LIBRARY NAMES libclang_rt.asan_osx_dynamic.dylib PATHS ${CLANG_LIB_DIR}/darwin/", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && (APPLE) [elseif after: MSVC]" },
    Action { line: 1172, kind: "find_library", args: "COMPILER_ASAN_LIBRARY asan ${CMAKE_C_IMPLICIT_LINK_DIRECTORIES}", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && (CMAKE_C_COMPILER_ID STREQUAL GNU) [elseif after: (APPLE) [elseif after: MSVC]]" },
    Action { line: 1431, kind: "find_package", args: "Git", guard: "WITH_BUILDINFO" },
    Action { line: 1449, kind: "find_package", args: "CUDA", guard: "WITH_CYCLES AND WITH_CYCLES_DEVICE_CUDA AND NOT WITH_CUDA_DYNLOAD" },
    Action { line: 1685, kind: "find_package", args: "Bullet", guard: "WITH_BULLET && WITH_SYSTEM_BULLET" },
    Action { line: 1706, kind: "find_package", args: "Gflags", guard: "WITH_LIBMV OR WITH_GTESTS && WITH_SYSTEM_GFLAGS" },
    Action { line: 1724, kind: "find_package", args: "Glog", guard: "WITH_LIBMV OR WITH_GTESTS && WITH_SYSTEM_GLOG" },
];

/// Global compile definitions added with `add_definitions(...)`.
pub const DEFINE_ACTIONS: &[Action] = &[
    Action { line: 167, kind: "add_definitions", args: "-DBLENDER_WIN_APPID=blender.${BLENDER_VERSION_MAJOR}.${BLENDER_VERSION_MINOR} -DBLENDER_WIN_APPID_FRIENDLY_NAME=Blender ${BLENDER_VERSION_MAJOR}.${BLENDER_VERSION_MINOR}", guard: "WIN32" },
    Action { line: 1630, kind: "add_definitions", args: "-DWITH_SSE2NEON", guard: "SUPPORTS_NEON_BUILD AND SSE2NEON_FOUND" },
    Action { line: 1637, kind: "add_definitions", args: "-D__LITTLE_ENDIAN__", guard: "else of (CMAKE_CXX_BYTE_ORDER STREQUAL BIG_ENDIAN)" },
    Action { line: 1661, kind: "add_definitions", args: "-DEIGEN_MALLOC_ALREADY_ALIGNED=0", guard: "WITH_COMPILER_ASAN AND NOT WITH_COMPILER_ASAN_EXTERN" },
    Action { line: 1672, kind: "add_definitions", args: "-DWITH_METAL_BACKEND", guard: "WITH_METAL_BACKEND" },
    Action { line: 2470, kind: "add_definitions", args: "-DWITH_ASSERT_ABORT", guard: "WITH_ASSERT_ABORT" },
];

/// The remaining execution steps recorded as actions, in original order:
/// project/testing setup, policies, properties, string/math operations,
/// unsets, compile/link options, host queries, helper-macro calls, and the
/// two report helper functions defined on first run.
pub const MISC_ACTIONS: &[Action] = &[
    Action { line: 29, kind: "cmake_minimum_required", args: "VERSION 3.21", guard: "" },
    Action { line: 37, kind: "list", args: "APPEND CMAKE_MODULE_PATH ${CMAKE_SOURCE_DIR}/build_files/cmake/Modules", guard: "" },
    Action { line: 61, kind: "cmake_policy", args: "SET CMP0144 NEW", guard: "POLICY CMP0144" },
    Action { line: 66, kind: "cmake_policy", args: "SET CMP0177 NEW", guard: "POLICY CMP0177" },
    Action { line: 72, kind: "project", args: "Blender", guard: "" },
    Action { line: 74, kind: "enable_testing", args: "", guard: "" },
    Action { line: 88, kind: "file", args: "SIZE ${CMAKE_SOURCE_DIR}/release/datafiles/startup.blend startup_size", guard: "EXISTS ${CMAKE_SOURCE_DIR}/release/datafiles/startup.blend" },
    Action { line: 95, kind: "unset", args: "startup_size", guard: "EXISTS ${CMAKE_SOURCE_DIR}/release/datafiles/startup.blend" },
    Action { line: 153, kind: "get_property", args: "GENERATOR_IS_MULTI_CONFIG GLOBAL PROPERTY GENERATOR_IS_MULTI_CONFIG", guard: "" },
    Action { line: 164, kind: "get_blender_version", args: "", guard: "" },
    Action { line: 495, kind: "unset", args: "_option_default", guard: "NOT WIN32" },
    Action { line: 812, kind: "unset", args: "WITH_TBB_MALLOC_PROXY CACHE", guard: "else of (WIN32 AND NOT CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64)" },
    Action { line: 876, kind: "unset", args: "_option_default", guard: "UNIX AND NOT (APPLE OR HAIKU)" },
    Action { line: 1007, kind: "getDefaultWindowsPrefixBase", args: "CMAKE_GENERIC_PROGRAM_FILES", guard: "WIN32" },
    Action { line: 1060, kind: "get_filename_component", args: "COMPILER_DIRECTORY ${CMAKE_CXX_COMPILER} DIRECTORY", guard: "WITH_COMPILER_CODE_COVERAGE && (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    Action { line: 1097, kind: "unset", args: "_code_coverage_dir_default", guard: "WITH_COMPILER_CODE_COVERAGE && WITH_COMPILER_CODE_COVERAGE && CMAKE_C_COMPILER_ID MATCHES Clang" },
    Action { line: 1099, kind: "unset", args: "_code_coverage_defaults", guard: "WITH_COMPILER_CODE_COVERAGE && WITH_COMPILER_CODE_COVERAGE" },
    Action { line: 1121, kind: "string", args: "APPEND _asan_defaults -fno-omit-frame-pointer", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN" },
    Action { line: 1133, kind: "string", args: "APPEND _asan_defaults -fsanitize=object-size", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && (APPLE) [elseif after: MSVC] && else of (CMAKE_BUILD_TYPE STREQUAL Debug OR GENERATOR_IS_MULTI_CONFIG)" },
    Action { line: 1136, kind: "string", args: "APPEND _asan_defaults -fsanitize=leak -fsanitize=object-size", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && (CMAKE_C_COMPILER_ID STREQUAL GNU) [elseif after: (APPLE) [elseif after: MSVC]]" },
    Action { line: 1138, kind: "string", args: "APPEND _asan_defaults -fsanitize=leak", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && else of ((CMAKE_C_COMPILER_ID STREQUAL GNU) [elseif after: (APPLE) [elseif after: MSVC]])" },
    Action { line: 1146, kind: "unset", args: "_asan_defaults", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN" },
    Action { line: 1157, kind: "execute_process", args: "COMMAND ${CMAKE_CXX_COMPILER} -print-file-name=lib OUTPUT_VARIABLE CLANG_LIB_DIR", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && (APPLE) [elseif after: MSVC]" },
    Action { line: 1161, kind: "string", args: "STRIP ${CLANG_LIB_DIR} CLANG_LIB_DIR", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && (APPLE) [elseif after: MSVC]" },
    Action { line: 1169, kind: "unset", args: "CLANG_LIB_DIR", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang ) && WITH_COMPILER_ASAN && (APPLE) [elseif after: MSVC]" },
    Action { line: 1254, kind: "set_property", args: "GLOBAL PROPERTY USE_FOLDERS ON", guard: "WIN32 OR XCODE && IDE_GROUP_PROJECTS_IN_FOLDERS" },
    Action { line: 1311, kind: "get_property", args: "GENERATOR_IS_MULTI_CONFIG GLOBAL PROPERTY GENERATOR_IS_MULTI_CONFIG", guard: "" },
    Action { line: 1313, kind: "string", args: "REPLACE \\${BUILD_TYPE} $<CONFIG> CMAKE_INSTALL_PREFIX_WITH_CONFIG ${CMAKE_INSTALL_PREFIX}", guard: "GENERATOR_IS_MULTI_CONFIG" },
    Action { line: 1318, kind: "string", args: "REPLACE \\${BUILD_TYPE}  CMAKE_INSTALL_PREFIX_WITH_CONFIG ${CMAKE_INSTALL_PREFIX}", guard: "else of (GENERATOR_IS_MULTI_CONFIG)" },
    Action { line: 1533, kind: "string", args: "APPEND CMAKE_C_FLAGS_DEBUG ${COMPILER_CODE_COVERAGE_CFLAGS}", guard: "WITH_COMPILER_CODE_COVERAGE && CMAKE_C_COMPILER_ID STREQUAL GNU" },
    Action { line: 1534, kind: "string", args: "APPEND CMAKE_CXX_FLAGS_DEBUG ${COMPILER_CODE_COVERAGE_CXXFLAGS}", guard: "WITH_COMPILER_CODE_COVERAGE && CMAKE_C_COMPILER_ID STREQUAL GNU" },
    Action { line: 1537, kind: "string", args: "APPEND CMAKE_C_FLAGS ${COMPILER_CODE_COVERAGE_CFLAGS}", guard: "WITH_COMPILER_CODE_COVERAGE && (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    Action { line: 1538, kind: "string", args: "APPEND CMAKE_CXX_FLAGS ${COMPILER_CODE_COVERAGE_CXXFLAGS}", guard: "WITH_COMPILER_CODE_COVERAGE && (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    Action { line: 1549, kind: "string", args: "APPEND CMAKE_C_FLAGS_DEBUG ${COMPILER_ASAN_CFLAGS}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && NOT APPLE" },
    Action { line: 1550, kind: "string", args: "APPEND CMAKE_C_FLAGS_RELWITHDEBINFO ${COMPILER_ASAN_CFLAGS}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && NOT APPLE" },
    Action { line: 1552, kind: "string", args: "APPEND CMAKE_CXX_FLAGS_DEBUG ${COMPILER_ASAN_CXXFLAGS}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && NOT APPLE" },
    Action { line: 1553, kind: "string", args: "APPEND CMAKE_CXX_FLAGS_RELWITHDEBINFO ${COMPILER_ASAN_CXXFLAGS}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && NOT APPLE" },
    Action { line: 1560, kind: "string", args: "REPLACE  ; _list_COMPILER_ASAN_CFLAGS ${COMPILER_ASAN_CFLAGS}", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    Action { line: 1562, kind: "add_compile_options", args: "$<${_is_CONFIG_DEBUG}:${_list_COMPILER_ASAN_CFLAGS}>", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    Action { line: 1578, kind: "add_compile_options", args: "$<${_is_CONFIG_DEBUG}:-fno-unwind-tables>", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    Action { line: 1579, kind: "add_compile_options", args: "$<${_is_CONFIG_DEBUG}:-fno-asynchronous-unwind-tables>", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    Action { line: 1581, kind: "add_compile_options", args: "$<${_is_CONFIG_DEBUG}:-fno-omit-frame-pointer>", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    Action { line: 1582, kind: "add_link_options", args: "$<${_is_CONFIG_DEBUG}:-fno-omit-frame-pointer;-fsanitize=address>", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    Action { line: 1583, kind: "unset", args: "_list_COMPILER_ASAN_CFLAGS", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    Action { line: 1584, kind: "unset", args: "_is_CONFIG_DEBUG", guard: "NOT CMAKE_BUILD_TYPE STREQUAL Release && WITH_COMPILER_ASAN && APPLE AND COMPILER_ASAN_LIBRARY" },
    Action { line: 1621, kind: "get_compiler_simd_flags", args: "COMPILER_SIMD_FLAGS", guard: "WITH_COMPILER_SIMD" },
    Action { line: 1622, kind: "string", args: "APPEND CMAKE_CXX_FLAGS ${COMPILER_SIMD_FLAGS}", guard: "WITH_COMPILER_SIMD" },
    Action { line: 1623, kind: "string", args: "APPEND CMAKE_C_FLAGS ${COMPILER_SIMD_FLAGS}", guard: "WITH_COMPILER_SIMD" },
    Action { line: 1629, kind: "include_directories", args: "SYSTEM ${SSE2NEON_INCLUDE_DIRS}", guard: "SUPPORTS_NEON_BUILD AND SSE2NEON_FOUND" },
    Action { line: 1787, kind: "cmake_host_system_information", args: "RESULT _NUM_CORES QUERY NUMBER_OF_LOGICAL_CORES", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1789, kind: "cmake_host_system_information", args: "RESULT _TOT_MEM QUERY TOTAL_PHYSICAL_MEMORY", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1818, kind: "math", args: "EXPR _link_jobs ${_TOT_MEM} / ${_link_mem}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1" },
    Action { line: 1829, kind: "unset", args: "_link_mem", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1" },
    Action { line: 1830, kind: "unset", args: "_link_jobs_max", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_link_jobs} LESS 1" },
    Action { line: 1832, kind: "set_property", args: "GLOBAL APPEND PROPERTY JOB_POOLS link_job_pool=${_link_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1863, kind: "math", args: "EXPR _compile_heavy_jobs ${_TOT_MEM} / ${_compile_heavy_mem}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1" },
    Action { line: 1871, kind: "math", args: "EXPR _compile_heavy_jobs_max (${_NUM_CORES} * 8) / 10", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1 && ${_NUM_CORES} GREATER 3" },
    Action { line: 1886, kind: "unset", args: "_compile_heavy_mem", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1" },
    Action { line: 1887, kind: "unset", args: "_compile_heavy_jobs_max", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_heavy_jobs} LESS 1" },
    Action { line: 1889, kind: "set_property", args: "GLOBAL APPEND PROPERTY JOB_POOLS compile_heavy_job_pool=${_compile_heavy_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1929, kind: "math", args: "EXPR _compile_jobs ${_TOT_MEM} / ${_compile_mem}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1" },
    Action { line: 1934, kind: "math", args: "EXPR _compile_jobs_max ${_NUM_CORES} - ${_link_jobs} - (${_compile_heavy_jobs} / 8)", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1 && ${_NUM_CORES} GREATER 3" },
    Action { line: 1948, kind: "unset", args: "_compile_mem", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1" },
    Action { line: 1949, kind: "unset", args: "_compile_jobs_max", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS && ${_compile_jobs} LESS 1" },
    Action { line: 1951, kind: "set_property", args: "GLOBAL APPEND PROPERTY JOB_POOLS compile_job_pool=${_compile_jobs}", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1957, kind: "unset", args: "_link_jobs", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1958, kind: "unset", args: "_compile_heavy_jobs", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1959, kind: "unset", args: "_compile_jobs", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1960, kind: "unset", args: "_NUM_CORES", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 1961, kind: "unset", args: "_TOT_MEM", guard: "${CMAKE_GENERATOR} MATCHES Ninja AND WITH_NINJA_POOL_JOBS" },
    Action { line: 2142, kind: "remove_c_and_cxx_flag", args: "/W3", guard: "(CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU] && MSVC_CLANG" },
    Action { line: 2260, kind: "unset", args: "_Wall_flag", guard: "(CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]" },
    Action { line: 2281, kind: "string", args: "APPEND C_WARNINGS -wd188,186,144,913,556,858,597,177,1292,167,279,592,94,2722,3199", guard: "(CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]" },
    Action { line: 2282, kind: "string", args: "APPEND CXX_WARNINGS -wd188,186,144,913,556,858,597,177,1292,167,279,592,94,2722,3199", guard: "(CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]" },
    Action { line: 2315, kind: "string", args: "REPLACE ;  _WARNINGS ${_WARNINGS}", guard: "(CMAKE_C_COMPILER_ID STREQUAL MSVC) [elseif after: (CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]]" },
    Action { line: 2318, kind: "unset", args: "_WARNINGS", guard: "(CMAKE_C_COMPILER_ID STREQUAL MSVC) [elseif after: (CMAKE_C_COMPILER_ID STREQUAL Intel) [elseif after: (CMAKE_C_COMPILER_ID MATCHES Clang) [elseif after: CMAKE_C_COMPILER_ID STREQUAL GNU]]]" },
    Action { line: 2346, kind: "find_python_package", args: "numpy ${_numpy_include}", guard: "WITH_PYTHON && ((WITH_PYTHON_INSTALL AND WITH_PYTHON_INSTALL_NUMPY) OR WITH_PYTHON_NUMPY) [elseif after: WIN32] && ( ${PYTHON_NUMPY_PATH} STREQUAL  ) OR (${PYTHON_NUMPY_PATH} MATCHES NOTFOUND)" },
    Action { line: 2347, kind: "unset", args: "_numpy_include", guard: "WITH_PYTHON && ((WITH_PYTHON_INSTALL AND WITH_PYTHON_INSTALL_NUMPY) OR WITH_PYTHON_NUMPY) [elseif after: WIN32] && ( ${PYTHON_NUMPY_PATH} STREQUAL  ) OR (${PYTHON_NUMPY_PATH} MATCHES NOTFOUND)" },
    Action { line: 2354, kind: "find_python_package", args: "requests ", guard: "WITH_PYTHON && (WITH_PYTHON_INSTALL_REQUESTS) [elseif after: WIN32 OR APPLE]" },
    Action { line: 2360, kind: "find_python_package", args: "zstandard ", guard: "WITH_PYTHON && (WITH_PYTHON_INSTALL_ZSTANDARD) [elseif after: WIN32 OR APPLE]" },
    Action { line: 2378, kind: "string", args: "APPEND CMAKE_C_FLAGS -std=gnu11", guard: "(CMAKE_C_COMPILER_ID STREQUAL GNU ) OR (CMAKE_C_COMPILER_ID MATCHES Clang AND (NOT MSVC)) OR (CMAKE_C_COMPILER_ID STREQUAL Intel )" },
    Action { line: 2418, kind: "path_ensure_trailing_slash", args: "_src_dir ${CMAKE_SOURCE_DIR}", guard: "WITH_COMPILER_SHORT_FILE_MACRO && C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP && WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2419, kind: "path_ensure_trailing_slash", args: "_bin_dir ${CMAKE_BINARY_DIR}", guard: "WITH_COMPILER_SHORT_FILE_MACRO && C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP && WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2423, kind: "string", args: "APPEND PLATFORM_CFLAGS ${PLATFORM_CFLAGS_FMACRO_PREFIX_MAP}", guard: "WITH_COMPILER_SHORT_FILE_MACRO && C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP && WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2424, kind: "unset", args: "_src_dir", guard: "WITH_COMPILER_SHORT_FILE_MACRO && C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP && WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2425, kind: "unset", args: "_bin_dir", guard: "WITH_COMPILER_SHORT_FILE_MACRO && C_MACRO_PREFIX_MAP AND CXX_MACRO_PREFIX_MAP && WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2437, kind: "unset", args: "C_PREFIX_MAP_FLAGS", guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2438, kind: "unset", args: "CXX_PREFIX_MAP_FLAGS", guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2439, kind: "unset", args: "_is_new_c", guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2440, kind: "unset", args: "_is_new_cxx", guard: "WITH_COMPILER_SHORT_FILE_MACRO" },
    Action { line: 2477, kind: "remove_c_and_cxx_flag", args: "-DNDEBUG", guard: "WITH_ASSERT_RELEASE" },
    Action { line: 2478, kind: "remove_c_and_cxx_flag", args: "/DNDEBUG", guard: "WITH_ASSERT_RELEASE" },
    Action { line: 2480, kind: "set_property", args: "DIRECTORY APPEND PROPERTY COMPILE_DEFINITIONS $<$<CONFIG:Release>:NDEBUG> $<$<CONFIG:MinSizeRel>:NDEBUG> $<$<CONFIG:RelWithDebInfo>:NDEBUG>", guard: "else of (WITH_ASSERT_RELEASE)" },
    Action { line: 2536, kind: "setup_heavy_lib_pool", args: "", guard: "" },
    Action { line: 2558, kind: "function", args: "info_cfg_option _setting", guard: "FIRST_RUN" },
    Action { line: 2572, kind: "function", args: "info_cfg_text _text", guard: "FIRST_RUN" },
    Action { line: 2718, kind: "print_all_vars", args: "", guard: "0" },
];

/// Every variable name ever passed to `mark_as_advanced(...)` (deduplicated,
/// sorted). Includes names only declared by included platform files
/// (OSL/LLVM/ASAN-library variables), which is why it is kept separately.
pub const ADVANCED_NAMES: &[&str] = &[
    "BUILDINFO_OVERRIDE_DATE",
    "BUILDINFO_OVERRIDE_TIME",
    "CMAKE_BUILD_TYPE_INIT",
    "COMPILER_ASAN_CFLAGS",
    "COMPILER_ASAN_CXXFLAGS",
    "COMPILER_ASAN_LIBRARY",
    "COMPILER_CODE_COVERAGE_CFLAGS",
    "COMPILER_CODE_COVERAGE_CXXFLAGS",
    "COMPILER_CODE_COVERAGE_DATA_DIR",
    "CPACK_OVERRIDE_PACKAGENAME",
    "CYCLES_CUDA_BINARIES_ARCH",
    "CYCLES_HIP_BINARIES_ARCH",
    "CYCLES_ONEAPI_INTEL_BINARIES_ARCH",
    "CYCLES_ONEAPI_SYCL_TARGETS",
    "CYCLES_OSL",
    "CYCLES_RUNTIME_OPTIX_ROOT_DIR",
    "CYCLES_TEST_DEVICES",
    "IDE_GROUP_PROJECTS_IN_FOLDERS",
    "IDE_GROUP_SOURCES_IN_FOLDERS",
    "LLVM_CONFIG",
    "LLVM_LIBRARY",
    "LLVM_ROOT_DIR",
    "LLVM_STATIC",
    "LLVM_VERSION",
    "NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS",
    "NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS",
    "NINJA_MAX_NUM_PARALLEL_LINK_JOBS",
    "OPTIX_ROOT_DIR",
    "OSL_COMPILER",
    "OSL_INCLUDE_DIR",
    "OSL_LIB_COMP",
    "OSL_LIB_EXEC",
    "OSL_LIB_QUERY",
    "POSTCONFIGURE_SCRIPT",
    "POSTINSTALL_SCRIPT",
    "PYTHON_NUMPY_INCLUDE_DIRS",
    "PYTHON_NUMPY_PATH",
    "PYTHON_REQUESTS_PATH",
    "PYTHON_ZSTANDARD_PATH",
    "TEST_PYTHON_EXE",
    "TEST_SYSTEM_PYTHON_EXE",
    "WITH_ASSERT_ABORT",
    "WITH_ASSERT_RELEASE",
    "WITH_AUDASPACE",
    "WITH_BLENDER",
    "WITH_CLANG_TIDY",
    "WITH_COMPILER_ASAN",
    "WITH_COMPILER_ASAN_EXTERN",
    "WITH_COMPILER_CCACHE",
    "WITH_COMPILER_CODE_COVERAGE",
    "WITH_COMPILER_PRECOMPILED_HEADERS",
    "WITH_COMPILER_SHORT_FILE_MACRO",
    "WITH_COMPILER_SIMD",
    "WITH_CPU_CHECK",
    "WITH_CUDA_DYNLOAD",
    "WITH_CYCLES_CUDA_BUILD_SERIAL",
    "WITH_CYCLES_DEBUG_NAN",
    "WITH_CYCLES_DEVICE_CUDA",
    "WITH_CYCLES_DEVICE_HIP",
    "WITH_CYCLES_DEVICE_HIPRT",
    "WITH_CYCLES_KERNEL_ASAN",
    "WITH_CYCLES_NATIVE_ONLY",
    "WITH_CYCLES_ONEAPI_SOFTWARE_TEXTURING",
    "WITH_CYCLES_PARALLEL_DEVICE_KERNEL_BUILD",
    "WITH_CYCLES_PRECOMPUTE",
    "WITH_CYCLES_TEST_OSL",
    "WITH_DRAW_DEBUG",
    "WITH_GHOST_CSD",
    "WITH_GHOST_DBUS",
    "WITH_GHOST_DBUS_DYNLOAD",
    "WITH_GHOST_DEBUG",
    "WITH_GHOST_SDL",
    "WITH_GHOST_WAYLAND",
    "WITH_GHOST_WAYLAND_APP_ID",
    "WITH_GHOST_WAYLAND_DYNLOAD",
    "WITH_GHOST_X11",
    "WITH_GPU_RENDER_TESTS_HEADED",
    "WITH_GPU_RENDER_TESTS_VULKAN",
    "WITH_GPU_SHADER_ASSERT",
    "WITH_GPU_SHADER_CPP_COMPILATION",
    "WITH_HEADLESS",
    "WITH_INSTALL_COPYRIGHT",
    "WITH_LEGACY_MACOS_X64_LINKER",
    "WITH_LIBS_PRECOMPILED",
    "WITH_LINKER_LLD",
    "WITH_LINKER_MOLD",
    "WITH_MEM_JEMALLOC",
    "WITH_MEM_VALGRIND",
    "WITH_NINJA_POOL_JOBS",
    "WITH_OPENGL_BACKEND",
    "WITH_OPENVDB_3_ABI_COMPATIBLE",
    "WITH_OPTIMIZED_BUILD_TOOLS",
    "WITH_PYTHON",
    "WITH_PYTHON_SAFETY",
    "WITH_PYTHON_SECURITY",
    "WITH_RENDERDOC",
    "WITH_RUBBERBAND",
    "WITH_STORM_TESTS_VULKAN",
    "WITH_STRSIZE_DEBUG",
    "WITH_SYSTEM_AUDASPACE",
    "WITH_SYSTEM_BULLET",
    "WITH_SYSTEM_GFLAGS",
    "WITH_SYSTEM_GLOG",
    "WITH_SYSTEM_PYTHON_TESTS",
    "WITH_TESTS_BATCHED",
    "WITH_TESTS_EXPERIMENTAL",
    "WITH_TESTS_SINGLE_BINARY",
    "WITH_TRACY",
    "WITH_UI_TESTS_VULKAN",
    "WITH_UNITY_BUILD",
    "WITH_VULKAN_BACKEND",
    "WITH_WINDOWS_BUNDLE_CRT",
    "WITH_WINDOWS_EXTERNAL_MANIFEST",
    "WITH_WINDOWS_FIND_MODULES",
    "WITH_WINDOWS_RELEASE_PDB",
    "WITH_WINDOWS_RELEASE_STRIPPED_PDB",
    "WITH_WINDOWS_SCCACHE",
];


use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Table lookup

/// All declaration variants of an option (one per platform branch).
pub fn option_variants(name: &str) -> Vec<&'static BuildOption> {
    OPTIONS.iter().filter(|o| o.name == name).collect()
}

pub fn cache_var(name: &str) -> Option<&'static CacheVar> {
    CACHE_VARS.iter().find(|c| c.name == name)
}

/// Names of options declared unconditionally with a plain ON/OFF default,
/// mapped to that default. Conditional/dynamic options are the caller's
/// platform decision; see each row's guard and default rule.
pub fn unconditional_defaults() -> HashMap<&'static str, bool> {
    let mut map = HashMap::new();
    for o in OPTIONS {
        if o.guard.is_empty() {
            match o.default {
                OptionDefault::On => {
                    map.insert(o.name, true);
                }
                OptionDefault::Off => {
                    map.insert(o.name, false);
                }
                OptionDefault::Dynamic(_) => {}
            }
        }
    }
    map
}

// ---------------------------------------------------------------------------
// Platform / compiler identity used by the decision functions

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    /// UNIX and not Apple (includes Haiku where the original distinguishes it
    /// only through extra guards recorded in the tables).
    Unix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compiler {
    Gnu,
    /// Matches Clang, AppleClang and clang-cl in the flag tables.
    Clang,
    Intel,
    Msvc,
    Other,
}

/// Compare dotted numeric versions component-wise; missing parts are zero.
pub fn version_less(found: &[u32], minimum: &[u32]) -> bool {
    let len = found.len().max(minimum.len());
    for i in 0..len {
        let f = found.get(i).copied().unwrap_or(0);
        let m = minimum.get(i).copied().unwrap_or(0);
        if f != m {
            return f < m;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Early checks

#[derive(Debug, Clone, Copy, Default)]
pub struct EarlyEnv<'a> {
    pub source_dir: &'a str,
    pub binary_dir: &'a str,
    /// `WITH_IN_SOURCE_BUILD` defined (forces the in-source build through).
    pub in_source_build_defined: bool,
    /// Size of `release/datafiles/startup.blend` when it exists.
    pub startup_blend_size: Option<u64>,
    pub c_compiler: Compiler,
    pub c_compiler_version: &'a [u32],
    pub cxx_compiler_version: &'a [u32],
    /// Internal MSVC version number, when the compiler is MSVC.
    pub msvc_internal_version: Option<u32>,
    pub apple_clang: bool,
}

impl Default for Compiler {
    fn default() -> Self {
        Compiler::Other
    }
}

/// The fatal checks before options are declared: in-source build refusal,
/// LFS-pointer startup file, and minimum compiler versions. Returns the
/// fatal message the original would print.
pub fn early_checks(env: &EarlyEnv) -> Result<(), String> {
    if env.source_dir == env.binary_dir && !env.in_source_build_defined {
        return Err(format!(
            "CMake generation for blender is not allowed within the source directory! \
             Remove \"{}/CMakeCache.txt\" then try again from another directory. \
             Alternately define WITH_IN_SOURCE_BUILD to force this option (not recommended!)",
            env.source_dir
        ));
    }
    if let Some(size) = env.startup_blend_size {
        if size < STARTUP_BLEND_MINIMUM_BYTES {
            return Err(
                "Detected incomplete startup blend, likely due to missing Git LFS checkout. \
                 Running \"make update\" or \"git lfs pull\" may resolve the issue."
                    .to_string(),
            );
        }
    }
    match env.c_compiler {
        Compiler::Gnu => {
            for (label, version) in [
                ("C", env.c_compiler_version),
                ("C++", env.cxx_compiler_version),
            ] {
                if version_less(version, &[14, 0, 0]) {
                    return Err(format!(
                        "The minimum supported version of GCC is 14.0.0, found {label} compiler: {}",
                        join_version(version)
                    ));
                }
            }
        }
        Compiler::Clang if !env.apple_clang => {
            for (label, version) in [
                ("C", env.c_compiler_version),
                ("C++", env.cxx_compiler_version),
            ] {
                if version_less(version, &[17, 0]) {
                    return Err(format!(
                        "The minimum supported version of CLANG is 17.0, found {label} compiler: {}",
                        join_version(version)
                    ));
                }
            }
        }
        Compiler::Msvc => {
            if let Some(v) = env.msvc_internal_version {
                if v < MSVC_MINIMUM_INTERNAL_VERSION {
                    return Err(
                        "The minimum supported version of MSVC is 2019 (16.9.16)".to_string()
                    );
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn join_version(version: &[u32]) -> String {
    version
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(".")
}

/// `FIRST_RUN` is true exactly when `EXECUTABLE_OUTPUT_PATH` was not already
/// set (i.e. a fresh build directory); it gates the configuration report.
pub fn is_first_run(executable_output_path_already_set: bool) -> bool {
    !executable_output_path_already_set
}

/// Output directories forced into the cache (internal).
pub fn output_dirs(binary_dir: &str, multi_config: bool) -> (String, String, String) {
    let exe = format!("{binary_dir}/bin");
    let lib = format!("{binary_dir}/lib");
    let tests = if multi_config {
        format!("{exe}/tests/$<CONFIG>/")
    } else {
        format!("{exe}/tests/")
    };
    (exe, lib, tests)
}

/// Windows app-id defines (major.minor), added only on Windows.
pub fn windows_app_id_defines(major: u32, minor: u32) -> [String; 2] {
    [
        format!("-DBLENDER_WIN_APPID=\"blender.{major}.{minor}\""),
        format!("-DBLENDER_WIN_APPID_FRIENDLY_NAME=\"Blender {major}.{minor}\""),
    ]
}

/// Unity build: an option defaulting ON, except forced OFF on CMake 3.28.2.
pub fn unity_build_default(cmake_version: (u32, u32, u32)) -> Option<bool> {
    if cmake_version == UNITY_BUILD_BROKEN_CMAKE {
        None // not declared; WITH_UNITY_BUILD is set OFF directly
    } else {
        Some(true)
    }
}

/// Precompiled headers are disabled when Clang-Tidy runs with GCC or on
/// Apple, because that combination is incompatible; returns whether PCH
/// stays enabled and whether a status message is printed.
pub fn precompiled_headers(
    requested: bool,
    with_clang_tidy: bool,
    c_compiler: Compiler,
    platform: Platform,
) -> (bool, bool) {
    if requested
        && with_clang_tidy
        && (c_compiler == Compiler::Gnu || platform == Platform::MacOs)
    {
        (false, true)
    } else {
        (requested, false)
    }
}

// ---------------------------------------------------------------------------
// Forced values where an option is not declared on this platform

/// Options whose value is set directly (no cache option) per platform.
/// Returns the forced value, or `None` when the option is declared normally
/// on this platform (see OPTIONS for its default then).
pub fn forced_option_value(
    name: &str,
    platform: Platform,
    processor: &str,
    python_module: bool,
    ghost_wayland: bool,
) -> Option<bool> {
    let unix_not_apple = platform == Platform::Unix;
    match name {
        // Only declared on UNIX-non-Apple when Wayland is on; defaulted OFF
        // afterwards if still undefined, so it can be tested everywhere.
        "WITH_GHOST_CSD" => {
            if unix_not_apple && ghost_wayland {
                None
            } else {
                Some(false)
            }
        }
        "WITH_SYSTEM_FREETYPE" => {
            if unix_not_apple {
                None
            } else {
                Some(false)
            }
        }
        "WITH_CPU_CHECK" => {
            let supported = !python_module
                && ((platform == Platform::Windows
                    && (processor == "AMD64" || processor == "ARM64"))
                    || (unix_not_apple && processor == "x86_64"));
            if supported {
                None
            } else {
                Some(false)
            }
        }
        "WITH_COREAUDIO" => {
            if platform == Platform::MacOs {
                None
            } else {
                Some(false)
            }
        }
        "WITH_JACK" | "WITH_JACK_DYNLOAD" => {
            if platform == Platform::Windows {
                Some(false)
            } else {
                None
            }
        }
        "WITH_PULSEAUDIO" | "WITH_PIPEWIRE" => {
            if unix_not_apple {
                None
            } else {
                Some(false)
            }
        }
        "WITH_WASAPI" => {
            if platform == Platform::Windows {
                None
            } else {
                Some(false)
            }
        }
        "WITH_INPUT_IME" => {
            if platform == Platform::Windows
                || platform == Platform::MacOs
                || (unix_not_apple && ghost_wayland)
            {
                None
            } else {
                Some(false)
            }
        }
        "WITH_INSTALL_PORTABLE" => {
            if unix_not_apple || (platform == Platform::MacOs && python_module) {
                None
            } else {
                Some(true)
            }
        }
        "WITH_OPENGL_BACKEND" => {
            if platform == Platform::MacOs {
                Some(false)
            } else {
                None
            }
        }
        // Metal is unconditional on Apple, off elsewhere; never an option.
        "WITH_METAL_BACKEND" => Some(platform == Platform::MacOs),
        "WITH_UI_TESTS_HEADLESS" | "WITH_LINUX_OFFICIAL_RELEASE_TESTS" => {
            if unix_not_apple {
                None
            } else {
                Some(false)
            }
        }
        "WITH_BINRELOC" => Some(false),
        _ => None,
    }
}

/// Experimental features survive only in alpha builds.
pub fn experimental_features(version_cycle: &str, requested: bool) -> bool {
    version_cycle == "alpha" && requested
}

/// `WITH_SDL` is derived, never an option.
pub fn with_sdl(sdl_audio: bool, ghost_sdl: bool, cycles_standalone_gui: bool) -> bool {
    sdl_audio || ghost_sdl || cycles_standalone_gui
}

/// Default install prefix when CMake initialised it to its own default:
/// Windows/macOS get `<exe-output>/${BUILD_TYPE}`; elsewhere the exe output
/// dir only for portable installs, otherwise left alone (`None`).
pub fn default_install_prefix(
    platform: Platform,
    executable_output_path: &str,
    install_portable: bool,
) -> Option<String> {
    match platform {
        Platform::Windows | Platform::MacOs => {
            Some(format!("{executable_output_path}/${{BUILD_TYPE}}"))
        }
        Platform::Unix => {
            if install_portable {
                Some(executable_output_path.to_string())
            } else {
                None
            }
        }
    }
}

/// `${BUILD_TYPE}` in the install prefix becomes `$<CONFIG>` for
/// multi-config generators and is stripped otherwise.
pub fn install_prefix_with_config(prefix: &str, multi_config: bool) -> String {
    if multi_config {
        prefix.replace("${BUILD_TYPE}", "$<CONFIG>")
    } else {
        prefix.replace("${BUILD_TYPE}", "")
    }
}

// ---------------------------------------------------------------------------
// Conflicting / unsupported configuration checks

/// Fatal configuration errors checked after option declaration.
pub fn fatal_config_errors(opts: &HashMap<&str, bool>) -> Vec<String> {
    let get = |name: &str| opts.get(name).copied().unwrap_or(false);
    let mut errors = Vec::new();
    if !get("WITH_BLENDER")
        && !get("WITH_CYCLES_STANDALONE")
        && !get("WITH_CYCLES_HYDRA_RENDER_DELEGATE")
    {
        errors.push(
            "At least one of WITH_BLENDER or WITH_CYCLES_STANDALONE or \
             WITH_CYCLES_HYDRA_RENDER_DELEGATE must be enabled, nothing to do!"
                .to_string(),
        );
    }
    if get("WITH_PYTHON_MODULE") && get("WITH_PYTHON_INSTALL") {
        errors.push("WITH_PYTHON_MODULE requires WITH_PYTHON_INSTALL to be OFF".to_string());
    }
    errors
}

/// Apply the dependency/incompatibility rules whose guard the caller has
/// evaluated as true (`guard_applies` receives each rule's guard text;
/// empty guards always apply). A violated rule disables the dependent
/// option and records a warning, or — under `WITH_STRICT_BUILD_OPTIONS` —
/// records an error and leaves the option untouched, matching that
/// option's documented meaning. Rules run in original order and see the
/// results of earlier rules. Library-found rules use `found` keyed by the
/// found-variable name.
pub fn resolve_option_rules(
    opts: &mut HashMap<&str, bool>,
    found: &HashMap<&str, bool>,
    strict: bool,
    guard_applies: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let mut notes = Vec::new();
    for rule in OPTION_RULES {
        if !rule.guard.is_empty() && !guard_applies(rule.guard) {
            continue;
        }
        let violated = match rule.kind {
            RuleKind::Dependency => {
                !opts.get(rule.first).copied().unwrap_or(false)
                    && opts.get(rule.second).copied().unwrap_or(false)
            }
            RuleKind::Incompatible => {
                opts.get(rule.first).copied().unwrap_or(false)
                    && opts.get(rule.second).copied().unwrap_or(false)
            }
            RuleKind::LibraryFound => {
                !found.get(rule.second).copied().unwrap_or(false)
                    && opts.get(rule.forced).copied().unwrap_or(false)
            }
        };
        if !violated {
            continue;
        }
        let target = match rule.kind {
            RuleKind::LibraryFound => rule.forced,
            _ => rule.second,
        };
        if strict {
            notes.push(format!(
                "error: {} requires {} (line {})",
                target, rule.first, rule.line
            ));
        } else {
            opts.insert(target, false);
            notes.push(format!(
                "warning: disabling {} because of {} (line {})",
                target, rule.first, rule.line
            ));
        }
    }
    notes
}

/// Post-rule direct adjustments: Cycles OSL off without Cycles, HIP dynload
/// forced on, CUDA dynload auto-enabled when the toolkit is missing, and
/// the Windows VS2026/CMake<4.2 bundle-CRT shutdown.
pub fn post_rule_adjustments(
    opts: &mut HashMap<&str, bool>,
    cuda_toolkit_found: bool,
    cmake_version: &[u32],
    msvc_internal_version: Option<u32>,
) -> Vec<String> {
    let mut notes = Vec::new();
    let get = |opts: &HashMap<&str, bool>, name: &str| opts.get(name).copied().unwrap_or(false);
    if !get(opts, "WITH_CYCLES") {
        opts.insert("WITH_CYCLES_OSL", false);
    }
    if get(opts, "WITH_CYCLES")
        && get(opts, "WITH_CYCLES_DEVICE_CUDA")
        && !get(opts, "WITH_CUDA_DYNLOAD")
        && !cuda_toolkit_found
    {
        notes.push(
            "CUDA toolkit not found, using dynamic runtime loading of libraries \
             (WITH_CUDA_DYNLOAD) instead"
                .to_string(),
        );
        opts.insert("WITH_CUDA_DYNLOAD", true);
    }
    if get(opts, "WITH_CYCLES_DEVICE_HIP") {
        opts.insert("WITH_HIP_DYNLOAD", true);
    }
    if get(opts, "WITH_WINDOWS_BUNDLE_CRT")
        && version_less(cmake_version, &[4, 2, 0])
        && msvc_internal_version.map_or(false, |v| v >= 1950)
    {
        notes.push(
            "VS2026 not supported on this CMAKE version: \
             WITH_WINDOWS_BUNDLE_CRT will be disabled"
                .to_string(),
        );
        opts.insert("WITH_WINDOWS_BUNDLE_CRT", false);
    }
    if get(opts, "WINDOWS_PYTHON_DEBUG") {
        notes.push(
            "Unsupported python version for VS debugger, disabling WINDOWS_PYTHON_DEBUG"
                .to_string(),
        );
        opts.insert("WINDOWS_PYTHON_DEBUG", false);
    }
    notes
}

/// Python submodule check: a known Python older than 3.13 is fatal.
pub fn python_version_check(with_python: bool, known_version: Option<&[u32]>) -> Result<(), String> {
    if with_python {
        if let Some(version) = known_version {
            if version_less(version, &[3, 13]) {
                return Err(format!(
                    "At least Python 3.13 is required to build, but found Python {}",
                    join_version(version)
                ));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Sanitizer / coverage flag derivation

/// Default ASAN flag string before platform additions.
pub const ASAN_BASE_FLAGS: &str = "-fsanitize=address -fsanitize=bool -fsanitize=bounds \
    -fsanitize=enum -fsanitize=float-cast-overflow -fsanitize=float-divide-by-zero \
    -fsanitize=nonnull-attribute -fsanitize=returns-nonnull-attribute \
    -fsanitize=signed-integer-overflow -fsanitize=undefined -fsanitize=vla-bound \
    -fno-sanitize=alignment -fno-omit-frame-pointer";

/// ASAN defaults per compiler/platform: MSVC (clang-cl) and AppleClang get
/// no leak/object-size additions (Apple adds object-size only outside
/// Debug/multi-config), GCC gets both, other Clang gets leak only.
/// Only assembled for GNU/Clang C compilers with `WITH_COMPILER_ASAN`.
pub fn asan_default_flags(
    compiler: Compiler,
    msvc: bool,
    platform: Platform,
    build_type: &str,
    multi_config: bool,
) -> Option<String> {
    if compiler != Compiler::Gnu && compiler != Compiler::Clang {
        return None;
    }
    let mut flags = ASAN_BASE_FLAGS.to_string();
    if msvc {
        // clang-cl: leak and object-size give errors/warnings.
    } else if platform == Platform::MacOs {
        if build_type != "Debug" && !multi_config {
            flags.push_str(" -fsanitize=object-size");
        }
    } else if compiler == Compiler::Gnu {
        flags.push_str(" -fsanitize=leak -fsanitize=object-size");
    } else {
        flags.push_str(" -fsanitize=leak");
    }
    Some(flags)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coverage {
    /// Flag string for the coverage cache variables.
    Flags(&'static str),
    /// Coverage disabled again, with the warning printed.
    Disabled(String),
}

/// Code-coverage defaults: GCC `--coverage`, Clang profile instrumentation
/// (only when llvm-cov/llvm-profdata are found next to the compiler),
/// anything else disables coverage with a warning.
pub fn coverage_defaults(
    compiler: Compiler,
    compiler_id: &str,
    llvm_tools_found: bool,
) -> Coverage {
    match compiler {
        Compiler::Gnu => Coverage::Flags("--coverage"),
        Compiler::Clang => {
            if llvm_tools_found {
                Coverage::Flags("-fprofile-instr-generate -fcoverage-mapping")
            } else {
                Coverage::Disabled(
                    "Could not find code coverage tools, disabling code coverage. \
                     You may explicitly specify LLVM_COV and LLVM_PROFDATA to work \
                     around this warning."
                        .to_string(),
                )
            }
        }
        _ => Coverage::Disabled(format!(
            "Unsupported compiler {compiler_id} for WITH_COMPILER_CODE_COVERAGE, disabling."
        )),
    }
}

/// Where coverage flags are appended: GCC only on Debug flag variables,
/// Clang on the general C/CXX flags.
pub fn coverage_flag_targets(compiler: Compiler) -> Option<(&'static str, &'static str)> {
    match compiler {
        Compiler::Gnu => Some(("CMAKE_C_FLAGS_DEBUG", "CMAKE_CXX_FLAGS_DEBUG")),
        Compiler::Clang => Some(("CMAKE_C_FLAGS", "CMAKE_CXX_FLAGS")),
        _ => None,
    }
}

/// ASAN compile flags are appended (Debug + RelWithDebInfo) only for
/// non-Release build types and not on Apple, where generator-expression
/// compile/link options are used instead; MSVC adds a linker flag.
pub fn asan_flag_placement(
    build_type: &str,
    platform: Platform,
    msvc: bool,
) -> AsanPlacement {
    if build_type == "Release" {
        return AsanPlacement::None;
    }
    if platform == Platform::MacOs {
        AsanPlacement::AppleGeneratorExpressions
    } else if msvc {
        AsanPlacement::ConfigFlagsWithMsvcLinkerFlag
    } else {
        AsanPlacement::ConfigFlags
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsanPlacement {
    None,
    /// Append to CMAKE_{C,CXX}_FLAGS_{DEBUG,RELWITHDEBINFO}.
    ConfigFlags,
    ConfigFlagsWithMsvcLinkerFlag,
    /// `$<OR:$<CONFIG:Debug>,$<CONFIG:RelWithDebInfo>>:` options plus
    /// -fno-unwind-tables / -fno-asynchronous-unwind-tables.
    AppleGeneratorExpressions,
}

/// MSVC ASAN linker flag.
pub const MSVC_ASAN_LINKER_FLAGS: &str = "/FUNCTIONPADMIN:6";

// ---------------------------------------------------------------------------
// Platform include + library configuration decisions

/// The platform file included for this OS (UNIX-non-Apple / Windows / Apple).
pub fn platform_include(platform: Platform) -> &'static str {
    match platform {
        Platform::Unix => "build_files/cmake/platform/platform_unix.cmake",
        Platform::Windows => "build_files/cmake/platform/platform_win32.cmake",
        Platform::MacOs => "build_files/cmake/platform/platform_apple.cmake",
    }
}

/// OpenJPEG needs a static define on Windows only.
pub fn openjpeg_defines(with_openjpeg: bool, platform: Platform) -> &'static str {
    if with_openjpeg && platform == Platform::Windows {
        "-DOPJ_STATIC"
    } else {
        ""
    }
}

/// Bullet configuration: system package search, or the bundled extern tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulletConfig {
    Disabled,
    SystemPackage,
    Bundled {
        include_dir: &'static str,
        library: &'static str,
    },
}

pub fn bullet_config(with_bullet: bool, with_system_bullet: bool) -> BulletConfig {
    if !with_bullet {
        BulletConfig::Disabled
    } else if with_system_bullet {
        BulletConfig::SystemPackage
    } else {
        BulletConfig::Bundled {
            include_dir: "${CMAKE_SOURCE_DIR}/extern/bullet2/src",
            library: "extern_bullet",
        }
    }
}

/// GFlags/GLog configuration, only when LibMV or GTests need them. Bundled
/// builds get DLL-export-neutralising defines; GLog includes differ on
/// Windows. System builds are fatal when the package is not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlogGflagsConfig {
    pub gflags_defines: Vec<&'static str>,
    pub gflags_namespace: Option<&'static str>,
    pub gflags_library: Option<&'static str>,
    pub gflags_include_dir: Option<&'static str>,
    pub glog_defines: Vec<&'static str>,
    pub glog_library: Option<&'static str>,
    pub glog_include_dir: Option<&'static str>,
}

pub fn glog_gflags_config(
    with_libmv: bool,
    with_gtests: bool,
    with_system_gflags: bool,
    with_system_glog: bool,
    platform: Platform,
) -> Option<GlogGflagsConfig> {
    if !with_libmv && !with_gtests {
        return None;
    }
    let mut cfg = GlogGflagsConfig {
        gflags_defines: Vec::new(),
        gflags_namespace: None,
        gflags_library: None,
        gflags_include_dir: None,
        glog_defines: Vec::new(),
        glog_library: None,
        glog_include_dir: None,
    };
    if !with_system_gflags {
        cfg.gflags_defines = vec![
            "-DGFLAGS_DLL_DEFINE_FLAG=",
            "-DGFLAGS_DLL_DECLARE_FLAG=",
            "-DGFLAGS_DLL_DECL=",
        ];
        cfg.gflags_namespace = Some("gflags");
        cfg.gflags_library = Some("extern_gflags");
        cfg.gflags_include_dir = Some("${PROJECT_SOURCE_DIR}/extern/gflags/src");
    }
    if !with_system_glog {
        cfg.glog_defines = vec!["-DGOOGLE_GLOG_DLL_DECL="];
        cfg.glog_library = Some("extern_glog");
        cfg.glog_include_dir = Some(if platform == Platform::Windows {
            "${CMAKE_SOURCE_DIR}/extern/glog/src/windows"
        } else {
            "${CMAKE_SOURCE_DIR}/extern/glog/include"
        });
    }
    Some(cfg)
}

/// Audaspace include dirs for the bundled build (empty for system builds).
pub fn audaspace_include_dirs(
    with_audaspace: bool,
    with_system_audaspace: bool,
) -> (Vec<&'static str>, Vec<&'static str>) {
    if with_audaspace && !with_system_audaspace {
        (
            vec![
                "${CMAKE_SOURCE_DIR}/extern/audaspace/include",
                "${CMAKE_BINARY_DIR}/extern/audaspace",
            ],
            vec!["${CMAKE_SOURCE_DIR}/extern/audaspace/bindings"],
        )
    } else {
        (Vec::new(), Vec::new())
    }
}

/// Which bundled Python packages are searched for (non-Windows/macOS only):
/// numpy when installing it or when WITH_PYTHON_NUMPY, requests/zstandard
/// when their install options are on. Returns (package, include subdir).
pub fn python_package_searches(
    platform: Platform,
    python_install: bool,
    python_install_numpy: bool,
    python_numpy: bool,
    python_install_requests: bool,
    python_install_zstandard: bool,
    numpy_path_empty_or_notfound: bool,
) -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    if platform == Platform::Windows || platform == Platform::MacOs {
        return out;
    }
    if ((python_install && python_install_numpy) || python_numpy)
        && numpy_path_empty_or_notfound
    {
        out.push(("numpy", "_core/include"));
    }
    if python_install_requests {
        out.push(("requests", ""));
    }
    if python_install_zstandard {
        out.push(("zstandard", ""));
    }
    out
}

/// Big-endian hosts are refused; little-endian gets the define.
pub fn endian_define(byte_order: &str) -> Result<&'static str, String> {
    if byte_order == "BIG_ENDIAN" {
        Err("Blender does not support building on Big Endian systems".to_string())
    } else {
        Ok("-D__LITTLE_ENDIAN__")
    }
}

// ---------------------------------------------------------------------------
// Ninja job pools

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NinjaPools {
    pub link_jobs: i64,
    pub compile_heavy_jobs: i64,
    pub compile_jobs: i64,
}

/// Job-pool heuristics (only with the Ninja generator and
/// `WITH_NINJA_POOL_JOBS`). A user-set value above zero wins; otherwise the
/// count is total memory (MB) divided by an over-estimated per-job memory,
/// capped by core count and floored at 1. ASAN raises per-job memory,
/// less so from CMake 4.2 where per-file pools exist.
pub fn ninja_pools(
    logical_cores: i64,
    total_memory_mb: i64,
    build_type: &str,
    with_compiler_asan: bool,
    cmake_version: &[u32],
    user_link_jobs: i64,
    user_compile_heavy_jobs: i64,
    user_compile_jobs: i64,
) -> NinjaPools {
    let cmake_42 = !version_less(cmake_version, &[4, 2, 0]);

    let link_jobs = if user_link_jobs > 0 {
        user_link_jobs
    } else {
        let link_mem = if with_compiler_asan {
            30_000
        } else if build_type == "Debug" {
            20_000
        } else {
            10_000
        };
        let cap = if logical_cores > 7 { 2 } else { 1 };
        clamp_jobs(total_memory_mb / link_mem, cap)
    };

    let compile_heavy_jobs = if user_compile_heavy_jobs > 0 {
        user_compile_heavy_jobs
    } else {
        let heavy_mem = if with_compiler_asan {
            if cmake_42 {
                6_000
            } else {
                15_000
            }
        } else {
            2_000
        };
        let cap = if logical_cores > 3 {
            logical_cores * 8 / 10
        } else {
            logical_cores
        };
        clamp_jobs(total_memory_mb / heavy_mem, cap)
    };

    let compile_jobs = if user_compile_jobs > 0 {
        user_compile_jobs
    } else {
        let compile_mem = if with_compiler_asan {
            if cmake_42 {
                1_000
            } else {
                4_000
            }
        } else {
            500
        };
        let cap = if logical_cores > 3 {
            logical_cores - link_jobs - compile_heavy_jobs / 8
        } else {
            logical_cores
        };
        clamp_jobs(total_memory_mb / compile_mem, cap)
    };

    NinjaPools {
        link_jobs,
        compile_heavy_jobs,
        compile_jobs,
    }
}

fn clamp_jobs(computed: i64, cap: i64) -> i64 {
    if computed > cap {
        cap
    } else if computed < 1 {
        1
    } else {
        computed
    }
}

/// Cache variables created (forced to "0" = auto) for the three pools.
pub const NINJA_POOL_CACHE_VARS: &[&str] = &[
    "NINJA_MAX_NUM_PARALLEL_COMPILE_JOBS",
    "NINJA_MAX_NUM_PARALLEL_COMPILE_HEAVY_JOBS",
    "NINJA_MAX_NUM_PARALLEL_LINK_JOBS",
];

// ---------------------------------------------------------------------------
// Compiler warning flags

/// Flag blocks applying to a compiler family, honouring the Apple/aarch64
/// sub-guards. The prefix-map probe blocks (line >= 2395) are excluded;
/// they belong to the short-file-macro check below.
pub fn flag_blocks_for(
    compiler: Compiler,
    platform: Platform,
    processor: &str,
) -> Vec<&'static FlagBlock> {
    FLAG_BLOCKS
        .iter()
        .filter(|block| {
            let family_matches = match compiler {
                Compiler::Gnu => block.line < 2159,
                Compiler::Clang => (2159..2264).contains(&block.line),
                Compiler::Intel => (2264..2395).contains(&block.line),
                _ => false,
            };
            if !family_matches {
                return false;
            }
            if block.guard.contains("NOT APPLE") && platform == Platform::MacOs {
                return false;
            }
            if block.guard.contains("aarch64") && processor != "aarch64" {
                return false;
            }
            true
        })
        .collect()
}

/// Checked flags for one list variable, in order. `${_Wall_flag}` resolves
/// to `/W3` for clang-cl (MSVC) and `-Wall` otherwise; clang-cl also drops
/// the pre-existing `/W3` first so ordering is preserved.
pub fn checked_flags(
    compiler: Compiler,
    platform: Platform,
    processor: &str,
    list_var: &str,
    msvc_clang: bool,
) -> Vec<&'static str> {
    let mut out = Vec::new();
    for block in flag_blocks_for(compiler, platform, processor) {
        if block.list_var != list_var {
            continue;
        }
        for (_, flag) in block.pairs {
            out.push(if *flag == "${_Wall_flag}" {
                if msvc_clang {
                    "/W3"
                } else {
                    "-Wall"
                }
            } else {
                flag
            });
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsvcWarningKind {
    /// `/W3` warning level.
    Level,
    /// `/w3xxxx` enable a specific warning.
    Enable,
    /// `/wdxxxx` disable a specific warning.
    Disable,
    /// `/wexxxx` treat a specific warning as an error.
    Error,
}

pub fn classify_msvc_warning(flag: &str) -> MsvcWarningKind {
    if flag.starts_with("/wd") {
        MsvcWarningKind::Disable
    } else if flag.starts_with("/we") {
        MsvcWarningKind::Error
    } else if flag.starts_with("/w3") {
        MsvcWarningKind::Enable
    } else {
        MsvcWarningKind::Level
    }
}

/// C standard flag appended for GNU/Clang(non-MSVC)/Intel: C11 + GNU ext.
pub fn c_standard_flag(compiler: Compiler, msvc: bool) -> Option<&'static str> {
    match compiler {
        Compiler::Gnu | Compiler::Intel => Some("-std=gnu11"),
        Compiler::Clang if !msvc => Some("-std=gnu11"),
        _ => None,
    }
}

/// Short-file-macro (`-fmacro-prefix-map`) outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortFileMacro {
    /// Platform C flags gain prefix maps for source and binary dirs.
    Enabled { platform_cflags: String },
    /// Disabled, with a warning when the probe is new or Xcode is old.
    Disabled { warning: Option<String> },
}

pub fn short_file_macro(
    requested: bool,
    c_probe_ok: bool,
    cxx_probe_ok: bool,
    probe_is_new: bool,
    platform: Platform,
    xcode: bool,
    xcode_version: &[u32],
    source_dir: &str,
    binary_dir: &str,
) -> ShortFileMacro {
    if !requested {
        return ShortFileMacro::Disabled { warning: None };
    }
    if c_probe_ok && cxx_probe_ok {
        if platform == Platform::MacOs && xcode && version_less(xcode_version, &[12, 0]) {
            return ShortFileMacro::Disabled {
                warning: Some(format!(
                    "-fmacro-prefix-map flag is NOT supported by Clang shipped with \
                     Xcode-{}. Disabling WITH_COMPILER_SHORT_FILE_MACRO.",
                    join_version(xcode_version)
                )),
            };
        }
        let src = ensure_trailing_slash(source_dir);
        let bin = ensure_trailing_slash(binary_dir);
        ShortFileMacro::Enabled {
            platform_cflags: format!(
                "-fmacro-prefix-map=\"{src}\"=\"\" -fmacro-prefix-map=\"{bin}\"=\"\""
            ),
        }
    } else {
        ShortFileMacro::Disabled {
            warning: if probe_is_new {
                Some(
                    "-fmacro-prefix-map flag is NOT supported by C/C++ compiler. \
                     Disabling WITH_COMPILER_SHORT_FILE_MACRO."
                        .to_string(),
                )
            } else {
                None
            },
        }
    }
}

fn ensure_trailing_slash(path: &str) -> String {
    if path.ends_with('/') {
        path.to_string()
    } else {
        format!("{path}/")
    }
}

/// Final C/CXX flag assembly: warnings first (so user flags can negate
/// them), then existing flags, then platform flags.
pub fn assemble_flags(warnings: &str, existing: &str, platform_cflags: &str) -> String {
    format!("{warnings} {existing} {platform_cflags}")
}

/// Global defines from the assert options: `WITH_ASSERT_ABORT` define, and
/// NDEBUG handling — removed for assert-release builds, otherwise defined
/// for Release/MinSizeRel/RelWithDebInfo configurations.
pub fn assert_defines(with_assert_abort: bool, with_assert_release: bool) -> AssertDefines {
    AssertDefines {
        abort_define: with_assert_abort,
        remove_ndebug_flags: with_assert_release,
        ndebug_configs: if with_assert_release {
            Vec::new()
        } else {
            vec!["Release", "MinSizeRel", "RelWithDebInfo"]
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssertDefines {
    pub abort_define: bool,
    /// Remove both `-DNDEBUG` and `/DNDEBUG` from the flag variables.
    pub remove_ndebug_flags: bool,
    pub ndebug_configs: Vec<&'static str>,
}

// ---------------------------------------------------------------------------
// Subdirectory selection + first-run report

/// Ordered subdirectories for the chosen product shape: full Blender
/// (intern, extern, then source), or Cycles standalone / Hydra delegate
/// (guardedalloc, libc_compat, sky, cycles, plus dynload externs), then
/// always `tests`, then `source/creator` for Blender.
pub fn selected_subdirectories(
    with_blender: bool,
    with_cycles_standalone: bool,
    with_cycles_hydra_render_delegate: bool,
    with_cuda_dynload: bool,
    with_hip_dynload: bool,
) -> Vec<&'static str> {
    let mut out = Vec::new();
    if with_blender {
        out.extend(["intern", "extern", "source"]);
    } else if with_cycles_standalone || with_cycles_hydra_render_delegate {
        out.extend([
            "intern/guardedalloc",
            "intern/libc_compat",
            "intern/sky",
            "intern/cycles",
        ]);
        if with_cuda_dynload {
            out.push("extern/cuew");
        }
        if with_hip_dynload {
            out.push("extern/hipew");
        }
    }
    out.push("tests");
    if with_blender {
        out.push("source/creator");
    }
    out
}

/// One report row: `  - NAME` padded to at least 40 columns, then the value.
pub fn format_info_option(name: &str, value: &str) -> String {
    let mut msg = format!("  - {name}");
    while msg.len() < 40 {
        msg.push(' ');
    }
    format!("{msg}{value}")
}

/// Render the first-run report for entries whose guard applies. Values come
/// from `values` (option name to its ON/OFF or cache string); a missing
/// value renders empty, as an undefined CMake variable would.
pub fn render_info_report(
    values: &HashMap<&str, &str>,
    guard_applies: &dyn Fn(&str) -> bool,
) -> String {
    let mut out = String::from("\nBlender Configuration\n=====================");
    for entry in INFO_REPORT {
        if !entry.guard.is_empty() && !guard_applies(entry.guard) {
            continue;
        }
        match entry.kind {
            InfoKind::Text => {
                out.push_str(&format!("\n\n  {}", entry.name));
            }
            InfoKind::Option => {
                let value = values.get(entry.name).copied().unwrap_or("");
                out.push('\n');
                out.push_str(&format_info_option(entry.name, value));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_complete_and_ordered() {
        assert_eq!(OPTIONS.len(), 183);
        assert_eq!(CACHE_VARS.len(), 35);
        assert_eq!(OPTION_RULES.len(), 43);
        assert_eq!(SUBDIRECTORIES.len(), 11);
        assert_eq!(INCLUDES.len(), 12);
        assert!(OPTIONS.windows(2).all(|w| w[0].line <= w[1].line));
        assert_eq!(option_variants("WITH_BLENDER_THUMBNAILER").len(), 3);
        assert_eq!(option_variants("WITH_VULKAN_BACKEND").len(), 2);
        let defaults = unconditional_defaults();
        assert_eq!(defaults.get("WITH_BLENDER"), Some(&true));
        assert_eq!(defaults.get("WITH_CYCLES"), Some(&true));
        assert_eq!(defaults.get("WITH_DLSS"), Some(&false));
    }

    #[test]
    fn early_checks_refuse_in_source_and_old_compilers() {
        let mut env = EarlyEnv {
            source_dir: "/src",
            binary_dir: "/src",
            ..Default::default()
        };
        assert!(early_checks(&env).is_err());
        env.in_source_build_defined = true;
        assert!(early_checks(&env).is_ok());
        env.binary_dir = "/build";
        env.startup_blend_size = Some(200);
        assert!(early_checks(&env).is_err());
        env.startup_blend_size = Some(4096);
        env.c_compiler = Compiler::Gnu;
        env.c_compiler_version = &[13, 2];
        env.cxx_compiler_version = &[14, 0];
        assert!(early_checks(&env).is_err());
        env.c_compiler_version = &[14, 1];
        assert!(early_checks(&env).is_ok());
    }

    #[test]
    fn dependency_rules_disable_dependents() {
        let mut opts: HashMap<&str, bool> = HashMap::new();
        opts.insert("WITH_TBB", false);
        opts.insert("WITH_CYCLES", true);
        opts.insert("WITH_PYTHON", true);
        opts.insert("WITH_HEADLESS", true);
        opts.insert("WITH_XR_OPENXR", true);
        let found: HashMap<&str, bool> = HashMap::new();
        let notes = resolve_option_rules(&mut opts, &found, false, &|_| true);
        assert_eq!(opts.get("WITH_CYCLES"), Some(&false));
        assert_eq!(opts.get("WITH_XR_OPENXR"), Some(&false));
        assert!(!notes.is_empty());
    }

    #[test]
    fn ninja_pool_heuristics() {
        // 16 GB, 8 cores, Release: link min(16384/10000, 2)=1,
        // heavy min(16384/2000, 6)=6, compile min(16384/500, 8-1-0)=7.
        let pools = ninja_pools(8, 16_384, "Release", false, &[3, 30], 0, 0, 0);
        assert_eq!(pools.link_jobs, 1);
        assert_eq!(pools.compile_heavy_jobs, 6);
        assert_eq!(pools.compile_jobs, 7);
        // User values win; tiny memory still floors at one job each.
        let pools = ninja_pools(4, 1_024, "Debug", true, &[3, 30], 3, 0, 0);
        assert_eq!(pools.link_jobs, 3);
        assert_eq!(pools.compile_heavy_jobs, 1);
        assert_eq!(pools.compile_jobs, 1);
    }

    #[test]
    fn subdirectory_shapes() {
        assert_eq!(
            selected_subdirectories(true, false, false, false, false),
            vec!["intern", "extern", "source", "tests", "source/creator"]
        );
        assert_eq!(
            selected_subdirectories(false, true, false, true, false),
            vec![
                "intern/guardedalloc",
                "intern/libc_compat",
                "intern/sky",
                "intern/cycles",
                "extern/cuew",
                "tests"
            ]
        );
    }

    #[test]
    fn flag_tables_per_compiler() {
        let gnu_c = checked_flags(Compiler::Gnu, Platform::Unix, "x86_64", "C_WARNINGS", false);
        assert!(gnu_c.contains(&"-Wall"));
        assert!(gnu_c.contains(&"-Wno-error=unused-but-set-variable"));
        let gnu_c_apple =
            checked_flags(Compiler::Gnu, Platform::MacOs, "arm64", "C_WARNINGS", false);
        assert!(!gnu_c_apple.contains(&"-Wno-error=unused-but-set-variable"));
        let clang_cl = checked_flags(Compiler::Clang, Platform::Windows, "AMD64", "C_WARNINGS", true);
        assert!(clang_cl.contains(&"/W3"));
        assert_eq!(MSVC_WARNINGS.len(), 23);
        assert_eq!(classify_msvc_warning("/wd4996"), MsvcWarningKind::Disable);
        assert_eq!(classify_msvc_warning("/we4013"), MsvcWarningKind::Error);
    }

    #[test]
    fn report_formatting_pads_to_forty() {
        let row = format_info_option("WITH_CYCLES", "ON");
        assert_eq!(row.len(), 42);
        assert!(row.ends_with("ON"));
        let values: HashMap<&str, &str> = HashMap::new();
        let report = render_info_report(&values, &|_| false);
        assert!(report.contains("Build Options:"));
        assert!(report.contains("WITH_ALEMBIC"));
    }
}
