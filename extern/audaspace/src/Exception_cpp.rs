//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/Exception.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/Exception.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 110;

/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::fmt;
/// Base audaspace exception: message plus source file/line of the throw site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exception { message: String, file: String, line: i32 }
impl Exception {
    pub fn new(message: impl Into<String>, file: impl Into<String>, line: i32) -> Self {
        Self { message: message.into(), file: file.into(), line }
    }
    pub fn get_message(&self) -> &str { &self.message }
    pub fn get_file(&self) -> &str { &self.file }
    pub fn get_line(&self) -> i32 { self.line }
    /// Message with the throw location appended, for debug output.
    pub fn get_debug_message(&self) -> String {
        format!("{} ({}:{})", self.message, self.file, self.line)
    }
}
impl fmt::Display for Exception {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.message) }
}
impl std::error::Error for Exception {}
macro_rules! exception_kind {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name(pub Exception);
        impl $name {
            pub fn new(message: impl Into<String>, file: impl Into<String>, line: i32) -> Self {
                Self(Exception::new(message, file, line))
            }
            pub fn get_message(&self) -> &str { self.0.get_message() }
            pub fn get_debug_message(&self) -> String { self.0.get_debug_message() }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
        }
        impl std::error::Error for $name {}
        impl From<$name> for Exception { fn from(e: $name) -> Self { e.0 } }
    };
}
exception_kind!(FileException, "File could not be opened, read or written.");
exception_kind!(DeviceException, "Audio device could not be opened or used.");
exception_kind!(StateException, "Operation invalid for the object's current state.");
/// Convenience result type used across the port.
pub type AudResult<T> = Result<T, Exception>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn messages() {
        let e = FileException::new("no file", "File.cpp", 42);
        assert_eq!(e.get_message(), "no file");
        assert_eq!(e.get_debug_message(), "no file (File.cpp:42)");
        let base: Exception = e.into();
        assert_eq!(base.get_line(), 42);
    }
}
