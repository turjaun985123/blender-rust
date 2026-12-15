//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/context_intersect_end.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/context_intersect_end.h";
pub const ORIGINAL_LINES: u32 = 10;
pub const STATUS: &str = "written";

/// Restores the plain kernel signature macro and null kg after the
/// Embree-GPU intersect section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestoredMacros { pub signature: &'static str, pub kg: &'static str }
pub fn restored(with_embree_gpu: bool) -> Option<RestoredMacros> {
    if with_embree_gpu {
        Some(RestoredMacros { signature: "__ccl_gpu_kernel_signature", kg: "nullptr" })
    } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn restore() {
        assert_eq!(restored(true).unwrap().kg, "nullptr");
        assert!(restored(false).is_none());
    }
}
