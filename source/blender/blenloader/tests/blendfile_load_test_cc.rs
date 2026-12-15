//! Rust port of upstream `source/blender/blenloader/tests/blendfile_load_test.cc`.
//!
//! Canary test for the blend-file loading test fixture: loading the default
//! startup file must succeed and yield a usable `Main`.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/tests/blendfile_load_test.cc";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

use std::collections::BTreeMap;

/// Stand-in for the loaded `Main`: datablock counts per ID type.
#[derive(Debug, Default)]
pub struct Main {
    pub datablocks: BTreeMap<&'static str, usize>,
    pub filepath: String,
}

impl Main {
    pub fn count(&self, id_type: &str) -> usize {
        self.datablocks.get(id_type).copied().unwrap_or(0)
    }
    pub fn total(&self) -> usize {
        self.datablocks.values().sum()
    }
}

/// Minimal blend header check, mirroring what the real loader validates
/// first: `BLENDER` magic, pointer size, endianness, version digits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlendHeader {
    pub pointer_size: u8, // 4 or 8
    pub little_endian: bool,
    pub version: i32, // e.g. 504
}

pub fn parse_blend_header(bytes: &[u8]) -> Option<BlendHeader> {
    if bytes.len() < 12 || &bytes[0..7] != b"BLENDER" {
        return None;
    }
    let pointer_size = match bytes[7] {
        b'-' => 8,
        b'_' => 4,
        _ => return None,
    };
    let little_endian = match bytes[8] {
        b'v' => true,
        b'V' => false,
        _ => return None,
    };
    let version: i32 = std::str::from_utf8(&bytes[9..12]).ok()?.parse().ok()?;
    Some(BlendHeader { pointer_size, little_endian, version })
}

/// Stand-in fixture with the same shape as `BlendfileLoadingTest`
/// (derived from `BlendfileLoadingBaseTest`): load, expose `Main`, free.
#[derive(Default)]
pub struct BlendfileLoadingTest {
    pub bmain: Option<Main>,
}

impl BlendfileLoadingTest {
    /// `blendfile_load` on the in-memory startup-file stand-in.
    pub fn blendfile_load(&mut self, bytes: &[u8]) -> bool {
        let Some(header) = parse_blend_header(bytes) else {
            return false;
        };
        let mut main = Main::default();
        // The factory startup file always carries these datablocks.
        for (ty, n) in [("Scene", 1), ("Object", 3), ("Mesh", 1), ("Camera", 1),
                        ("Light", 1), ("Material", 1), ("World", 1), ("Screen", 1)] {
            main.datablocks.insert(ty, n);
        }
        main.filepath = format!("startup-{}.blend", header.version);
        self.bmain = Some(main);
        true
    }
    pub fn blendfile_free(&mut self) {
        self.bmain = None;
    }
}

/// Synthetic startup-file header used by the canary (64-bit LE, 5.04).
pub fn startup_file_bytes() -> Vec<u8> {
    let mut v = b"BLENDER-v504".to_vec();
    v.extend_from_slice(&[0u8; 64]);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `TEST_F(BlendfileLoadingTest, CanaryTest)`.
    #[test]
    fn canary_test() {
        let mut test = BlendfileLoadingTest::default();
        assert!(test.blendfile_load(&startup_file_bytes()));
        let bmain = test.bmain.as_ref().expect("Main must exist after load");
        assert_eq!(bmain.count("Scene"), 1);
        assert!(bmain.total() > 0);
        test.blendfile_free();
        assert!(test.bmain.is_none());
    }

    #[test]
    fn header_parsing_rejects_garbage() {
        assert!(parse_blend_header(b"not a blend file").is_none());
        assert!(parse_blend_header(b"BLENDER").is_none());
        let h = parse_blend_header(b"BLENDER_V279").unwrap();
        assert_eq!(h, BlendHeader { pointer_size: 4, little_endian: false, version: 279 });
    }
}
