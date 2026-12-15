//! Rust port of `intern/cycles/device/hip/util.h`: HIP context scope,
//! error-checking helper shape, and the architecture/support predicates
//! used to decide whether an AMD GPU can run the HIP backend.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/util.h";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

/// Architectures whose parts are accepted for GPU OpenImageDenoise.
pub const OIDN_ARCHITECTURES: [&str; 15] = [
    "gfx1030", "gfx1031", "gfx1032", "gfx1034", "gfx1035", "gfx1036", "gfx1100", "gfx1101",
    "gfx1102", "gfx1103", "gfx1150", "gfx1151", "gfx1152", "gfx1200", "gfx1201",
];

/// RAII-style context push/pop, modelled as recorded actions: entering
/// pushes the device context, leaving pops it. The native calls are the
/// backend's job; ordering and pairing are what this type guarantees.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HipContextScope {
    pub device_id: i32,
    pub pushed: bool,
    pub actions: Vec<&'static str>,
}

impl HipContextScope {
    pub fn enter(device_id: i32) -> Self {
        Self { device_id, pushed: true, actions: vec!["hipCtxPushCurrent"] }
    }
    pub fn leave(&mut self) {
        if self.pushed {
            self.actions.push("hipCtxPopCurrent");
            self.pushed = false;
        }
    }
}

impl Drop for HipContextScope {
    fn drop(&mut self) {
        self.leave();
    }
}

/// Format of the error recorded when a checked HIP call fails: the error
/// name, the statement text, and the source location.
pub fn hip_assert_message(error_name: &str, statement: &str, file: &str, line: u32) -> String {
    format!("{error_name} in {statement} ({file}:{line})")
}

/// Check a HIP result code (0 is success). On failure returns the message
/// the device would store via `set_error`.
pub fn hip_device_assert(
    result: i32,
    error_name: &str,
    statement: &str,
    file: &str,
    line: u32,
) -> Result<(), String> {
    if result == 0 {
        Ok(())
    } else {
        Err(hip_assert_message(error_name, statement, file, line))
    }
}

/// Architecture name from the raw `gcnArchName` property: everything
/// before the first `:` feature suffix, or the whole string.
pub fn hip_device_arch(gcn_arch_name: &str) -> &str {
    match gcn_arch_name.find(':') {
        Some(idx) => &gcn_arch_name[..idx],
        None => gcn_arch_name,
    }
}

/// Navi/RDNA and newer: compute-capability major at least 10.
pub fn hip_supports_device(major: i32, _minor: i32) -> bool {
    major >= 10
}

/// RDNA2 or newer: major above 10, or 10.3 and up.
pub fn hip_is_rdna2_or_newer(major: i32, minor: i32) -> bool {
    major > 10 || (major == 10 && minor >= 3)
}

/// Whether the architecture string is on the OIDN allow-list.
pub fn hip_supports_device_oidn(gcn_arch_name: &str) -> bool {
    OIDN_ARCHITECTURES.contains(&hip_device_arch(gcn_arch_name))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arch_and_support() {
        assert_eq!(hip_device_arch("gfx1100:sramecc+:xnack-"), "gfx1100");
        assert_eq!(hip_device_arch("gfx1030"), "gfx1030");
        assert!(!hip_supports_device(9, 0));
        assert!(hip_supports_device(10, 1));
        assert!(!hip_is_rdna2_or_newer(10, 1));
        assert!(hip_is_rdna2_or_newer(10, 3));
        assert!(hip_is_rdna2_or_newer(11, 0));
        assert!(hip_supports_device_oidn("gfx1101:xnack-"));
        assert!(!hip_supports_device_oidn("gfx1010"));
    }
    #[test]
    fn scope_and_assert() {
        let mut scope = HipContextScope::enter(0);
        scope.leave();
        scope.leave();
        assert_eq!(scope.actions, ["hipCtxPushCurrent", "hipCtxPopCurrent"]);
        assert!(hip_device_assert(0, "", "stmt", "f.cpp", 1).is_ok());
        assert_eq!(
            hip_device_assert(2, "hipErrorOutOfMemory", "hipMalloc(&p, n)", "f.cpp", 9)
                .unwrap_err(),
            "hipErrorOutOfMemory in hipMalloc(&p, n) (f.cpp:9)"
        );
    }
}
