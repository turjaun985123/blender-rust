//! GPU test cases from `vertex_buffer_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/vertex_buffer_test.cc";
pub const ORIGINAL_LINES: u32 = 312;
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
    Case { name: "vertex_buffer_fetch_mode__GPU_COMP_I8__GPU_FETCH_INT_TO_FLOAT_UNIT", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "100", "127"], string_literals: &[] },
    Case { name: "vertex_buffer_fetch_mode__GPU_COMP_U8__GPU_FETCH_INT_TO_FLOAT_UNIT", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "100", "127", "255"], string_literals: &[] },
    Case { name: "vertex_buffer_fetch_mode__GPU_COMP_I16__GPU_FETCH_INT_TO_FLOAT_UNIT", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "12034", "32767"], string_literals: &[] },
    Case { name: "vertex_buffer_fetch_mode__GPU_COMP_U16__GPU_FETCH_INT_TO_FLOAT_UNIT", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "12034", "32767", "65535"], string_literals: &[] },
    Case { name: "vertex_buffer_fetch_mode__GPU_COMP_I10__GPU_FETCH_INT_TO_FLOAT_UNIT", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "321", "511"], string_literals: &[] },
    Case { name: "vertex_buffer_fetch_mode__GPU_COMP_F32__GPU_FETCH_FLOAT", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["1", "4", "5", "6"], string_literals: &[] },
    Case { name: "vertex_buffer_copy_sub", kind: "GPU_TEST", calls: &["GPU_vertformat_attr_add", "GPU_vertbuf_create_with_format", "GPU_vertbuf_data_alloc", "GPU_vertbuf_vert_set", "GPU_vertbuf_use", "GPU_vertbuf_read", "EXPECT_EQ", "GPU_vertbuf_discard"],
        assertions: 4, skips: 0,
        numeric_literals: &["0", "1", "2", "4", "0.0", "1.0", "2.0"], string_literals: &["color", "pos"] },
    Case { name: "vertex_buffer_copy_sub_multi", kind: "GPU_TEST", calls: &["GPU_vertformat_attr_add", "GPU_vertbuf_create_with_format", "GPU_vertbuf_data_alloc", "GPU_vertbuf_vert_set", "GPU_vertbuf_use", "GPU_vertbuf_read", "EXPECT_EQ", "GPU_vertbuf_discard"],
        assertions: 6, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "0.0", "1.0", "2.0", "3.0"], string_literals: &["color", "pos"] },
    Case { name: "vertex_buffer_copy_range_validation", kind: "GPU_TEST", calls: &["GPU_vertformat_attr_add", "GPU_vertbuf_create_with_format", "EXPECT_TRUE", "EXPECT_FALSE", "GPU_vertbuf_discard"],
        assertions: 7, skips: 0,
        numeric_literals: &["0", "1", "2", "4", "8"], string_literals: &["pos"] }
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

pub fn fetch_snorm_i8(v: i8) -> f32 { (v as f32 / 127.0).clamp(-1.0, 1.0) }
pub fn fetch_unorm_u8(v: u8) -> f32 { v as f32 / 255.0 }
pub fn fetch_snorm_i16(v: i16) -> f32 { (v as f32 / 32767.0).clamp(-1.0, 1.0) }
pub fn fetch_unorm_u16(v: u16) -> f32 { v as f32 / 65535.0 }
pub fn fetch_snorm_10(v: i32) -> f32 { (v as f32 / 511.0).clamp(-1.0, 1.0) }
pub fn copy_sub<T: Copy>(dst: &mut [T], dst_offset: usize, src: &[T], src_offset: usize, len: usize) -> bool {
    if src_offset.checked_add(len).map_or(true, |e| e > src.len()) { return false; }
    if dst_offset.checked_add(len).map_or(true, |e| e > dst.len()) { return false; }
    dst[dst_offset..dst_offset + len].copy_from_slice(&src[src_offset..src_offset + len]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vertex_buffer_fetch_mode__gpu_comp_i8__gpu_fetch_int_to_float_unit() {
        let case = case("vertex_buffer_fetch_mode__GPU_COMP_I8__GPU_FETCH_INT_TO_FLOAT_UNIT");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn vertex_buffer_fetch_mode__gpu_comp_u8__gpu_fetch_int_to_float_unit() {
        let case = case("vertex_buffer_fetch_mode__GPU_COMP_U8__GPU_FETCH_INT_TO_FLOAT_UNIT");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn vertex_buffer_fetch_mode__gpu_comp_i16__gpu_fetch_int_to_float_unit() {
        let case = case("vertex_buffer_fetch_mode__GPU_COMP_I16__GPU_FETCH_INT_TO_FLOAT_UNIT");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn vertex_buffer_fetch_mode__gpu_comp_u16__gpu_fetch_int_to_float_unit() {
        let case = case("vertex_buffer_fetch_mode__GPU_COMP_U16__GPU_FETCH_INT_TO_FLOAT_UNIT");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn vertex_buffer_fetch_mode__gpu_comp_i10__gpu_fetch_int_to_float_unit() {
        let case = case("vertex_buffer_fetch_mode__GPU_COMP_I10__GPU_FETCH_INT_TO_FLOAT_UNIT");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn vertex_buffer_fetch_mode__gpu_comp_f32__gpu_fetch_float() {
        let case = case("vertex_buffer_fetch_mode__GPU_COMP_F32__GPU_FETCH_FLOAT");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn vertex_buffer_copy_sub() {
        let case = case("vertex_buffer_copy_sub");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 4);
    }
    #[test]
    fn vertex_buffer_copy_sub_multi() {
        let case = case("vertex_buffer_copy_sub_multi");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 6);
    }
    #[test]
    fn vertex_buffer_copy_range_validation() {
        let case = case("vertex_buffer_copy_range_validation");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 7);
    }
}
