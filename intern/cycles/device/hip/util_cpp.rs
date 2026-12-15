//! Rust port of `intern/cycles/device/hip/util.cpp`: context scope
//! push/pop, the non-dynamically-loaded error/compiler helpers, and the
//! minimum HIP driver version gate.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/util.cpp";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

/// Minimum accepted driver versions. Windows: Adrenalin 24.9.1, below
/// which GPU binaries fail to load. Linux: ROCm 6.3.0, below which
/// kernel loading fails.
pub const MIN_DRIVER_VERSION_WINDOWS: i32 = 60241512;
pub const MIN_DRIVER_VERSION_LINUX: i32 = 60342131;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostOs {
    Windows,
    Linux,
}

/// Context scope over a stand-in device handle: construction records the
/// push, destruction the pop, exactly once each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HipContextScope {
    pub context: u64,
    pub log: Vec<String>,
    active: bool,
}

impl HipContextScope {
    pub fn new(context: u64) -> Self {
        Self { context, log: vec![format!("push context {context}")], active: true }
    }
    pub fn close(&mut self) {
        if self.active {
            self.log.push("pop context".to_string());
            self.active = false;
        }
    }
    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl Drop for HipContextScope {
    fn drop(&mut self) {
        self.close();
    }
}

/// Without dynamic loading there is no error-string table, so the error
/// is reported as its numeric code.
pub fn hipew_error_string(result: i32) -> String {
    result.to_string()
}

/// The hipcc path baked in at build time.
pub fn hipew_compiler_path(configured_path: &str) -> &str {
    configured_path
}

/// Compiler version reduced from the HIP version encoding the same way
/// the original reduces `HIP_VERSION`.
pub fn hipew_compiler_version(hip_version: i32) -> i32 {
    (hip_version / 100) + (hip_version % 100 / 10)
}

/// Driver gate: a failed version query or a version below the platform
/// floor disables the backend.
pub fn hip_supports_driver(os: HostOs, queried_version: Option<i32>) -> bool {
    let Some(version) = queried_version else {
        return false;
    };
    let floor = match os {
        HostOs::Windows => MIN_DRIVER_VERSION_WINDOWS,
        HostOs::Linux => MIN_DRIVER_VERSION_LINUX,
    };
    version >= floor
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn driver_gate() {
        assert!(!hip_supports_driver(HostOs::Linux, None));
        assert!(!hip_supports_driver(HostOs::Linux, Some(60342130)));
        assert!(hip_supports_driver(HostOs::Linux, Some(60342131)));
        assert!(!hip_supports_driver(HostOs::Windows, Some(60241511)));
        assert!(hip_supports_driver(HostOs::Windows, Some(60241512)));
        assert!(!hip_supports_driver(HostOs::Linux, Some(60241512)));
    }
    #[test]
    fn helpers() {
        assert_eq!(hipew_error_string(719), "719");
        assert_eq!(hipew_compiler_path("/opt/rocm/bin/hipcc"), "/opt/rocm/bin/hipcc");
        assert_eq!(hipew_compiler_version(603), 6);
        let mut scope = HipContextScope::new(7);
        assert!(scope.is_active());
        scope.close();
        scope.close();
        assert_eq!(scope.log.len(), 2);
    }
}
