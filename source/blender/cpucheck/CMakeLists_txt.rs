//! Rust port of upstream Blender file `source/blender/cpucheck/CMakeLists.txt` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/cpucheck/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: CMake execution recorded as build plan; SIMD flags must be stripped";


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlan {
    pub target: &'static str,
    pub kind: &'static str,
    pub src: Vec<&'static str>,
    pub strip_simd_flags: bool,
    pub link_libs: Vec<&'static str>,
    pub public_definitions: Vec<&'static str>,
    pub runtime_output_dir: String,
    pub library_output_dir: String,
}

/// The check runs on CPUs that may lack SSE4.2, so it must not be built with it.
pub fn build_plan(compiler_simd_flags: Option<&str>, win32: bool, binary_dir: &str) -> BuildPlan {
    let sub = if win32 { "" } else { "lib/" };
    let out = format!("{binary_dir}/bin/{sub}");
    BuildPlan {
        target: "blender_cpu_check", kind: "SHARED", src: vec!["cpu_check.cc"],
        strip_simd_flags: compiler_simd_flags.is_some_and(|f| !f.is_empty()),
        link_libs: vec!["${PLATFORM_LINKLIBS}"],
        public_definitions: vec!["WITH_CPU_CHECK"],
        runtime_output_dir: out.clone(), library_output_dir: out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plan() {
        let p = build_plan(Some("-msse4.2"), false, "/b");
        assert!(p.strip_simd_flags);
        assert_eq!(p.library_output_dir, "/b/bin/lib/");
        assert_eq!(build_plan(None, true, "/b").runtime_output_dir, "/b/bin/");
    }
}
