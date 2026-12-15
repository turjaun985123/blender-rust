//! Rust port of `intern/cycles/cmake/external_libs.cmake` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/cmake/external_libs.cmake";
pub const ORIGINAL_LINES: u32 = 217;
pub const STATUS: &str = "written-partial: actual find_package/filesystem probes and ocloc execution omitted; option-gating, dynload forcing, version checks, ocloc path/env construction and three-stage validation decisions modelled over stand-ins";

/// Build options consulted by the external-library detection.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExternalLibOptions {
    pub with_cuda: bool,
    pub cuda_binaries: bool,
    pub cuda_dynload: bool,
    pub arm64: bool,
    pub with_hip: bool,
    pub hip_binaries: bool,
    pub with_hiprt: bool,
    pub hip_dynload: bool,
    pub with_metal: bool,
    pub with_oneapi: bool,
    pub oneapi_binaries: bool,
    pub embree_sycl_support: bool,
}

/// Detection outcomes fed in from the (omitted) filesystem probes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProbeResults {
    pub cuda_found: bool,
    pub hip_found: bool,
    pub hip_version_ok: bool,
    pub metal_library_found: bool,
    pub metal_function_stitching_header: bool,
    pub sycl_found: bool,
    pub sycl_version: (u32, u32),
    pub level_zero_found: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExternalLibState {
    pub cuda_dynload: bool,
    pub cuda_cudart_library: Option<&'static str>,
    pub hiprt_enabled: bool,
    pub hip_dynload: bool,
    pub metal_found: bool,
    pub oneapi_enabled: bool,
    pub actions: Vec<&'static str>,
}

/// CUDA: only probed when the device is on and binaries are built or
/// dynload is off; a found toolkit forces dynload on. ARM64 uses the
/// plain cudart name.
pub fn detect_cuda(options: &ExternalLibOptions, probes: &ProbeResults, state: &mut ExternalLibState) {
    if options.with_cuda && (options.cuda_binaries || !options.cuda_dynload) {
        if options.arm64 {
            state.cuda_cudart_library = Some("cudart");
        }
        state.actions.push("find_package(CUDA)");
        if probes.cuda_found && !options.cuda_dynload {
            state.cuda_dynload = true;
        }
    }
}

/// HIP/HIPRT: HIP 6.0+ probed for binaries; HIPRT follows HIP, and
/// dynload is forced on when off.
pub fn detect_hip(options: &ExternalLibOptions, probes: &ProbeResults, state: &mut ExternalLibState) {
    if options.with_hip && options.hip_binaries {
        state.actions.push("find_package(HIP 6.0.0)");
    }
    state.hiprt_enabled = options.with_hip && options.with_hiprt;
    if state.hiprt_enabled {
        state.actions.push("find_package(HIPRT)");
    }
    if !options.hip_dynload {
        state.hip_dynload = true;
    }
    let _ = probes;
}

/// Metal counts as found only with the function-stitching header.
pub fn detect_metal(options: &ExternalLibOptions, probes: &ProbeResults, state: &mut ExternalLibState) {
    if options.with_metal {
        state.actions.push("find_library(Metal)");
        state.metal_found = probes.metal_library_found && probes.metal_function_stitching_header;
    }
}

/// oneAPI needs SYCL >= 6.0 plus Level Zero, else it is switched off.
pub fn detect_oneapi(options: &ExternalLibOptions, probes: &ProbeResults, state: &mut ExternalLibState) {
    if options.with_oneapi || options.embree_sycl_support {
        state.actions.push("find_package(SYCL)");
        state.actions.push("find_package(LevelZero)");
    }
    state.oneapi_enabled = options.with_oneapi
        && probes.sycl_found
        && probes.sycl_version >= (6, 0)
        && probes.level_zero_found;
}

pub fn detect_all(options: &ExternalLibOptions, probes: &ProbeResults) -> ExternalLibState {
    let mut state = ExternalLibState {
        cuda_dynload: options.cuda_dynload,
        cuda_cudart_library: None,
        hiprt_enabled: false,
        hip_dynload: options.hip_dynload,
        metal_found: false,
        oneapi_enabled: false,
        actions: Vec::new(),
    };
    detect_cuda(options, probes, &mut state);
    detect_hip(options, probes, &mut state);
    detect_metal(options, probes, &mut state);
    detect_oneapi(options, probes, &mut state);
    state
}

/// ocloc binary path and library-path environment for oneAPI AOT
/// kernel compilation; Windows needs no environment prefix.
pub fn ocloc_paths(install_dir: &str, igc_dir: &str, windows: bool) -> (String, String) {
    if windows {
        (format!("{install_dir}/ocloc.exe"), String::new())
    } else {
        (
            format!("{install_dir}/bin/ocloc"),
            format!("{install_dir}/lib:{igc_dir}/lib"),
        )
    }
}

/// Three-stage ocloc validation: directory, binary, execution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OclocValidation {
    Found,
    DirectoryMissing,
    BinaryMissing,
    ExecutionFailed(i32),
}

pub fn validate_ocloc(dir_exists: bool, binary_exists: bool, help_exit_code: i32) -> OclocValidation {
    if !dir_exists {
        OclocValidation::DirectoryMissing
    } else if !binary_exists {
        OclocValidation::BinaryMissing
    } else if help_exit_code != 0 {
        OclocValidation::ExecutionFailed(help_exit_code)
    } else {
        OclocValidation::Found
    }
}

pub fn ocloc_missing_message(validation: OclocValidation, install_dir: &str, binary: &str) -> String {
    match validation {
        OclocValidation::Found => String::new(),
        OclocValidation::DirectoryMissing => {
            format!("oneAPI ocloc directory not found as {install_dir}.")
        }
        OclocValidation::BinaryMissing => format!(
            "oneAPI ocloc directory {install_dir} was found. However, the ocloc binary {binary} was not found."
        ),
        OclocValidation::ExecutionFailed(code) => format!(
            "oneAPI ocloc binary {binary} was found. However, it has failed to be executed with {code} return code."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detection_gating() {
        let options = ExternalLibOptions {
            with_cuda: true,
            cuda_binaries: true,
            arm64: true,
            with_hip: false,
            with_hiprt: true,
            with_metal: true,
            with_oneapi: true,
            ..Default::default()
        };
        let probes = ProbeResults {
            cuda_found: true,
            metal_library_found: true,
            metal_function_stitching_header: false,
            sycl_found: true,
            sycl_version: (5, 9),
            level_zero_found: true,
            ..Default::default()
        };
        let state = detect_all(&options, &probes);
        assert!(state.cuda_dynload);
        assert_eq!(state.cuda_cudart_library, Some("cudart"));
        assert!(!state.hiprt_enabled);
        assert!(state.hip_dynload);
        assert!(!state.metal_found);
        assert!(!state.oneapi_enabled);
    }
    #[test]
    fn ocloc_validation_stages() {
        assert_eq!(validate_ocloc(false, false, 0), OclocValidation::DirectoryMissing);
        assert_eq!(validate_ocloc(true, false, 0), OclocValidation::BinaryMissing);
        assert_eq!(validate_ocloc(true, true, 3), OclocValidation::ExecutionFailed(3));
        assert_eq!(validate_ocloc(true, true, 0), OclocValidation::Found);
        let (binary, env) = ocloc_paths("/opt/ocloc", "/opt/igc", false);
        assert_eq!(binary, "/opt/ocloc/bin/ocloc");
        assert_eq!(env, "/opt/ocloc/lib:/opt/igc/lib");
        assert!(ocloc_missing_message(OclocValidation::BinaryMissing, "/opt/ocloc", &binary)
            .contains("was not found"));
    }
}
