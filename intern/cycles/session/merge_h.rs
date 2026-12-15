//! Rust equivalent of upstream `intern/cycles/session/merge.h`.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/merge.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";
#[derive(Debug, Default)]
pub struct ImageMerger { pub error: String, pub input: Vec<String>, pub output: String }
impl ImageMerger {
    pub fn new() -> Self { Self::default() }
    pub fn validate(&mut self) -> bool {
        if self.input.is_empty() { self.error = "No input images to merge".into(); return false; }
        if self.output.is_empty() { self.error = "No output filepath".into(); return false; }
        self.error.clear(); true
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn validate_inputs() {
        let mut m = ImageMerger::new(); assert!(!m.validate());
        m.input.push("a.exr".into()); m.output = "out.exr".into(); assert!(m.validate());
    }
}
