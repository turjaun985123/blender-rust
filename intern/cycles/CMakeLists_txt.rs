//! Top-level Cycles build configuration, modelled as data + decisions.
//! Compiler probing / CMake execution are inputs (`BuildInputs`), not run.

pub const ORIGINAL_PATH: &str = "intern/cycles/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 419;
pub const STATUS: &str =
    "written-partial: CMake execution and compiler flag probing are stand-in inputs";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compiler { Msvc, Gnu, Clang, ClangCl, IntelWindows, Intel, Other }

#[derive(Clone, Debug, Default)]
pub struct BuildInputs {
    pub with_blender: bool,
    pub windows_python_debug: bool,
    pub blender_version: String,
    pub appdata: String,
    pub install_prefix: String,
    pub standalone_repository: bool,
    pub native_only: bool,
    pub supports_neon: bool,
    pub sse2neon_found: bool,
    pub win32: bool,
    pub compiler: Option<Compiler>,
    pub c_compiler_gnu: bool,
    pub cl_64: bool,
    pub march_native_supported: bool,
    pub msvc_native_arch_flags: String,
    pub probed_sse42: bool,
    pub probed_avx2: bool,
    pub probed_f16c: bool,
    pub compiler_version: (u32, u32, u32, u32),
    pub system_processor: String,
    pub gnu_cxx: bool,
    // Feature switches feeding add_definitions.
    pub debug: bool, pub standalone_gui: bool, pub ptex: bool, pub osl: bool,
    pub cuda: bool, pub optix: bool, pub cuda_dynload: bool, pub cuda_include: String,
    pub hip: bool, pub hiprt: bool, pub hiprt_include: String, pub hip_dynload: bool,
    pub optix_found: bool, pub optix_include: String,
    pub metal: bool, pub oneapi: bool, pub oneapi_software_texturing: bool,
    pub embree: bool, pub embree_sycl_support: bool, pub embree_major_version: u32,
    pub embree_sycl_debug_lib_present: bool, pub build_type: String,
    pub generator_multi_config: bool,
    pub openimagedenoise: bool, pub dlss: bool, pub dlss_found: bool,
    pub openvdb: bool, pub nanovdb: bool, pub opensubdiv: bool,
    pub path_guiding: bool, pub debug_nan: bool,
    pub pugixml: bool, pub oiio_pugixml_found: bool,
    pub usd: bool, pub hydra_delegate: bool, pub standalone: bool, pub gtests: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuildConfig {
    pub install_path: String,
    pub with_cycles_blender: bool,
    pub include_external_libs: bool,
    pub cxx_has_sse42: bool,
    pub cxx_has_avx2: bool,
    pub cxx_has_f16c: bool,
    pub sse42_flags: String,
    pub avx2_flags: String,
    pub avx2_f16c_flags: String,
    pub cxx_flags: String,
    pub release_flags: String,
    pub relwithdebinfo_flags: String,
    pub minsizerel_flags: String,
    pub definitions: Vec<String>,
    /// Definitions guarded by a build configuration, e.g. Embree GPU.
    pub config_definitions: Vec<(String, String)>,
    pub include_directories: Vec<String>,
    pub system_include_directories: Vec<String>,
    pub subdirectories: Vec<&'static str>,
    pub warnings: Vec<String>,
    pub messages: Vec<String>,
    /// `delayed_do_install` argument when not building with Blender.
    pub delayed_install_dir: Option<String>,
}

fn def(cfg: &mut BuildConfig, name: &str) { cfg.definitions.push(name.to_string()); }

pub fn configure(input: &BuildInputs) -> BuildConfig {
    let mut cfg = BuildConfig::default();
    // Standalone or with Blender.
    if !input.with_blender {
        cfg.install_path = input.install_prefix.clone();
    } else {
        cfg.with_cycles_blender = true;
        cfg.install_path = if !input.windows_python_debug {
            "scripts/addons_core/cycles".to_string()
        } else {
            format!("{}/blender foundation/blender/{}/scripts/addons_core/cycles",
                input.appdata, input.blender_version)
        };
    }
    cfg.include_external_libs = !input.standalone_repository;

    // Vectorization support.
    let compiler = input.compiler.unwrap_or(Compiler::Other);
    if input.native_only {
        def(&mut cfg, "WITH_KERNEL_NATIVE");
        if compiler != Compiler::Msvc && compiler != Compiler::ClangCl {
            if input.march_native_supported {
                cfg.cxx_flags.push_str(" -march=native");
            }
        } else {
            cfg.cxx_flags.push(' ');
            cfg.cxx_flags.push_str(&input.msvc_native_arch_flags);
        }
    } else if input.supports_neon && input.sse2neon_found {
        // SSE kernels compiled to NEON; no SSE/AVX flags.
    } else if input.win32 && compiler == Compiler::Msvc {
        cfg.cxx_has_sse42 = true; cfg.cxx_has_avx2 = true; cfg.cxx_has_f16c = true;
        cfg.avx2_flags = "/arch:AVX2".into();
        cfg.avx2_f16c_flags = cfg.avx2_flags.clone();
        cfg.sse42_flags = if input.cl_64 { String::new() } else { "/arch:SSE2".into() };
    } else if input.c_compiler_gnu || matches!(compiler, Compiler::Clang | Compiler::ClangCl) {
        cfg.cxx_has_sse42 = input.probed_sse42;
        cfg.cxx_has_avx2 = input.probed_avx2;
        cfg.cxx_has_f16c = input.probed_f16c;
        if cfg.cxx_has_sse42 {
            cfg.sse42_flags = "-msse -msse2 -msse3 -mssse3 -msse4.1 -msse4.2".into();
            if cfg.cxx_has_avx2 && cfg.cxx_has_f16c {
                cfg.avx2_flags = format!("{} -mavx -mavx2 -mfma -mlzcnt -mbmi -mbmi2 -mf16c",
                    cfg.sse42_flags);
                cfg.avx2_f16c_flags = format!("{} -mf16c", cfg.avx2_flags);
            }
        }
    } else if input.win32 && compiler == Compiler::IntelWindows {
        cfg.cxx_has_sse42 = input.probed_sse42;
        cfg.cxx_has_avx2 = input.probed_avx2;
        cfg.cxx_has_f16c = cfg.cxx_has_avx2;
        if cfg.cxx_has_sse42 {
            cfg.sse42_flags = "/QxSSE4.2".into();
            if cfg.cxx_has_avx2 && cfg.cxx_has_f16c {
                cfg.avx2_flags = "/QxCORE-AVX2".into();
                cfg.avx2_f16c_flags = cfg.avx2_flags.clone();
            }
        }
    } else if compiler == Compiler::Intel {
        cfg.cxx_has_sse42 = input.probed_sse42;
        cfg.cxx_has_avx2 = input.probed_avx2;
        cfg.cxx_has_f16c = cfg.cxx_has_avx2;
        if cfg.cxx_has_sse42 {
            cfg.sse42_flags = "-xsse4.2".into();
            if cfg.cxx_has_avx2 && cfg.cxx_has_f16c {
                cfg.avx2_flags = "-xcore-avx2".into();
                cfg.avx2_f16c_flags = cfg.avx2_flags.clone();
            }
        }
    }
    if cfg.cxx_has_sse42 {
        def(&mut cfg, "WITH_KERNEL_SSE42");
        cfg.cxx_flags.push(' '); cfg.cxx_flags.push_str(&cfg.sse42_flags.clone());
    }
    if cfg.cxx_has_avx2 { def(&mut cfg, "WITH_KERNEL_AVX2"); }

    // Math optimizations.
    if input.win32 && compiler == Compiler::Msvc {
        cfg.cxx_flags.push_str(" /fp:fast -D_CRT_SECURE_NO_WARNINGS /GS-");
        cfg.release_flags.push_str(" /Ox");
        cfg.relwithdebinfo_flags.push_str(" /Ox");
        cfg.minsizerel_flags.push_str(" /Ox");
        if input.compiler_version >= (19, 37, 32820, 0)
            && input.system_processor == "AMD64" {
            cfg.cxx_flags.push_str(" /jumptablerdata");
        }
    } else if input.c_compiler_gnu || matches!(compiler, Compiler::Clang | Compiler::ClangCl) {
        // No -ffast-math: BVH relies on NaNs; no associative math
        // (GGX bsdf_D problems on Linux).
        let mut math = vec!["-fno-trapping-math", "-fno-math-errno",
            "-fno-signed-zeros", "-ffp-contract=on", "-freciprocal-math"];
        if input.c_compiler_gnu {
            math.push("-fno-signaling-nans");
            math.push("-fno-rounding-math");
            if cfg.cxx_has_sse42 { math.push("-mfpmath=sse"); }
        }
        let joined = if input.win32 && compiler == Compiler::ClangCl {
            math.iter().map(|f| format!("/clang:{f}")).collect::<Vec<_>>().join(" ")
        } else { math.join(" ") };
        cfg.cxx_flags.push(' '); cfg.cxx_flags.push_str(&joined);
    }

    def(&mut cfg, "CCL_NAMESPACE_BEGIN=namespace ccl {");
    def(&mut cfg, "CCL_NAMESPACE_END=}");
    if input.debug { def(&mut cfg, "WITH_CYCLES_DEBUG"); }
    if input.standalone_gui { def(&mut cfg, "WITH_CYCLES_STANDALONE_GUI"); }
    if input.ptex { def(&mut cfg, "WITH_PTEX"); }
    if input.osl { def(&mut cfg, "WITH_OSL"); }
    if input.cuda || input.optix {
        def(&mut cfg, "WITH_CUDA");
        if input.cuda_dynload {
            cfg.include_directories.push("../../extern/cuew/include".into());
            def(&mut cfg, "WITH_CUDA_DYNLOAD");
        } else {
            cfg.system_include_directories.push(input.cuda_include.clone());
        }
    }
    if input.hip {
        def(&mut cfg, "WITH_HIP");
        if input.hiprt {
            cfg.include_directories.push(input.hiprt_include.clone());
            def(&mut cfg, "WITH_HIPRT");
        }
        if input.hip_dynload {
            cfg.include_directories.push("../../extern/hipew/include".into());
            def(&mut cfg, "WITH_HIP_DYNLOAD");
        }
    }
    if input.optix {
        if input.optix_found {
            def(&mut cfg, "WITH_OPTIX");
            cfg.system_include_directories.push(input.optix_include.clone());
        } else {
            cfg.warnings.push("OptiX not found; WITH_CYCLES_DEVICE_OPTIX disabled".into());
        }
    }
    if input.metal { def(&mut cfg, "WITH_METAL"); }
    if input.oneapi {
        def(&mut cfg, "WITH_ONEAPI");
        if input.oneapi_software_texturing {
            def(&mut cfg, "WITH_CYCLES_ONEAPI_SOFTWARE_TEXTURING");
        }
    }
    if input.embree {
        def(&mut cfg, "WITH_EMBREE");
        if input.oneapi && input.embree_sycl_support {
            if input.win32 && !input.embree_sycl_debug_lib_present {
                for config in ["Release", "RelWithDebInfo", "MinSizeRel"] {
                    cfg.config_definitions.push((config.into(), "WITH_EMBREE_GPU".into()));
                }
                if input.build_type == "Debug" || input.generator_multi_config {
                    cfg.messages.push(format!(
                        "The use of Embree GPU is disabled for the Debug configuration as embree{}_sycl_d.lib is not found.",
                        input.embree_major_version));
                }
            } else {
                def(&mut cfg, "WITH_EMBREE_GPU");
            }
        }
        cfg.definitions.push(format!("EMBREE_MAJOR_VERSION={}", input.embree_major_version));
    }
    if input.openimagedenoise { def(&mut cfg, "WITH_OPENIMAGEDENOISE"); }
    if input.dlss {
        if input.dlss_found { def(&mut cfg, "WITH_DLSS"); }
        else { cfg.warnings.push("DLSS not found; WITH_DLSS disabled".into()); }
    }
    if input.openvdb { def(&mut cfg, "WITH_OPENVDB"); }
    if input.nanovdb { def(&mut cfg, "WITH_NANOVDB"); }
    if input.opensubdiv { def(&mut cfg, "WITH_OPENSUBDIV"); }
    def(&mut cfg, "WITH_OCIO");
    if input.path_guiding {
        def(&mut cfg, "WITH_PATH_GUIDING");
        // Level 5: record + generate + store + train + query.
        def(&mut cfg, "PATH_GUIDING_LEVEL=5");
    }
    if input.debug_nan { def(&mut cfg, "WITH_CYCLES_DEBUG_NAN"); }
    if input.pugixml || input.oiio_pugixml_found {
        def(&mut cfg, "WITH_PUGIXML");
        if !input.oiio_pugixml_found || input.win32 {
            def(&mut cfg, "WITH_SYSTEM_PUGIXML");
        }
    }
    if input.usd { def(&mut cfg, "WITH_USD"); }
    if input.hydra_delegate && !input.usd {
        cfg.warnings.push("USD not found; WITH_CYCLES_HYDRA_RENDER_DELEGATE disabled".into());
    }
    if input.hydra_delegate && !input.with_blender && !input.standalone {
        cfg.install_path.push_str("/hdCycles/resources");
    }

    if cfg.with_cycles_blender {
        def(&mut cfg, "WITH_BLENDER_GUARDEDALLOC");
        cfg.subdirectories.push("blender");
    }
    cfg.subdirectories.extend(["app", "bvh", "device", "doc", "graph",
        "integrator", "kernel", "scene", "session", "subd", "util"]);
    if input.gtests { cfg.subdirectories.push("test"); }
    if input.hydra_delegate || (input.standalone && input.usd) {
        cfg.subdirectories.push("hydra");
    }
    if !input.with_blender {
        cfg.delayed_install_dir = Some(if input.standalone_repository {
            String::new()
        } else { "${CMAKE_BINARY_DIR}/bin".to_string() });
    }
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blender_install_and_subdirs() {
        let input = BuildInputs { with_blender: true, compiler: Some(Compiler::Gnu),
            c_compiler_gnu: true, probed_sse42: true, probed_avx2: true,
            probed_f16c: true, gtests: true, ..Default::default() };
        let cfg = configure(&input);
        assert_eq!(cfg.install_path, "scripts/addons_core/cycles");
        assert!(cfg.definitions.iter().any(|d| d == "WITH_KERNEL_AVX2"));
        assert!(cfg.cxx_flags.contains("-fno-trapping-math"));
        assert_eq!(cfg.subdirectories.first(), Some(&"blender"));
        assert!(cfg.subdirectories.contains(&"test"));
    }
    #[test]
    fn native_only_and_hydra_path() {
        let input = BuildInputs { native_only: true, march_native_supported: true,
            hydra_delegate: true, usd: true, install_prefix: "/opt/cycles".into(),
            ..Default::default() };
        let cfg = configure(&input);
        assert!(!cfg.cxx_has_sse42);
        assert!(cfg.cxx_flags.contains("-march=native"));
        assert_eq!(cfg.install_path, "/opt/cycles/hdCycles/resources");
        assert!(cfg.subdirectories.contains(&"hydra"));
    }
}
