//! Rust port of `intern/cycles/device/optix/util.h`: the checked-call
//! helper that turns a failing OptiX result into a device error string
//! naming the call and its source location. The CUDA/OptiX SDK includes
//! the header re-exports become descriptors here.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/optix/util.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Headers re-exported when OptiX support is compiled in. With dynamic
/// CUDA loading, the CUDA SDK headers must stay out of the include path.
pub const REEXPORTED_INCLUDES: [&str; 2] = ["device/cuda/util.h", "optix_stubs.h"];
pub const DYNLOAD_INCLUDE: &str = "cuew.h";
pub const DYNLOAD_DEFINE: &str = "OPTIX_DONT_INCLUDE_CUDA";

/// Stand-in for the OptiX result code: success is the only quiet path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptixResult {
    Success,
    Failure(&'static str),
}

impl OptixResult {
    pub fn is_success(&self) -> bool {
        matches!(self, Self::Success)
    }
    pub fn error_name(&self) -> Option<&'static str> {
        match self {
            Self::Success => None,
            Self::Failure(name) => Some(name),
        }
    }
}

/// Where a checked call was made, for the error message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallSite {
    pub statement: &'static str,
    pub file: &'static str,
    pub line: u32,
}

/// Mirror of the assert macro: on failure, format
/// "<error> in <statement> (<file>:<line>)" and hand it to the device's
/// error sink; on success do nothing. Returns whether the call passed.
pub fn optix_device_assert(
    result: OptixResult,
    site: CallSite,
    set_error: &mut dyn FnMut(String),
) -> bool {
    match result.error_name() {
        None => true,
        Some(name) => {
            set_error(format!("{} in {} ({}:{})", name, site.statement, site.file, site.line));
            false
        }
    }
}

/// Convenience form used inside the device class, where the sink is the
/// device's own stored error string.
#[derive(Clone, Debug, Default)]
pub struct ErrorSink {
    pub error: String,
}

impl ErrorSink {
    pub fn check(&mut self, result: OptixResult, site: CallSite) -> bool {
        let mut captured = String::new();
        let ok = optix_device_assert(result, site, &mut |msg| captured = msg);
        if !ok {
            self.error = captured;
        }
        ok
    }
    pub fn has_error(&self) -> bool {
        !self.error.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failure_sets_located_error() {
        let mut sink = ErrorSink::default();
        let site = CallSite { statement: "optixLaunch(...)", file: "queue.cpp", line: 42 };
        assert!(sink.check(OptixResult::Success, site));
        assert!(!sink.has_error());
        assert!(!sink.check(OptixResult::Failure("OPTIX_ERROR_INVALID_VALUE"), site));
        assert_eq!(sink.error, "OPTIX_ERROR_INVALID_VALUE in optixLaunch(...) (queue.cpp:42)");
    }
}
