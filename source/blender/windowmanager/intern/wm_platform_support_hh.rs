//! Platform-support check declaration (stand-in port).
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_platform_support.hh";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written";
/// Signature of the check implemented in the companion `.cc` port:
/// returns whether startup may continue.
pub type WmPlatformSupportPerformChecks = fn() -> bool;
#[cfg(test)]
mod tests { use super::*; #[test] fn sig() { let f: WmPlatformSupportPerformChecks = || true; assert!(f()); assert_eq!(ORIGINAL_LINES, 14); } }
