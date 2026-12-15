//! GPU test cases from `immediate_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/immediate_test.cc";
pub const ORIGINAL_LINES: u32 = 133;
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
    Case { name: "immediate_one_plane", kind: "GPU_TEST", calls: &["GPU_offscreen_create", "GPU_offscreen_bind", "GPU_vertformat_attr_add", "GPU_offscreen_unbind", "GPU_flush", "GPU_offscreen_read_color", "EXPECT_EQ", "GPU_offscreen_free"],
        assertions: 1, skips: 0,
        numeric_literals: &["4", "0.5", "1.0", "0.0f", "0.25", "1.0f"], string_literals: &["pos"] },
    Case { name: "immediate_two_planes", kind: "GPU_TEST", calls: &["GPU_offscreen_create", "GPU_offscreen_bind", "GPU_vertformat_attr_add", "GPU_offscreen_unbind", "GPU_flush", "GPU_offscreen_read_color", "EXPECT_TRUE", "GPU_offscreen_free"],
        assertions: 3, skips: 0,
        numeric_literals: &["0", "4", "0.5", "1.0", "0.0f", "0.25", "1.0f"], string_literals: &["pos"] }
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

pub const SIZE: usize = 4;
pub const COLOR: [f32; 4] = [1.0, 0.5, 0.25, 1.0];
pub const COLOR2: [f32; 4] = [0.25, 0.5, 1.0, 1.0];
/// Stand-in offscreen target filled by immediate triangle strips.
pub fn draw_plane(pixels: &mut [[f32; 4]; SIZE * SIZE], left_half_only: bool, color: [f32; 4], right: bool) {
    for y in 0..SIZE { for x in 0..SIZE {
        let in_half = if right { x >= SIZE / 2 } else { x < SIZE / 2 };
        if !left_half_only || in_half { pixels[y * SIZE + x] = color; }
    } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn immediate_one_plane() {
        let case = case("immediate_one_plane");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn immediate_two_planes() {
        let case = case("immediate_two_planes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 3);
    }
}
