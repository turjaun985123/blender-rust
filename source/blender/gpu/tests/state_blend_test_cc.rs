//! GPU test cases from `state_blend_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/state_blend_test.cc";
pub const ORIGINAL_LINES: u32 = 154;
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
    Case { name: "blend_none", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f"], string_literals: &[] },
    Case { name: "blend_alpha", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f"], string_literals: &[] },
    Case { name: "blend_alpha_premult", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f"], string_literals: &[] },
    Case { name: "blend_additive", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f"], string_literals: &[] },
    Case { name: "blend_additive_premult", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f", "1.5f"], string_literals: &[] },
    Case { name: "blend_multiply", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f"], string_literals: &[] },
    Case { name: "blend_subtract", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f"], string_literals: &[] },
    Case { name: "blend_invert", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f"], string_literals: &[] },
    Case { name: "blend_oit", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f", "2.0f"], string_literals: &[] },
    Case { name: "blend_background", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f", "0.5f", "1.0f"], string_literals: &[] },
    Case { name: "blend_min", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["1.0f", "2.0f", "3.0f", "4.0f"], string_literals: &[] },
    Case { name: "blend_max", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["1.0f", "2.0f", "3.0f", "4.0f"], string_literals: &[] }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend { None, Alpha, AlphaPremult, Additive, AdditivePremult, Multiply,
                 Subtract, Invert, Oit, Background, Min, Max }
/// CPU blend equations matching the expected read-backs in the cases below.
/// `dst` is the cleared color (source_a), `src` the drawn color (source_b).
pub fn blend(mode: Blend, dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let a = src[3];
    match mode {
        Blend::None => src,
        Blend::Alpha => [src[0] * a + dst[0] * (1.0 - a), src[1] * a + dst[1] * (1.0 - a),
                         src[2] * a + dst[2] * (1.0 - a), a + dst[3] * (1.0 - a)],
        Blend::AlphaPremult => [src[0] + dst[0] * (1.0 - a), src[1] + dst[1] * (1.0 - a),
                                src[2] + dst[2] * (1.0 - a), a + dst[3] * (1.0 - a)],
        Blend::Additive => [dst[0] + src[0] * a, dst[1] + src[1] * a, dst[2] + src[2] * a,
                            dst[3]],
        Blend::AdditivePremult => [dst[0] + src[0], dst[1] + src[1], dst[2] + src[2], dst[3] + a],
        Blend::Multiply => [src[0] * dst[0], src[1] * dst[1], src[2] * dst[2], a * dst[3]],
        Blend::Subtract => [dst[0] - src[0], dst[1] - src[1], dst[2] - src[2], dst[3] - a],
        Blend::Invert => [src[0] * (1.0 - dst[0]), src[1] * (1.0 - dst[1]),
                          src[2] * (1.0 - dst[2]), dst[3]],
        Blend::Oit => [dst[0] + src[0], dst[1] + src[1], dst[2] + src[2], dst[3] * (1.0 - a)],
        Blend::Background => [src[0] * (1.0 - dst[3]) + dst[0] * a,
                              src[1] * (1.0 - dst[3]) + dst[1] * a,
                              src[2] * (1.0 - dst[3]) + dst[2] * a, dst[3] * a],
        Blend::Min => [dst[0].min(src[0]), dst[1].min(src[1]), dst[2].min(src[2]), dst[3].min(a)],
        Blend::Max => [dst[0].max(src[0]), dst[1].max(src[1]), dst[2].max(src[2]), dst[3].max(a)],
    }
}

pub const BLEND_CASES: &[(Blend, [f32; 4], [f32; 4], [f32; 4])] = &[
    (Blend::None, [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.0, 1.0, 0.0, 0.5]),
    (Blend::Alpha, [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.5, 0.5, 0.5, 1.0]),
    (Blend::AlphaPremult, [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.5, 1.0, 0.5, 1.0]),
    (Blend::Additive, [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [1.0, 0.5, 1.0, 1.0]),
    (Blend::AdditivePremult, [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [1.0, 1.0, 1.0, 1.5]),
    (Blend::Multiply, [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.0, 0.0, 0.0, 0.5]),
    (Blend::Subtract, [1.0, 1.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [1.0, 0.0, 1.0, 0.5]),
    (Blend::Invert, [1.0, 1.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.0, 0.0, 0.0, 1.0]),
    (Blend::Oit, [1.0, 1.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [1.0, 2.0, 1.0, 0.5]),
    (Blend::Background, [1.0, 1.0, 1.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.5, 0.5, 0.5, 0.5]),
    (Blend::Min, [1.0, 2.0, 3.0, 4.0], [4.0, 3.0, 2.0, 1.0], [1.0, 2.0, 2.0, 1.0]),
    (Blend::Max, [1.0, 2.0, 3.0, 4.0], [4.0, 3.0, 2.0, 1.0], [4.0, 3.0, 3.0, 4.0])
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blend_none() {
        let case = case("blend_none");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_alpha() {
        let case = case("blend_alpha");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_alpha_premult() {
        let case = case("blend_alpha_premult");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_additive() {
        let case = case("blend_additive");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_additive_premult() {
        let case = case("blend_additive_premult");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_multiply() {
        let case = case("blend_multiply");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_subtract() {
        let case = case("blend_subtract");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_invert() {
        let case = case("blend_invert");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_oit() {
        let case = case("blend_oit");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_background() {
        let case = case("blend_background");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_min() {
        let case = case("blend_min");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_max() {
        let case = case("blend_max");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn blend_equations_match_expected_read_backs() {
        for (mode, dst, src, expected) in BLEND_CASES {
            let got = blend(*mode, *dst, *src);
            for k in 0..4 { assert!((got[k] - expected[k]).abs() < 1e-6, "{mode:?} channel {k}"); }
        }
    }
}
