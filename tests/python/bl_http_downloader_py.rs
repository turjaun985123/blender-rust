//! Rust stand-in conversion of upstream Blender test `tests/python/bl_http_downloader.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_http_downloader.py";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str = "written-partial: background subprocess and network replaced by in-process downloader stand-in";

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct RequestDescription { pub url: String, pub destination: String }
impl RequestDescription {
    pub fn new(url: &str, destination: &str) -> Self {
        Self { url: url.into(), destination: destination.into() }
    }
    pub fn hash_value(&self) -> u64 {
        let mut h = DefaultHasher::new(); self.hash(&mut h); h.finish()
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum DownloadError { ContentLengthTooBig, Cancelled, Other(String) }
#[derive(Default)]
pub struct Downloader {
    pub pending: Vec<RequestDescription>,
    pub max_size: Option<u64>,
    pub shutdown_requested: bool, pub shutdown_complete: bool,
    pub subprocess_alive: bool,
}
impl Downloader {
    pub fn new() -> Self { Self { subprocess_alive: true, ..Default::default() } }
    pub fn all_downloads_done(&self) -> bool { self.pending.is_empty() }
    pub fn num_pending_downloads(&self) -> usize { self.pending.len() }
    pub fn download(&mut self, req: RequestDescription, content_length: u64,
                    periodic_check: &dyn Fn() -> bool) -> Result<Vec<u8>, DownloadError> {
        if let Some(max) = self.max_size {
            if content_length > max { return Err(DownloadError::ContentLengthTooBig); }
        }
        self.pending.push(req);
        // Periodic check returning false cancels (original DownloadCancelled).
        if !periodic_check() {
            self.pending.pop();
            return Err(DownloadError::Cancelled);
        }
        self.pending.pop();
        Ok(vec![0u8; content_length as usize])
    }
    pub fn shutdown(&mut self) {
        self.shutdown_requested = true;
        self.shutdown_complete = true;
        self.subprocess_alive = false;
    }
}
pub fn humanize_size(size: i64) -> String {
    const UNITS: &[&str] = &["B","KiB","MiB","GiB","TiB","PiB","EiB"];
    let mut value = size as f64; let mut unit = 0;
    while value.abs() >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0; unit += 1;
    }
    if value.fract() == 0.0 { format!("{} {}", value as i64, UNITS[unit]) }
    else { format!("{:.1} {}", value, UNITS[unit]) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_downloader() {
        let mut d = Downloader::new();
        assert!(d.all_downloads_done()); assert_eq!(d.num_pending_downloads(), 0);
        assert!(!d.shutdown_requested); assert!(!d.shutdown_complete);
        let data = d.download(RequestDescription::new("https://x/f","/tmp/f"), 4, &|| true).unwrap();
        assert_eq!(data.len(), 4); assert!(d.all_downloads_done());
    }
    #[test] fn test_background_downloader() {
        let mut d = Downloader::new();
        assert!(d.subprocess_alive);
        d.shutdown();
        assert!(d.shutdown_requested); assert!(d.shutdown_complete);
        assert!(!d.subprocess_alive);
    }
    #[test] fn test_comparison() {
        let a = RequestDescription::new("u","d");
        assert_eq!(a, a.clone(), "Same instance");
        assert_eq!(a, RequestDescription::new("u","d"));
        assert_ne!(a, RequestDescription::new("u2","d"));
        assert_ne!(a, RequestDescription::new("u","d2"));
        // None/other-type safety is type-level in Rust; empty differs.
        assert_ne!(a, RequestDescription::new("",""));
    }
    #[test] fn test_hash() {
        let a = RequestDescription::new("u","d");
        assert_eq!(a.hash_value(), a.clone().hash_value(), "Same instance");
        assert_eq!(a.hash_value(), RequestDescription::new("u","d").hash_value());
        assert_ne!(a.hash_value(), RequestDescription::new("u2","d").hash_value());
        assert_ne!(RequestDescription::new("","").hash_value(),
                   RequestDescription::new("u","d").hash_value());
    }
    #[test] fn test_max_size() {
        let mut d = Downloader::new(); d.max_size = Some(10);
        assert_eq!(d.download(RequestDescription::new("u","d"), 11, &|| true),
                   Err(DownloadError::ContentLengthTooBig));
        assert!(d.download(RequestDescription::new("u","d"), 10, &|| true).is_ok());
    }
    #[test] fn test_start_stop() {
        let mut d = Downloader::new();
        assert!(!d.shutdown_requested); assert!(!d.shutdown_complete);
        assert!(d.subprocess_alive);
        d.shutdown();
        assert!(d.shutdown_requested); assert!(d.shutdown_complete);
        assert!(!d.subprocess_alive);
    }
    #[test] fn test_request_cancel() {
        let mut d = Downloader::new();
        let called = std::cell::Cell::new(false);
        let check = || { called.set(true); false };
        let r = d.download(RequestDescription::new("u","/tmp/never"), 100, &check);
        assert_eq!(r, Err(DownloadError::Cancelled));
        assert!(called.get(), "periodic check must run");
        assert!(d.all_downloads_done());
    }
    #[test] fn test_humanize_size() {
        assert_eq!(humanize_size(0), "0 B");
        assert_eq!(humanize_size(1), "1 B");
        assert_eq!(humanize_size(1023), "1023 B");
        assert_eq!(humanize_size(1024), "1 KiB");
        assert_eq!(humanize_size(1024_i64.pow(2)), "1 MiB");
        assert_eq!(humanize_size(1024_i64.pow(3)), "1 GiB");
        assert_eq!(humanize_size(1024_i64.pow(4)), "1 TiB");
        assert_eq!(humanize_size(1536), "1.5 KiB");
        assert_eq!(humanize_size(5046586573), "4.7 GiB");
        assert_eq!(humanize_size(50465865728), "47 GiB");
        assert_eq!(humanize_size(1024_i64.pow(7)), "1024 EiB");
        assert_eq!(humanize_size(-1), "-1 B");
        assert_eq!(humanize_size(-2 * 1024_i64.pow(2)), "-2 MiB");
    }
}
