//! Rust port of `intern/cycles/hydra/file_reader.h`: one static entry point
//! that reads a USD file into an existing Cycles session via Hydra.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/file_reader.h";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial: Session type is a stand-in";

/// Default for the `use_camera` argument.
pub const DEFAULT_USE_CAMERA: bool = true;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadRequest {
    pub filepath: String,
    pub use_camera: bool,
}
impl ReadRequest {
    pub fn new(filepath: impl Into<String>) -> Self {
        Self { filepath: filepath.into(), use_camera: DEFAULT_USE_CAMERA }
    }
    pub fn with_camera(mut self, use_camera: bool) -> Self { self.use_camera = use_camera; self }
    pub fn is_valid(&self) -> bool { !self.filepath.is_empty() }
}

/// Marker type mirroring the all-static C++ class.
pub struct HdCyclesFileReader;
impl HdCyclesFileReader {
    pub fn request(filepath: impl Into<String>, use_camera: bool) -> ReadRequest {
        ReadRequest::new(filepath).with_camera(use_camera)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_defaults_on() {
        assert!(ReadRequest::new("scene.usd").use_camera);
        assert!(!HdCyclesFileReader::request("scene.usd", false).use_camera);
        assert!(!ReadRequest::new("").is_valid());
    }
}
