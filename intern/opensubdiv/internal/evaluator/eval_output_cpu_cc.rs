//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/eval_output_cpu.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/eval_output_cpu.cc";
pub const ORIGINAL_LINES: u32 = 9;
pub const STATUS: &str = "written";

//! Original is an empty blender::opensubdiv namespace block (license
//! header only); CpuEvalOutput is header-only.

pub const NAMESPACE: &str = "blender::opensubdiv";

#[cfg(test)]
mod tests {
    #[test]
    fn namespace_name() { assert_eq!(super::NAMESPACE, "blender::opensubdiv"); }
}
