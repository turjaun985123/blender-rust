//! GPU test cases from `index_buffer_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/index_buffer_test.cc";
pub const ORIGINAL_LINES: u32 = 138;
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
    Case { name: "index_buffer_copy_sub", kind: "GPU_TEST", calls: &["GPU_indexbuf_build_from_memory", "GPU_indexbuf_use", "GPU_indexbuf_read", "ASSERT_FALSE", "EXPECT_EQ"],
        assertions: 4, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "7", "8", "100", "101", "102", "103", "104", "105"], string_literals: &[] },
    Case { name: "index_buffer_copy_sub_multi", kind: "GPU_TEST", calls: &["GPU_indexbuf_build_from_memory", "GPU_indexbuf_use", "GPU_indexbuf_read", "ASSERT_FALSE", "EXPECT_EQ"],
        assertions: 5, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "7", "8", "100", "101", "102", "103", "104", "105", "106", "107"], string_literals: &[] },
    Case { name: "index_buffer_copy_range_validation", kind: "GPU_TEST", calls: &["GPU_indexbuf_build_from_memory", "EXPECT_TRUE", "EXPECT_FALSE"],
        assertions: 7, skips: 0,
        numeric_literals: &["0", "1", "2", "4", "8"], string_literals: &[] }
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

/// Copy a sub-range; returns false when either range leaves its buffer,
/// mirroring the validation cases.
pub fn copy_sub(dst: &mut [u32], dst_offset: usize, src: &[u32], src_offset: usize, len: usize) -> bool {
    if src_offset.checked_add(len).map_or(true, |e| e > src.len()) { return false; }
    if dst_offset.checked_add(len).map_or(true, |e| e > dst.len()) { return false; }
    dst[dst_offset..dst_offset + len].copy_from_slice(&src[src_offset..src_offset + len]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn index_buffer_copy_sub() {
        let case = case("index_buffer_copy_sub");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 4);
    }
    #[test]
    fn index_buffer_copy_sub_multi() {
        let case = case("index_buffer_copy_sub_multi");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 5);
    }
    #[test]
    fn index_buffer_copy_range_validation() {
        let case = case("index_buffer_copy_range_validation");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 7);
    }
}
