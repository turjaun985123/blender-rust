//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/error_handling.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/error_handling.hh";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";

pub const LOG_CATEGORY: &str = "color_management";
/// Format an OCIO exception/error for the color-management log.
pub fn format_exception(message: &str) -> String {
    format!("OpenColorIO Error: {message}") }
pub fn format_error(message: &str) -> String {
    format!("OpenColorIO Error: {message}") }
/// Collecting logger stand-in.
#[derive(Clone, Debug, Default)]
pub struct ErrorLog { pub messages: Vec<String> }
impl ErrorLog {
    pub fn report_exception(&mut self, message: &str) {
        self.messages.push(format_exception(message)); }
    pub fn report_error(&mut self, message: &str) {
        self.messages.push(format_error(message)); }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn formatting() {
        let mut log = ErrorLog::default();
        log.report_exception("bad config");
        log.report_error("missing");
        assert_eq!(log.messages[0], "OpenColorIO Error: bad config");
        assert_eq!(log.messages.len(), 2);
    }
}
