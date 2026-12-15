//! Rust port of upstream Blender test file `tests/python/modules/imbuf_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/modules/imbuf_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 101;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy image buffers and idiff binary omitted; format-skip and comparison modelled";

//! Image-buffer test base: format capability skips and idiff comparison.
use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub struct AbstractImBufTest { pub supported_formats: BTreeSet<&'static str> }
impl AbstractImBufTest {
    pub fn init(formats: &[&'static str]) -> Self {
        Self{supported_formats:formats.iter().copied().collect()}
    }
    pub fn set_up(&self) -> bool { !self.supported_formats.is_empty() }
    pub fn tear_down(&self) {}
    pub fn skip_if_format_missing(&self, format: &str) -> Result<(), String> {
        if self.supported_formats.contains(format) { Ok(()) }
        else { Err(format!("format {format} not supported, skipping")) }
    }
    pub fn call_idiff(&self, reference: &[u8], output: &[u8], tolerance: u8) -> bool {
        reference.len() == output.len()
            && reference.iter().zip(output).all(|(a, b)| a.abs_diff(*b) <= tolerance)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn format_skip_logic() {
        let test = AbstractImBufTest::init(&["PNG", "OPENEXR", "JPEG"]);
        assert!(test.set_up());
        assert!(test.skip_if_format_missing("PNG").is_ok());
        assert!(test.skip_if_format_missing("TIFF").is_err());
        test.tear_down();
    }
    #[test] fn idiff_tolerance() {
        let test = AbstractImBufTest::init(&["PNG"]);
        assert!(test.call_idiff(&[10, 20], &[11, 19], 1));
        assert!(!test.call_idiff(&[10, 20], &[11, 30], 1));
        assert!(!test.call_idiff(&[10], &[10, 20], 1));
    }
}
