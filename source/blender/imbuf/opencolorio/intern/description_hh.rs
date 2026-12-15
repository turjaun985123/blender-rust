//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/description.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/description.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

/// Trim leading/trailing CR/LF, then replace remaining CR/LF with spaces.
pub fn cleanup_description(description: &str) -> String {
    if description.is_empty() { return String::new(); }
    description.trim_matches(|c| c == '\r' || c == '\n')
        .chars()
        .map(|c| if c == '\r' || c == '\n' { ' ' } else { c })
        .collect()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn cleanup() {
        assert_eq!(cleanup_description(""), "");
        assert_eq!(cleanup_description("\n\rfoo\r\n"), "foo");
        assert_eq!(cleanup_description("\n\rfoo\r\nbar\r\n"), "foo  bar");
    }
}
