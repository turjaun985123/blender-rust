//! Probe run inside Blender: HTTPS GET of the buildbot admin page must succeed (checks TLS + network stack).
//!
//! Converted from upstream Blender `tools/check_blender_release/scripts/requests_basic_access.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_blender_release/scripts/requests_basic_access.py";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";


/// Endpoint chosen because the buildbot master must be up while a
/// release check runs.
pub const WEBSITE: &str = "https://builder.blender.org/admin/";
pub const TIMEOUT_SECONDS: u32 = 30;
pub const VERIFY_TLS: bool = true;
pub const MIN_CONTENT_LEN: usize = 256;

/// A recorded HTTP request for the caller to perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub url: &'static str,
    pub verify_tls: bool,
    pub timeout_seconds: u32,
}

pub fn request() -> Request {
    Request { url: WEBSITE, verify_tls: VERIFY_TLS, timeout_seconds: TIMEOUT_SECONDS }
}

/// The three assertions of the probe, in order, over a fetched response.
pub fn evaluate(status_code: u16, reason: &str, content_len: usize) -> Result<(), String> {
    if status_code != 200 {
        return Err(format!("{WEBSITE} returned a status code {status_code}, we expected 200"));
    }
    if reason != "OK" {
        return Err(format!("Didn't get 'OK' response from {WEBSITE}, got {reason}"));
    }
    if content_len <= MIN_CONTENT_LEN {
        return Err("The content we got from the web request is too small to be valid".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assertions() {
        assert!(evaluate(200, "OK", 1024).is_ok());
        assert!(evaluate(404, "Not Found", 1024).is_err());
        assert!(evaluate(200, "OK", 256).is_err());
        assert_eq!(request().timeout_seconds, 30);
    }
}
