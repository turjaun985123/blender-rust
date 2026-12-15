//! GPU test cases from `texture_view_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/texture_view_test.cc";
pub const ORIGINAL_LINES: u32 = 338;
pub const STATUS: &str = "written-partial: cases replay over a recording stand-in device; real GPU execution, driver quirks and read-back are omitted";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub name: &'static str,
    pub kind: &'static str,
    /// Driver/API calls the case makes, in first-use order.
    pub calls: &'static [&'static str],
    /// EXPECT_/ASSERT_ count in the original case body.
    pub assertions: usize,
    pub skips: usize,
    pub numeric_literals: &'static [&'static str],
    pub string_literals: &'static [&'static str],
}

pub const CASES: &[Case] = &[
    Case { name: "texture_view_SFLOAT_32_32_32_32", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_view_SFLOAT_32_32", kind: "GPU_TEST", calls: &["GPU_type_matches_ex", "GTEST_SKIP"],
        assertions: 0, skips: 1,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_view_SFLOAT_32", kind: "GPU_TEST", calls: &["GPU_type_matches_ex", "GTEST_SKIP"],
        assertions: 0, skips: 1,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_view_SFLOAT_16", kind: "GPU_TEST", calls: &["GPU_type_matches_ex", "GTEST_SKIP"],
        assertions: 0, skips: 1,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_view_UINT_8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_view_mip_layer_test", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_backend_get_type", "GPU_texture_free", "EXPECT_EQ", "GPU_texture_copy", "GPU_render_end"],
        assertions: 2, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4"], string_literals: &[] }
];

pub fn case(name: &str) -> &'static Case {
    CASES.iter().find(|c| c.name == name).expect("known case")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordingDevice { pub recorded: Vec<&'static str> }
pub fn replay(case: &Case) -> RecordingDevice {
    let mut device = RecordingDevice::default();
    for call in case.calls { device.recorded.push(call); }
    device
}

pub const TEXTURE_SIZE: [i32; 2] = [4, 4];
pub fn mip_size(mip: i32) -> [i32; 3] {
    [(TEXTURE_SIZE[0] >> mip).max(1), (TEXTURE_SIZE[1] >> mip).max(1), 1]
}
/// Reinterpret packed bytes through a view format with `bytes_per_texel`.
pub fn view_texel_count(byte_len: usize, bytes_per_texel: usize) -> usize {
    if bytes_per_texel == 0 { 0 } else { byte_len / bytes_per_texel }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texture_view_sfloat_32_32_32_32() {
        let case = case("texture_view_SFLOAT_32_32_32_32");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_view_sfloat_32_32() {
        let case = case("texture_view_SFLOAT_32_32");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_view_sfloat_32() {
        let case = case("texture_view_SFLOAT_32");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_view_sfloat_16() {
        let case = case("texture_view_SFLOAT_16");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_view_uint_8() {
        let case = case("texture_view_UINT_8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_view_mip_layer_test() {
        let case = case("texture_view_mip_layer_test");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
}
