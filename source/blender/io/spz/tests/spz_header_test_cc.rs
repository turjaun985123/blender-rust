//! SPZ header validation tests for both header layouts: magic, version, point count, SH degree, fractional bits, flags, stream count and TOC offset.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/tests/spz_header_test.cc";
pub const ORIGINAL_LINES: u32 = 275;
pub const STATUS: &str = "written";

pub const SPZ_HEADER_MAGIC: u32 = 0x5053_474e;
pub const SPZ_HEADER_ANTIALIASED: u8 = 0x01;
pub const SPZ_HEADER_HAS_EXTENSIONS: u8 = 0x02;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PackedGaussiansHeader {
    pub magic: u32, pub version: u32, pub num_points: u32,
    pub sh_degree: u8, pub fractional_bits: u8, pub flags: u8, pub reserved: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NgspFileHeader {
    pub magic: u32, pub version: u32, pub num_points: u32,
    pub sh_degree: u8, pub fractional_bits: u8, pub flags: u8,
    pub num_streams: u8, pub toc_byte_offset: u32, pub reserved: [u8; 12],
}
impl Default for NgspFileHeader {
    fn default() -> Self {
        Self { magic: 0, version: 0, num_points: 0, sh_degree: 0,
               fractional_bits: 0, flags: 0, num_streams: 0,
               toc_byte_offset: 0, reserved: [0; 12] }
    }
}

fn check_common(magic: u32, version: u32, num_points: u32, sh_degree: u8,
                fractional_bits: u8, min_version: u32, max_version: u32)
    -> Option<String>
{
    if magic != SPZ_HEADER_MAGIC {
        return Some(format!("Unexpected SPZ header magic 0x{magic:X}"));
    }
    if version < min_version || version > max_version {
        return Some(format!("Unsupported SPZ version {version}"));
    }
    if num_points > i32::MAX as u32 { return Some("Too many points".into()); }
    if sh_degree > 4 { return Some(format!("Unsupported SH degree {sh_degree}")); }
    if fractional_bits >= 24 {
        return Some(format!(
            "Unsupported number of position fractional bits {fractional_bits}"));
    }
    None
}

pub fn check_packed_header_for_errors(h: &PackedGaussiansHeader) -> Option<String> {
    check_common(h.magic, h.version, h.num_points, h.sh_degree,
                 h.fractional_bits, 2, 3)
}

pub fn check_ngsp_header_for_errors(h: &NgspFileHeader) -> Option<String> {
    if let Some(e) = check_common(h.magic, h.version, h.num_points, h.sh_degree,
                                  h.fractional_bits, 4, 4) {
        return Some(e);
    }
    if h.toc_byte_offset < 32 {
        return Some("TOC byte offset is less than the size of the header".into());
    }
    if h.num_streams < 6 {
        return Some("Unexpected number of Zstd streams".into());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_packed() -> PackedGaussiansHeader {
        PackedGaussiansHeader { magic: SPZ_HEADER_MAGIC, version: 3, num_points: 1,
                                sh_degree: 3, fractional_bits: 12,
                                flags: 0, reserved: 0 }
    }
    fn default_ngsp() -> NgspFileHeader {
        NgspFileHeader { magic: SPZ_HEADER_MAGIC, version: 4, num_points: 1,
                         sh_degree: 3, fractional_bits: 12, flags: 0,
                         num_streams: 6, toc_byte_offset: 32, reserved: [0; 12] }
    }

    // Common test logic, run for both header types via closures.
    fn run_magic_tests(check: &dyn Fn(u32) -> Option<String>) {
        assert_eq!(check(0xDEAD_BEEF).as_deref(),
                   Some("Unexpected SPZ header magic 0xDEADBEEF"));
    }
    fn run_num_points_tests(check: &dyn Fn(u32) -> Option<String>) {
        assert_eq!(check(0), None);
        assert_eq!(check(i32::MAX as u32), None);
        assert_eq!(check(i32::MAX as u32 + 1).as_deref(), Some("Too many points"));
        assert_eq!(check(u32::MAX).as_deref(), Some("Too many points"));
    }
    fn run_sh_degrees_tests(check: &dyn Fn(u8) -> Option<String>) {
        for degree in 0..=4u8 { assert_eq!(check(degree), None); }
        for degree in 5..=u8::MAX {
            assert_eq!(check(degree),
                       Some(format!("Unsupported SH degree {degree}")),
                       "sh_degree={degree}");
        }
    }
    fn run_fractional_bits_tests(check: &dyn Fn(u8) -> Option<String>) {
        for bits in 0..24u8 {
            assert_eq!(check(bits), None, "bits={bits}");
        }
        for bits in 24..=u8::MAX {
            assert_eq!(check(bits), Some(format!(
                "Unsupported number of position fractional bits {bits}")),
                "bits={bits}");
        }
    }
    fn run_flags_tests(check: &dyn Fn(u8) -> Option<String>) {
        // Flags do not make the header invalid.
        assert_eq!(check(SPZ_HEADER_ANTIALIASED | SPZ_HEADER_HAS_EXTENSIONS), None);
    }

    #[test]
    fn packed_check_for_errors_valid() {
        assert_eq!(check_packed_header_for_errors(&default_packed()), None);
    }
    #[test]
    fn packed_check_for_errors_magic() {
        run_magic_tests(&|magic| {
            let mut h = default_packed(); h.magic = magic;
            check_packed_header_for_errors(&h)
        });
    }
    #[test]
    fn packed_check_for_errors_version() {
        let check = |version: u32| {
            let mut h = default_packed(); h.version = version;
            check_packed_header_for_errors(&h)
        };
        assert_eq!(check(0).as_deref(), Some("Unsupported SPZ version 0"));
        assert_eq!(check(1).as_deref(), Some("Unsupported SPZ version 1"));
        assert_eq!(check(2), None);
        assert_eq!(check(3), None);
        assert_eq!(check(4).as_deref(), Some("Unsupported SPZ version 4"));
        assert_eq!(check(5).as_deref(), Some("Unsupported SPZ version 5"));
        assert_eq!(check(u32::MAX).as_deref(),
                   Some("Unsupported SPZ version 4294967295"));
    }
    #[test]
    fn packed_check_for_errors_num_points() {
        run_num_points_tests(&|n| {
            let mut h = default_packed(); h.num_points = n;
            check_packed_header_for_errors(&h)
        });
    }
    #[test]
    fn packed_check_for_errors_sh_degree() {
        run_sh_degrees_tests(&|d| {
            let mut h = default_packed(); h.sh_degree = d;
            check_packed_header_for_errors(&h)
        });
    }
    #[test]
    fn packed_check_for_errors_fractional_bits() {
        run_fractional_bits_tests(&|b| {
            let mut h = default_packed(); h.fractional_bits = b;
            check_packed_header_for_errors(&h)
        });
    }
    #[test]
    fn packed_check_for_errors_flags() {
        run_flags_tests(&|f| {
            let mut h = default_packed(); h.flags = f;
            check_packed_header_for_errors(&h)
        });
    }

    #[test]
    fn ngsp_check_for_errors_valid() {
        assert_eq!(check_ngsp_header_for_errors(&default_ngsp()), None);
    }
    #[test]
    fn ngsp_check_for_errors_magic() {
        run_magic_tests(&|magic| {
            let mut h = default_ngsp(); h.magic = magic;
            check_ngsp_header_for_errors(&h)
        });
    }
    #[test]
    fn ngsp_check_for_errors_version() {
        let check = |version: u32| {
            let mut h = default_ngsp(); h.version = version;
            check_ngsp_header_for_errors(&h)
        };
        assert_eq!(check(0).as_deref(), Some("Unsupported SPZ version 0"));
        assert_eq!(check(1).as_deref(), Some("Unsupported SPZ version 1"));
        assert_eq!(check(2).as_deref(), Some("Unsupported SPZ version 2"));
        assert_eq!(check(3).as_deref(), Some("Unsupported SPZ version 3"));
        assert_eq!(check(4), None);
        assert_eq!(check(5).as_deref(), Some("Unsupported SPZ version 5"));
        assert_eq!(check(u32::MAX).as_deref(),
                   Some("Unsupported SPZ version 4294967295"));
    }
    #[test]
    fn ngsp_check_for_errors_num_points() {
        run_num_points_tests(&|n| {
            let mut h = default_ngsp(); h.num_points = n;
            check_ngsp_header_for_errors(&h)
        });
    }
    #[test]
    fn ngsp_check_for_errors_sh_degree() {
        run_sh_degrees_tests(&|d| {
            let mut h = default_ngsp(); h.sh_degree = d;
            check_ngsp_header_for_errors(&h)
        });
    }
    #[test]
    fn ngsp_check_for_errors_fractional_bits() {
        run_fractional_bits_tests(&|b| {
            let mut h = default_ngsp(); h.fractional_bits = b;
            check_ngsp_header_for_errors(&h)
        });
    }
    #[test]
    fn ngsp_check_for_errors_flags() {
        run_flags_tests(&|f| {
            let mut h = default_ngsp(); h.flags = f;
            check_ngsp_header_for_errors(&h)
        });
    }
    #[test]
    fn ngsp_check_for_errors_num_streams() {
        let check = |num_streams: u8| {
            let mut h = default_ngsp(); h.num_streams = num_streams;
            check_ngsp_header_for_errors(&h)
        };
        for num_streams in 0..6u8 {
            assert_eq!(check(num_streams).as_deref(),
                       Some("Unexpected number of Zstd streams"),
                       "num_streams={num_streams}");
        }
        for num_streams in 6..=u8::MAX {
            assert_eq!(check(num_streams), None, "num_streams={num_streams}");
        }
    }
    #[test]
    fn ngsp_check_for_errors_toc_byte_offset() {
        let check = |toc_byte_offset: u32| {
            let mut h = default_ngsp(); h.toc_byte_offset = toc_byte_offset;
            check_ngsp_header_for_errors(&h)
        };
        assert_eq!(check(0).as_deref(),
                   Some("TOC byte offset is less than the size of the header"));
        assert_eq!(check(31).as_deref(),
                   Some("TOC byte offset is less than the size of the header"));
        assert_eq!(check(32), None);
        assert_eq!(check(33), None);
        assert_eq!(check(u32::MAX), None);
    }
}
