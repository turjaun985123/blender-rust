//! Rust port of upstream Blender file `intern/cycles/util/guiding.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/guiding.h";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written-partial: OpenPGL headers and runtime CPU feature probes replaced by cfg/target-feature detection";

//! Path-guiding support query. Upstream returns an OpenPGL device type:
//! 8 for AVX2/NEON, 4 for SSE4.2, 0 when guiding is not compiled in.
pub const WITH_PATH_GUIDING: bool = cfg!(feature = "path-guiding");
pub fn guiding_device_type() -> i32 {
    if !WITH_PATH_GUIDING { return 0; }
    if cfg!(target_arch = "aarch64") { return 8; }
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") { return 8; }
        if std::is_x86_feature_detected!("sse4.2") { return 4; }
    }
    0
}
pub fn guiding_supported() -> bool { guiding_device_type() != 0 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn consistent() {
        assert_eq!(guiding_supported(), guiding_device_type() != 0);
        if !WITH_PATH_GUIDING { assert_eq!(guiding_device_type(), 0); }
    }
}
