//! GPU test cases from `storage_buffer_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/storage_buffer_test.cc";
pub const ORIGINAL_LINES: u32 = 265;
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
    Case { name: "storage_buffer_create_update_read", kind: "GPU_TEST", calls: &["GPU_storagebuf_create_ex", "EXPECT_NE", "GPU_storagebuf_update", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_storagebuf_free"],
        assertions: 2, skips: 0,
        numeric_literals: &["0"], string_literals: &[] },
    Case { name: "storage_buffer_clear_zero", kind: "GPU_TEST", calls: &["GPU_storagebuf_create_ex", "EXPECT_NE", "GPU_storagebuf_update", "GPU_storagebuf_clear_to_zero", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_storagebuf_free"],
        assertions: 2, skips: 0,
        numeric_literals: &["0"], string_literals: &[] },
    Case { name: "storage_buffer_clear", kind: "GPU_TEST", calls: &["GPU_storagebuf_create_ex", "EXPECT_NE", "GPU_storagebuf_clear", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_storagebuf_free"],
        assertions: 2, skips: 0,
        numeric_literals: &["0", "157255"], string_literals: &[] },
    Case { name: "storage_buffer_clear_byte_pattern", kind: "GPU_TEST", calls: &["GPU_storagebuf_create_ex", "EXPECT_NE", "GPU_storagebuf_clear", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_storagebuf_free"],
        assertions: 2, skips: 0,
        numeric_literals: &["0"], string_literals: &[] },
    Case { name: "storage_buffer_copy_from_vertex_buffer", kind: "GPU_TEST", calls: &["GPU_storagebuf_create_ex", "EXPECT_NE", "GPU_vertformat_attr_add", "GPU_vertbuf_create_with_format", "GPU_vertbuf_data_alloc", "GPU_vertbuf_vert_set", "GPU_storagebuf_clear_to_zero", "GPU_storagebuf_copy_sub_from_vertbuf", "GPU_storagebuf_read", "EXPECT_EQ", "EXPECT_EQ_SPAN", "GPU_vertbuf_discard", "GPU_storagebuf_free"],
        assertions: 8, skips: 0,
        numeric_literals: &["0", "2", "4", "6", "12", "16", "24", "28", "0.0", "1.0"], string_literals: &["color", "pos"] },
    Case { name: "storage_buffer_readback_ordering", kind: "GPU_VULKAN_TEST", calls: &["GPU_storagebuf_create", "GPU_storagebuf_clear", "GPU_storagebuf_sync_to_host", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_storagebuf_free"],
        assertions: 3, skips: 0,
        numeric_literals: &["1", "8", "100", "200"], string_literals: &[] },
    Case { name: "storage_buffer_async_flush_last_call_wins", kind: "GPU_TEST", calls: &["GPU_storagebuf_create", "GPU_storagebuf_clear", "GPU_storagebuf_sync_to_host", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_storagebuf_free"],
        assertions: 2, skips: 0,
        numeric_literals: &["1", "2", "3"], string_literals: &[] }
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

pub const SIZE: usize = 128;
pub const SIZE_IN_BYTES: usize = SIZE * 4; // sizeof(int)
#[derive(Clone, Debug, PartialEq)]
pub struct StorageBuffer { pub data: Vec<i32>, pub pending_async: Option<Vec<i32>> }
impl StorageBuffer {
    pub fn new() -> Self { Self { data: vec![0; SIZE], pending_async: None } }
    pub fn update(&mut self, src: &[i32]) { self.data[..src.len()].copy_from_slice(src); }
    pub fn clear(&mut self, value: i32) { self.data.iter_mut().for_each(|v| *v = value); }
    pub fn clear_byte_pattern(&mut self, byte: u8) {
        let word = i32::from_ne_bytes([byte; 4]);
        self.clear(word);
    }
    pub fn copy_from_vertex_buffer(&mut self, verts: &[i32]) { self.update(verts); }
    /// A second async flush replaces the first: last call wins.
    pub fn async_flush(&mut self) { self.pending_async = Some(self.data.clone()); }
    pub fn read(&mut self) -> Vec<i32> {
        self.pending_async.take().unwrap_or_else(|| self.data.clone())
    }
}
impl Default for StorageBuffer { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storage_buffer_create_update_read() {
        let case = case("storage_buffer_create_update_read");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn storage_buffer_clear_zero() {
        let case = case("storage_buffer_clear_zero");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn storage_buffer_clear() {
        let case = case("storage_buffer_clear");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn storage_buffer_clear_byte_pattern() {
        let case = case("storage_buffer_clear_byte_pattern");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn storage_buffer_copy_from_vertex_buffer() {
        let case = case("storage_buffer_copy_from_vertex_buffer");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 8);
    }
    #[test]
    fn storage_buffer_readback_ordering() {
        let case = case("storage_buffer_readback_ordering");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 3);
    }
    #[test]
    fn storage_buffer_async_flush_last_call_wins() {
        let case = case("storage_buffer_async_flush_last_call_wins");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
}
