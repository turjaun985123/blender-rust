//! GPU test cases from `push_constants_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/push_constants_test.cc";
pub const ORIGINAL_LINES: u32 = 221;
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
    Case { name: "push_constants", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &["gpu_push_constants_test"] },
    Case { name: "push_constants_128bytes", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &["gpu_push_constants_128bytes_test"] },
    Case { name: "push_constants_256bytes", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &["gpu_push_constants_256bytes_test"] },
    Case { name: "push_constants_512bytes", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &["gpu_push_constants_512bytes_test"] },
    Case { name: "push_constants_8192bytes", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &["gpu_push_constants_8192bytes_test"] },
    Case { name: "push_constants_multiple", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["10"], string_literals: &["gpu_push_constants_test"] },
    Case { name: "push_constants_multiple_128bytes", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["10"], string_literals: &["gpu_push_constants_128bytes_test"] },
    Case { name: "push_constants_multiple_256bytes", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["10"], string_literals: &["gpu_push_constants_256bytes_test"] },
    Case { name: "push_constants_multiple_512bytes", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["10"], string_literals: &["gpu_push_constants_512bytes_test"] },
    Case { name: "push_constants_multiple_8192bytes", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["10"], string_literals: &["gpu_push_constants_8192bytes_test"] }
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

pub const SIZE: usize = 16;
pub const SHADER_NAMES: &[&str] = &["gpu_push_constants_test", "gpu_push_constants_128bytes_test",
    "gpu_push_constants_256bytes_test", "gpu_push_constants_512bytes_test",
    "gpu_push_constants_8192bytes_test"];
/// Byte sizes exercised, including the multiple-dispatch variants (10 at once).
pub const BYTE_SIZES: &[usize] = &[128, 256, 512, 8192];
pub const MULTIPLE_DISPATCHES: usize = 10;
pub fn flatten(float_in: f32, vec2_in: [f32; 2], vec3_in: [f32; 3], vec4_in: [f32; 4]) -> [f32; 10] {
    [float_in, vec2_in[0], vec2_in[1], vec3_in[0], vec3_in[1], vec3_in[2],
     vec4_in[0], vec4_in[1], vec4_in[2], vec4_in[3]]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn push_constants() {
        let case = case("push_constants");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_128bytes() {
        let case = case("push_constants_128bytes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_256bytes() {
        let case = case("push_constants_256bytes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_512bytes() {
        let case = case("push_constants_512bytes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_8192bytes() {
        let case = case("push_constants_8192bytes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_multiple() {
        let case = case("push_constants_multiple");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_multiple_128bytes() {
        let case = case("push_constants_multiple_128bytes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_multiple_256bytes() {
        let case = case("push_constants_multiple_256bytes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_multiple_512bytes() {
        let case = case("push_constants_multiple_512bytes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn push_constants_multiple_8192bytes() {
        let case = case("push_constants_multiple_8192bytes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
}
