//! Rust port of `intern/cycles/integrator/CMakeLists.txt`: build
//! descriptor for the cycles_integrator library (sources, headers, libs).
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

pub const LIBRARY: &str = "cycles_integrator";
pub const INCLUDE_DIRS: &[&str] = &[".."];
pub const SOURCES: &[&str] = &[
    "adaptive_sampling.cpp", "denoiser.cpp", "denoiser_dlss.cpp",
    "denoiser_gpu.cpp", "denoiser_oidn.cpp", "denoiser_oidn_base.cpp",
    "denoiser_oidn_gpu.cpp", "denoiser_optix.cpp", "path_trace.cpp",
    "tile.cpp", "pass_accessor.cpp", "pass_accessor_cpu.cpp",
    "pass_accessor_gpu.cpp", "path_trace_display.cpp", "path_trace_tile.cpp",
    "path_trace_work.cpp", "path_trace_work_cpu.cpp",
    "path_trace_work_gpu.cpp", "render_scheduler.cpp", "shader_eval.cpp",
    "work_balancer.cpp", "work_tile_scheduler.cpp",
];
pub const HEADERS: &[&str] = &[
    "adaptive_sampling.h", "denoiser.h", "denoiser_dlss.h", "denoiser_gpu.h",
    "denoiser_oidn.h", "denoiser_oidn_base.h", "denoiser_oidn_gpu.h",
    "denoiser_optix.h", "guiding.h", "path_trace.h", "tile.h",
    "pass_accessor.h", "pass_accessor_cpu.h", "pass_accessor_gpu.h",
    "path_trace_display.h", "path_trace_tile.h", "path_trace_work.h",
    "path_trace_work_cpu.h", "path_trace_work_gpu.h", "render_scheduler.h",
    "shader_eval.h", "work_balancer.h", "work_tile_scheduler.h",
];
/// (visibility, library) link entries in declaration order.
pub const LIBS: &[(&str, &str)] = &[
    ("PUBLIC", "cycles_device"),
    // RenderBuffers access; cyclic dependency noted upstream.
    ("PUBLIC", "cycles_session"),
    ("PUBLIC", "cycles_util"),
    ("PRIVATE", "bf::dependencies::optional::openimagedenoise"),
    ("PRIVATE", "bf::dependencies::optional::openpgl"),
];
/// System include dirs are added only for DLSS builds.
pub fn system_include_dirs(with_dlss: bool) -> Vec<&'static str> {
    if with_dlss { vec!["${DLSS_INCLUDE_DIR}"] } else { Vec::new() }
}
pub fn has_source(name: &str) -> bool { SOURCES.contains(&name) }
pub fn has_header(name: &str) -> bool { HEADERS.contains(&name) }
/// Every .cpp except the header-less units has a matching header stem.
pub fn header_for_source(source: &str) -> Option<String> {
    let stem = source.strip_suffix(".cpp")?;
    let header = format!("{stem}.h");
    if HEADERS.contains(&header.as_str()) { Some(header) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_shape() {
        assert_eq!(SOURCES.len(), 22);
        assert_eq!(HEADERS.len(), 22);
        assert!(has_source("denoiser_oidn.cpp"));
        assert_eq!(header_for_source("pass_accessor.cpp").as_deref(),
                   Some("pass_accessor.h"));
        assert_eq!(header_for_source("tile.cpp").as_deref(), Some("tile.h"));
        assert!(system_include_dirs(false).is_empty());
        assert_eq!(system_include_dirs(true), ["${DLSS_INCLUDE_DIR}"]);
        assert!(LIBS.iter().any(|(v, l)| *v == "PUBLIC" && *l == "cycles_session"));
    }
}
