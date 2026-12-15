//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader_log.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader_log.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

//! Shader compiler log parser declaration. Metal/MSL diagnostics arrive
//! as `file:line:col: severity: message` lines; the parser state tracks
//! whether the error came from generated wrapper code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuLogSeverity { Note, Warning, Error }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuLogItem {
    pub line: i32, pub column: i32,
    pub severity: Option<GpuLogSeverity>,
    pub message: String,
}
#[derive(Clone, Debug, Default)]
pub struct MtlLogParser {
    pub wrapper_error: bool,
    pub parsed_error: bool,
}
impl MtlLogParser {
    pub fn new() -> Self { Self::default() }
    pub fn reset(&mut self) { self.wrapper_error = false; self.parsed_error = false; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults() {
        let mut p = MtlLogParser::new();
        assert!(!p.wrapper_error && !p.parsed_error);
        p.parsed_error = true; p.reset(); assert!(!p.parsed_error);
        assert_eq!(GpuLogItem::default().line, 0);
    }
}
