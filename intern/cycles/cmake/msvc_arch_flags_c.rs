//! Rust port of `intern/cycles/cmake/msvc_arch_flags.c` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/cmake/msvc_arch_flags.c";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

/// MS CRT ISA availability levels (ordered).
pub const ISA_AVAILABLE_SSE2: i32 = 0;
pub const ISA_AVAILABLE_AVX: i32 = 1;
pub const ISA_AVAILABLE_AVX2: i32 = 2;

/// Highest /arch flag the running CPU supports, as probed at build
/// configuration time by compiling and running this helper.
pub fn get_arch_flags(isa_available: i32) -> &'static str {
    if isa_available >= ISA_AVAILABLE_AVX2 {
        "/arch:AVX2"
    } else if isa_available >= ISA_AVAILABLE_AVX {
        "/arch:AVX"
    } else {
        ""
    }
}

/// Program entry: print the flag line, exit success.
pub fn main_output(isa_available: i32) -> (String, i32) {
    (format!("{}\n", get_arch_flags(isa_available)), 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arch_flag_levels() {
        assert_eq!(get_arch_flags(ISA_AVAILABLE_AVX2), "/arch:AVX2");
        assert_eq!(get_arch_flags(ISA_AVAILABLE_AVX), "/arch:AVX");
        assert_eq!(get_arch_flags(ISA_AVAILABLE_SSE2), "");
        assert_eq!(main_output(ISA_AVAILABLE_AVX2), ("/arch:AVX2\n".to_string(), 0));
    }
}
