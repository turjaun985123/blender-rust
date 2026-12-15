//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_view.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_view.cc";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

/// Peak nits heuristic from the view name: "- SDR" is 100, otherwise a
/// trailing "<number> nits" is parsed.
pub fn max_nits_from_name(name: &str) -> i32 {
    if name.ends_with(" - SDR") { return 100; }
    let Some(pos) = name.find(" nits") else { return 0; };
    let digits: String = name[..pos].chars().rev()
        .take_while(|c| c.is_ascii_digit()).collect::<String>()
        .chars().rev().collect();
    let value: i32 = digits.parse().unwrap_or(0);
    if value > 0 { value } else { 0 }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn nits() {
        assert_eq!(max_nits_from_name("AgX - SDR"), 100);
        assert_eq!(max_nits_from_name("HDR 1000 nits"), 1000);
        assert_eq!(max_nits_from_name("Standard"), 0);
        assert_eq!(max_nits_from_name("nits"), 0);
    }
}
