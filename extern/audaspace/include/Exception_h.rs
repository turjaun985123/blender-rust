//! Audaspace exception hierarchy: Exception, File/Device/State exceptions.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/include/Exception.h` (185 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/Exception.h";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written";

use std::fmt;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExceptionKind { General, File, Device, State }
impl ExceptionKind {
    pub fn name(self) -> &'static str {
        match self { Self::General => "Exception", Self::File => "FileException",
                     Self::Device => "DeviceException", Self::State => "StateException" }
    }
}
/// Base exception carrying message plus throw-site file/line (AUD_THROW).
#[derive(Debug, Clone, PartialEq)]
pub struct AudException {
    pub kind: ExceptionKind,
    message: String,
    file: String,
    line: i32,
}
impl AudException {
    pub fn new(kind: ExceptionKind, message: impl Into<String>, file: impl Into<String>, line: i32) -> Self {
        Self { kind, message: message.into(), file: file.into(), line }
    }
    /// what(): the bare message.
    pub fn what(&self) -> &str { &self.message }
    pub fn message(&self) -> &str { &self.message }
    pub fn file(&self) -> &str { &self.file }
    pub fn line(&self) -> i32 { self.line }
    /// getDebugMessage(): message plus file and line for debugging.
    pub fn debug_message(&self) -> String {
        format!("{}: {} ({}:{})", self.kind.name(), self.message, self.file, self.line)
    }
    pub fn is_file(&self) -> bool { self.kind == ExceptionKind::File }
    pub fn is_device(&self) -> bool { self.kind == ExceptionKind::Device }
    pub fn is_state(&self) -> bool { self.kind == ExceptionKind::State }
}
impl fmt::Display for AudException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.message) }
}
impl std::error::Error for AudException {}
/// AUD_THROW(exception, message) equivalent capturing the call site.
#[macro_export]
macro_rules! aud_throw {
    ($kind:expr, $message:expr) => {
        AudException::new($kind, $message, file!(), line!() as i32)
    };
}
pub type AudResult<T> = Result<T, AudException>;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn exception_fields() {
        let e = AudException::new(ExceptionKind::File, "unknown codec", "File.cpp", 42);
        assert_eq!(e.what(), "unknown codec");
        assert!(e.is_file());
        assert_eq!(e.debug_message(), "FileException: unknown codec (File.cpp:42)");
        assert_eq!(format!("{e}"), "unknown codec");
    }
}
