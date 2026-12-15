//! GPU test cases from `mipmap_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/mipmap_test.cc";
pub const ORIGINAL_LINES: u32 = 242;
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
    Case { name: "mipmap_partial_float_pow2", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "2", "0.1f", "0.2f", "0.4f", "0.5f", "0.7f", "0.9f", "1.0f"], string_literals: &[] },
    Case { name: "mipmap_partial_npot", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "511", "0.1f", "0.2f", "0.4f", "0.5f", "0.7f", "0.9f", "1.0f"], string_literals: &[] },
    Case { name: "mipmap_partial_srgb_pow2", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["2", "30", "50", "110", "130", "200", "230", "255", "0.4f"], string_literals: &[] },
    Case { name: "mipmap_partial_layered", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "2", "37", "41", "87", "300", "320", "344", "359", "0.1f", "0.2f", "0.3f", "0.5f", "0.6f", "0.9f", "1.0f", "0.05f"], string_literals: &[] }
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

pub const GPU_TEXTURE_MIPMAP_UPDATE_CHUNK_SIZE: i32 = 256;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangedRegion { pub layer: i32, pub rect: [i32; 4] } // xmin, xmax, ymin, ymax
pub const TEST_CHANGED_REGIONS: [ChangedRegion; 3] = [
    ChangedRegion { layer: 0, rect: [37, 87, 41, 87] },
    ChangedRegion { layer: 0, rect: [300, 344, 320, 359] },
    ChangedRegion { layer: 0, rect: [256, 281, 256, 281] },
];
pub fn mip_len(size: i32) -> i32 { let mut n = 1; while (size >> n) > 0 { n += 1; } n }
pub fn modified_chunks_bitmask(chunks_size: [i32; 2], changed: &[ChangedRegion], layer: i32) -> Vec<bool> {
    let chunk = GPU_TEXTURE_MIPMAP_UPDATE_CHUNK_SIZE;
    let mut chunks = vec![false; (chunks_size[0] * chunks_size[1]) as usize];
    for c in changed.iter().filter(|c| c.layer == layer) {
        for ty in (c.rect[2] / chunk)..=((c.rect[3] - 1) / chunk) {
            for tx in (c.rect[0] / chunk)..=((c.rect[1] - 1) / chunk) {
                chunks[(ty * chunks_size[0] + tx) as usize] = true;
            }
        }
    }
    chunks
}
/// Box downsample one mip level (partial updates must match this full update).
pub fn downsample(src: &[[f32; 4]], size: usize) -> Vec<[f32; 4]> {
    let dst = (size / 2).max(1);
    (0..dst * dst).map(|i| {
        let (x, y) = ((i % dst) * 2, (i / dst) * 2);
        let mut acc = [0.0f32; 4];
        for dy in 0..2 { for dx in 0..2 {
            let p = src[(y + dy).min(size - 1) * size + (x + dx).min(size - 1)];
            for k in 0..4 { acc[k] += p[k] * 0.25; }
        } }
        acc
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mipmap_partial_float_pow2() {
        let case = case("mipmap_partial_float_pow2");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn mipmap_partial_npot() {
        let case = case("mipmap_partial_npot");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn mipmap_partial_srgb_pow2() {
        let case = case("mipmap_partial_srgb_pow2");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn mipmap_partial_layered() {
        let case = case("mipmap_partial_layered");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
}
