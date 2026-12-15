//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/view_specific_look.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/view_specific_look.hh";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

/// Split `"<view> - <ui name>"`. Returns (matched, view, ui_name);
/// without a separator the whole name is the UI name.
pub fn split_view_specific_look(look_name: &str) -> (bool, &str, &str) {
    match look_name.find(" - ") {
        Some(pos) => (true, &look_name[..pos], &look_name[pos + 3..]),
        None => (false, "", look_name),
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn split() {
        assert_eq!(split_view_specific_look(""), (false, "", ""));
        assert_eq!(split_view_specific_look("Very Low Contrast"),
                   (false, "", "Very Low Contrast"));
        assert_eq!(split_view_specific_look("AgX - Punchy"), (true, "AgX", "Punchy"));
        assert_eq!(split_view_specific_look("AgX - Punchy - New"),
                   (true, "AgX", "Punchy - New"));
    }
}
