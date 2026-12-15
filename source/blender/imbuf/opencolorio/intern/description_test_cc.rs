//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/description_test.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/description_test.cc";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

pub fn cleanup_description(description: &str) -> String {
    description.trim_matches(|c| c == '\r' || c == '\n')
        .chars().map(|c| if c == '\r' || c == '\n' { ' ' } else { c }).collect()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn ocio_description_cleanup() {
        assert_eq!(cleanup_description(""), "");
        assert_eq!(cleanup_description("\n\rfoo\r\n"), "foo");
        assert_eq!(cleanup_description("\n\rfoo\r\nbar\r\n"), "foo  bar");
    }
}
