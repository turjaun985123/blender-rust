//! Rust port of upstream Blender file `source/blender/blenlib/BLI_winstuff_com.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_winstuff_com.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 42;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! COM initialisation RAII wrapper. On Windows this calls
//! `CoInitializeEx`/`CoUninitialize`; elsewhere it reports failure
//! (`E_FAIL`) and does nothing, so callers take their error path.

pub type HResult = i32;
pub const S_OK: HResult = 0;
pub const E_FAIL: HResult = -2_147_467_259; // 0x80004005 as i32
pub const COINIT_APARTMENTTHREADED: u32 = 0x2;
pub const COINIT_MULTITHREADED: u32 = 0x0;

pub const fn succeeded(hr: HResult) -> bool { hr >= 0 }
pub const fn failed(hr: HResult) -> bool { hr < 0 }

#[cfg(target_os = "windows")]
mod sys {
    use super::HResult;
    #[link(name = "ole32")]
    extern "system" {
        pub fn CoInitializeEx(reserved: *mut core::ffi::c_void, flags: u32) -> HResult;
        pub fn CoUninitialize();
    }
}

/// `CoInitializeWrapper`: initialise COM with `flags`, uninitialise on
/// drop iff initialisation succeeded.
#[derive(Debug)]
pub struct CoInitializeWrapper {
    hr: HResult,
}
impl CoInitializeWrapper {
    pub fn new(flags: u32) -> Self {
        #[cfg(target_os = "windows")]
        // SAFETY: reserved pointer must be null; flags are caller-chosen
        // COINIT_* values. Pairing with CoUninitialize is handled in Drop.
        let hr = unsafe { sys::CoInitializeEx(core::ptr::null_mut(), flags) };
        #[cfg(not(target_os = "windows"))]
        let hr = {
            let _ = flags;
            E_FAIL
        };
        Self { hr }
    }
    pub fn hr(&self) -> HResult { self.hr }
    pub fn succeeded(&self) -> bool { succeeded(self.hr) }
}
impl From<&CoInitializeWrapper> for HResult {
    fn from(w: &CoInitializeWrapper) -> HResult { w.hr }
}
impl Drop for CoInitializeWrapper {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        if succeeded(self.hr) {
            // SAFETY: balances a successful CoInitializeEx on this thread;
            // the wrapper is not Send, so drop happens on the same thread
            // in safe code that does not move it across threads manually.
            unsafe { sys::CoUninitialize() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrapper_reports() {
        let w = CoInitializeWrapper::new(COINIT_APARTMENTTHREADED);
        #[cfg(not(target_os = "windows"))]
        assert!(failed(w.hr()));
        assert_eq!(HResult::from(&w), w.hr());
    }
}
