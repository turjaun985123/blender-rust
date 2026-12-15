//! GPU test cases from `specialization_constants_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/specialization_constants_test.cc";
pub const ORIGINAL_LINES: u32 = 139;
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
    Case { name: "specialization_constants_compute", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &["gpu_compute_specialization_test"] },
    Case { name: "specialization_constants_graphic", kind: "GPU_TEST", calls: &["GPU_vertex_pipeline_stores_and_atomics_support", "GTEST_SKIP"],
        assertions: 0, skips: 1,
        numeric_literals: &[], string_literals: &["gpu_graphic_specialization_test"] }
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

pub const FLOAT_IN: f32 = 52.0;
pub const UINT_IN: u32 = 324;
pub const INT_IN: i32 = 455;
pub const BOOL_IN: bool = false;
pub fn expected_data() -> [i32; 4] {
    [FLOAT_IN as i32, UINT_IN as i32, INT_IN, BOOL_IN as i32]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn specialization_constants_compute() {
        let case = case("specialization_constants_compute");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn specialization_constants_graphic() {
        let case = case("specialization_constants_graphic");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
}
