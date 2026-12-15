//! Rust port of `intern/cycles/device/CMakeLists.txt` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 253;
pub const STATUS: &str = "written";

/// Source groups of the cycles_device library, as descriptor lists.
pub const SRC_BASE: &[&str] = &[
    "device.cpp", "denoise.cpp", "graphics_interop.cpp", "kernel.cpp", "memory.cpp", "queue.cpp",
];
pub const SRC_CPU: &[&str] = &[
    "cpu/device.cpp", "cpu/device.h", "cpu/device_impl.cpp", "cpu/device_impl.h",
    "cpu/kernel.cpp", "cpu/kernel.h", "cpu/kernel_function.h",
];
pub const SRC_CUDA: &[&str] = &[
    "cuda/device.cpp", "cuda/device.h", "cuda/device_impl.cpp", "cuda/device_impl.h",
    "cuda/graphics_interop.cpp", "cuda/graphics_interop.h", "cuda/kernel.cpp", "cuda/kernel.h",
    "cuda/queue.cpp", "cuda/queue.h", "cuda/util.cpp", "cuda/util.h",
];
pub const SRC_HIP: &[&str] = &[
    "hip/device.cpp", "hip/device.h", "hip/device_impl.cpp", "hip/device_impl.h",
    "hip/graphics_interop.cpp", "hip/graphics_interop.h", "hip/kernel.cpp", "hip/kernel.h",
    "hip/queue.cpp", "hip/queue.h", "hip/util.cpp", "hip/util.h",
];
pub const SRC_HIPRT: &[&str] = &[
    "hiprt/device_impl.cpp", "hiprt/device_impl.h", "hiprt/queue.cpp", "hiprt/queue.h",
];
pub const SRC_ONEAPI: &[&str] = &[
    "oneapi/device_impl.cpp", "oneapi/device_impl.h", "oneapi/device.cpp", "oneapi/device.h",
    "oneapi/graphics_interop.cpp", "oneapi/graphics_interop.h", "oneapi/queue.cpp",
    "oneapi/queue.h",
];
pub const SRC_DUMMY: &[&str] = &["dummy/device.cpp", "dummy/device.h"];
pub const SRC_MULTI: &[&str] = &["multi/device.cpp", "multi/device.h"];
pub const SRC_METAL: &[&str] = &[
    "metal/bvh.mm", "metal/bvh.h", "metal/device.mm", "metal/device.h",
    "metal/device_impl.mm", "metal/device_impl.h", "metal/graphics_interop.mm",
    "metal/graphics_interop.h", "metal/kernel.mm", "metal/kernel.h", "metal/queue.mm",
    "metal/queue.h", "metal/util.mm", "metal/util.h",
];
pub const SRC_OPTIX: &[&str] = &[
    "optix/device.cpp", "optix/device.h", "optix/device_impl.cpp", "optix/device_impl.h",
    "optix/queue.cpp", "optix/queue.h", "optix/util.h",
];
pub const SRC_HEADERS: &[&str] = &[
    "device.h", "denoise.h", "graphics_interop.h", "memory.h", "kernel.h", "queue.h",
];

/// IDE source groups in declaration order.
pub const SOURCE_GROUPS: &[(&str, &[&str])] = &[
    ("cpu", SRC_CPU),
    ("cuda", SRC_CUDA),
    ("dummy", SRC_DUMMY),
    ("hip", SRC_HIP),
    ("hiprt", SRC_HIPRT),
    ("multi", SRC_MULTI),
    ("metal", SRC_METAL),
    ("optix", SRC_OPTIX),
    ("oneapi", SRC_ONEAPI),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeviceBuildOptions {
    pub with_optix: bool,
    pub with_cuda: bool,
    pub cuda_dynload: bool,
    pub with_hip: bool,
    pub hip_dynload: bool,
    pub with_hiprt: bool,
    pub with_metal: bool,
    pub with_oneapi: bool,
    pub oneapi_binaries: bool,
    pub windows: bool,
    pub sycl_unmap_supported: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceLibrary {
    pub sources: Vec<&'static str>,
    pub libraries: Vec<String>,
    pub definitions: Vec<String>,
    pub system_includes: Vec<&'static str>,
    pub dependencies: Vec<&'static str>,
    pub warnings: Vec<String>,
    pub oneapi_compile_definitions: Vec<&'static str>,
}

/// Assemble the cycles_device target: base+cpu+cuda+hip+hiprt+dummy+
/// multi+optix+headers always, metal/oneapi sources only when their
/// device is enabled, plus conditional link libraries/definitions.
pub fn assemble_device_library(options: &DeviceBuildOptions) -> DeviceLibrary {
    let mut definitions = Vec::new();
    if options.with_optix || options.with_cuda {
        if !options.cuda_dynload {
            definitions.push("CYCLES_CUDA_NVCC_EXECUTABLE".to_string());
        }
        definitions.push("CYCLES_RUNTIME_OPTIX_ROOT_DIR".to_string());
    }
    let mut sources: Vec<&'static str> = Vec::new();
    for group in [SRC_BASE, SRC_CPU, SRC_CUDA, SRC_HIP, SRC_HIPRT, SRC_DUMMY, SRC_MULTI, SRC_OPTIX, SRC_HEADERS] {
        sources.extend_from_slice(group);
    }
    let mut libraries: Vec<String> = [
        "PUBLIC cycles_kernel",
        "PUBLIC cycles_util",
        "PRIVATE bf::dependencies::optional::openimagedenoise",
        "PRIVATE bf::dependencies::optional::osl",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if options.with_optix || options.with_cuda {
        libraries.push(
            if options.cuda_dynload { "PRIVATE extern_cuew" } else { "PRIVATE CUDA_CUDA_LIBRARY" }
                .to_string(),
        );
    }
    if options.with_hip && options.hip_dynload {
        libraries.push("PRIVATE extern_hipew".to_string());
    }
    if options.with_hiprt {
        libraries.push("HIPRT_LIBRARIES".to_string());
    }
    if options.with_metal {
        libraries.push("PRIVATE METAL_LIBRARY".to_string());
        sources.extend_from_slice(SRC_METAL);
    }
    let mut system_includes = Vec::new();
    let mut dependencies = Vec::new();
    let mut warnings = Vec::new();
    let mut oneapi_compile_definitions = Vec::new();
    if options.with_oneapi {
        libraries.push(format!("PRIVATE {}", oneapi_kernel_library(options)));
        libraries.push("SYCL_LIBRARIES".to_string());
        sources.extend_from_slice(SRC_ONEAPI);
        system_includes.push("SYCL_INCLUDE_DIR");
        dependencies.push("cycles_kernel_oneapi");
        if options.sycl_unmap_supported {
            oneapi_compile_definitions.push("SYCL_LINEAR_MEMORY_INTEROP_AVAILABLE");
        } else {
            warnings.push(
                "SYCL lacks unmap_external_linear_memory; upgrade oneAPI/DPC++ for Vulkan-oneAPI interop"
                    .to_string(),
            );
        }
    }
    DeviceLibrary {
        sources,
        libraries,
        definitions,
        system_includes,
        dependencies,
        warnings,
        oneapi_compile_definitions,
    }
}

/// oneAPI kernel library file name: _aot for prebuilt binaries, _jit
/// otherwise; .lib on Windows, lib*.so elsewhere.
pub fn oneapi_kernel_library(options: &DeviceBuildOptions) -> String {
    let suffix = if options.oneapi_binaries { "_aot" } else { "_jit" };
    if options.windows {
        format!("cycles_kernel_oneapi{suffix}.lib")
    } else {
        format!("libcycles_kernel_oneapi{suffix}.so")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base_assembly_without_optional_devices() {
        let lib = assemble_device_library(&DeviceBuildOptions::default());
        assert!(lib.sources.contains(&"device.cpp"));
        assert!(!lib.sources.iter().any(|s| s.starts_with("metal/")));
        assert!(!lib.sources.iter().any(|s| s.starts_with("oneapi/")));
        assert!(lib.definitions.is_empty());
    }
    #[test]
    fn cuda_metal_oneapi_branches() {
        let options = DeviceBuildOptions {
            with_cuda: true,
            cuda_dynload: false,
            with_metal: true,
            with_oneapi: true,
            oneapi_binaries: true,
            sycl_unmap_supported: false,
            ..Default::default()
        };
        let lib = assemble_device_library(&options);
        assert!(lib.definitions.iter().any(|d| d == "CYCLES_CUDA_NVCC_EXECUTABLE"));
        assert!(lib.sources.iter().any(|s| s.starts_with("metal/")));
        assert!(lib.libraries.iter().any(|l| l.contains("libcycles_kernel_oneapi_aot.so")));
        assert_eq!(lib.warnings.len(), 1);
        assert_eq!(lib.dependencies, vec!["cycles_kernel_oneapi"]);
        assert_eq!(SOURCE_GROUPS.len(), 9);
    }
}
