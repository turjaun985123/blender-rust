//! Download asset files and previews from a remote asset library.
//! Registry, queueing policy (assets FIFO x1, previews LIFO x5),
//! status machine, reporters, and URL/path safety are ported; the
//! background HTTP downloader and bpy WindowManager pings are
//! stand-in traits/callbacks.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/asset_downloader.py";
pub const ORIGINAL_LINES: u32 = 704;
pub const STATUS: &str = "written-partial: bpy WindowManager pings + background HTTP downloader process";
pub const ALL: &[&str] = &["download_asset_file", "downloader_status", "DownloadStatus"];
pub const PREVIEW_DOWNLOAD_AGE_THRESHOLD_SEC: u64 = 7 * 24 * 3600;
pub const DOWNLOAD_POLL_INTERVAL: f64 = 0.01;
pub const HTTP_METHOD: &str = "GET";
pub const HTTP_TIMEOUT_SEC: u64 = 300;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadStatus { Idle, Downloading, Finished, Failed, Cancelled }
impl DownloadStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Downloading => "downloading",
            Self::Finished => "finished",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueSide { Front, Back }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestDescription {
    pub method: String,
    pub url: String,
    pub response_headers: std::collections::HashMap<String, String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DownloadProgress { pub disk_bytes_written: u64 }
/// http_dl.DownloadReporter protocol.
pub trait DownloadReporter {
    fn download_starts(&mut self, req: &RequestDescription);
    fn already_downloaded(&mut self, req: &RequestDescription, local_file: &str);
    fn download_error(&mut self, req: &RequestDescription, local_file: &str, error: &str);
    fn download_progress(&mut self, req: &RequestDescription, progress: DownloadProgress);
    fn download_finished(&mut self, req: &RequestDescription, local_file: &str);
}
/// Background downloader stand-in.
pub trait BackgroundDownloader {
    fn start(&mut self);
    fn queue_download(&mut self, url: &str, to_path: &str, method: &str,
                      side: QueueSide) -> RequestDescription;
    fn cancel_download(&mut self, req: &RequestDescription);
    fn shutdown(&mut self);
    fn update(&mut self) -> Result<(), BgError>;
    fn num_pending_downloads(&self) -> usize;
    fn all_downloads_done(&self) -> bool;
    fn is_shutdown_requested(&self) -> bool;
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BgError { ProcessNotRunning, Other(String) }
/// hashing.url((url, hash)): append hash query for cache busting.
pub fn hashing_url(url: &str, hash: &str) -> String {
    let hash_value = hash.split_once(':').map(|(_, h)| h).unwrap_or(hash);
    let sep = if url.contains('?') { '&' } else { '?' };
    format!("{url}{sep}hash={hash_value}")
}
pub fn url_join(base: &str, rel: &str) -> String {
    if rel.starts_with("http://") || rel.starts_with("https://") {
        return rel.to_string();
    }
    if rel.starts_with('/') {
        // scheme://authority + rel
        if let Some(scheme_end) = base.find("://") {
            let rest = &base[scheme_end + 3..];
            let authority = rest.split('/').next().unwrap_or(rest);
            return format!("{}://{}{}", &base[..scheme_end], authority, rel);
        }
        return rel.to_string();
    }
    let base_dir = match base.rfind('/') {
        Some(pos) if pos > base.find("://").map(|i| i + 2).unwrap_or(0) => &base[..pos + 1],
        _ => return format!("{}/{}", base.trim_end_matches('/'), rel),
    };
    format!("{base_dir}{rel}")
}
pub fn quote_path(path: &str) -> String {
    let mut out = String::new();
    for c in path.chars() {
        if c.is_ascii_alphanumeric() || "/_.-~".contains(c) {
            out.push(c);
        } else {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}
pub struct AssetDownloader<B: BackgroundDownloader> {
    pub remote_url: String,
    pub local_path: String,
    pub http_headers: Vec<(String, String)>,
    pub num_parallel_downloads: usize,
    pub queue_side: QueueSide,
    pub status: DownloadStatus,
    pub error_message: String,
    pub num_assets_pending: usize,
    pub bg: Option<B>,
    pub timer_registered: bool,
    pub queue_empty_callbacks: usize,
    pub has_queue_empty_callback: bool,
    pub system_path_prefix: String,
}
impl<B: BackgroundDownloader> AssetDownloader<B> {
    pub fn new(remote_url: &str, auth_token: &str, local_path: &str,
               blender_version: (u32, u32), queue_side: QueueSide,
               num_parallel_downloads: usize, has_queue_empty_callback: bool) -> Self {
        let mut http_headers = vec![("X-Blender".to_string(),
            format!("{}.{}", blender_version.0, blender_version.1))];
        if !auth_token.is_empty() {
            http_headers.push(("Authorization".to_string(),
                format!("Bearer {auth_token}")));
        }
        Self {
            remote_url: remote_url.to_string(),
            local_path: local_path.to_string(),
            http_headers, num_parallel_downloads, queue_side,
            status: DownloadStatus::Idle,
            error_message: String::new(),
            num_assets_pending: 0,
            bg: None, timer_registered: false,
            queue_empty_callbacks: 0, has_queue_empty_callback,
            system_path_prefix: format!("{local_path}/.listing"),
        }
    }
    pub fn repr(&self) -> String {
        format!("AssetDownloader(remote_url={:?}, local_path={:?})",
            self.remote_url, self.local_path)
    }
    pub fn start(&mut self, make_bg: &dyn Fn() -> B) {
        if self.bg.is_none() {
            self.bg = Some(make_bg());
        }
        self.bg.as_mut().unwrap().start();
        self.timer_registered = true;
    }
    fn is_system_path(&self, path: &str) -> bool {
        path.starts_with(&self.system_path_prefix)
    }
    pub fn download_asset_file(&mut self, asset_url: &str, save_to: &str,
                               make_bg: &dyn Fn() -> B) -> Result<String, String> {
        if self.bg.is_none() {
            self.start(make_bg);
        }
        self.status = DownloadStatus::Downloading;
        self.queue_download(asset_url, save_to)
    }
    fn queue_download(&mut self, asset_url: &str, download_to_path: &str)
        -> Result<String, String> {
        let remote_url = url_join(&self.remote_url, asset_url);
        let download_to_path = if download_to_path.starts_with('/') {
            download_to_path.to_string()
        } else {
            format!("{}/{}", self.local_path, download_to_path)
        };
        if self.is_system_path(&download_to_path) {
            return Err(format!(
                "Asset at {remote_url} wants to be downloaded to {download_to_path}, which would overwrite local asset system files. Notify the owner of the asset library about this."));
        }
        let bg = self.bg.as_mut()
            .ok_or("downloads can only be queued when the bgdownloader is available")?;
        let descr = bg.queue_download(&remote_url, &download_to_path,
            HTTP_METHOD, self.queue_side);
        Ok(descr.url)
    }
    pub fn cancel_download(&mut self, full_asset_url: &str) {
        if let Some(bg) = &mut self.bg {
            bg.cancel_download(&RequestDescription {
                method: HTTP_METHOD.to_string(),
                url: full_asset_url.to_string(),
                response_headers: Default::default(),
            });
        }
    }
    fn shutdown_if_done(&mut self) {
        if self.num_assets_pending > 0 { return; }
        let is_done = self.bg.as_ref().is_none_or(|bg| bg.all_downloads_done());
        if !is_done { return; }
        self.status = DownloadStatus::Finished;
        if self.has_queue_empty_callback {
            self.queue_empty_callbacks += 1;
        }
        self.shutdown();
    }
    pub fn on_callback_error(&mut self, _req: &RequestDescription, _local: &str) {
        self.report(&["ERROR"], "Resource download had an issue, download aborted");
        self.status = DownloadStatus::Failed;
        self.shutdown();
    }
    pub fn report(&mut self, level: &[&str], message: &str) {
        if level.contains(&"ERROR") {
            self.error_message = message.to_string();
        }
    }
    pub fn cancel_and_shutdown(&mut self) {
        if self.status == DownloadStatus::Downloading {
            let pending = self.bg.as_ref()
                .map(|bg| bg.num_pending_downloads()).unwrap_or(0);
            self.status = if pending > 0 {
                DownloadStatus::Cancelled
            } else {
                DownloadStatus::Finished
            };
        }
        self.shutdown();
        if self.has_queue_empty_callback {
            self.queue_empty_callbacks += 1;
        }
    }
    pub fn shutdown(&mut self) {
        self.timer_registered = false;
        if let Some(bg) = &mut self.bg {
            bg.shutdown();
        }
        self.bg = None;
    }
    /// on_timer_event: poll; 0 deactivates the timer on process death.
    pub fn on_timer_event(&mut self) -> f64 {
        let Some(bg) = &mut self.bg else { return 0.0 };
        match bg.update() {
            Err(BgError::ProcessNotRunning) => {
                self.status = DownloadStatus::Failed;
                self.shutdown();
                return 0.0;
            }
            Err(BgError::Other(_)) => {}
            Ok(()) => {}
        }
        if matches!(self.status, DownloadStatus::Downloading | DownloadStatus::Idle) {
            let pending = self.bg.as_ref().unwrap().num_pending_downloads();
            self.status = if pending > 0 {
                DownloadStatus::Downloading
            } else {
                DownloadStatus::Idle
            };
        }
        DOWNLOAD_POLL_INTERVAL
    }
    // DownloadReporter protocol (self as reporter):
    pub fn rep_download_starts(&mut self, _req: &RequestDescription) {}
    pub fn rep_already_downloaded(&mut self, _req: &RequestDescription, _local: &str) {
        self.shutdown_if_done();
    }
    pub fn rep_download_error(&mut self, _req: &RequestDescription, _local: &str,
                              cancelled: bool) {
        if cancelled {
            if self.num_assets_pending > 0 {
                let n = self.num_assets_pending;
                self.report(&["WARNING"], &format!("Cancelled {n} pending download"));
            }
            self.status = DownloadStatus::Failed;
            self.shutdown();
            return;
        }
        self.shutdown_if_done();
    }
    pub fn rep_download_progress(&mut self, _req: &RequestDescription,
                                 _progress: DownloadProgress) {}
    pub fn rep_download_finished(&mut self, _req: &RequestDescription, _local: &str) {
        self.shutdown_if_done();
    }
}
/// WindowManager ping stand-in recording events.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pings(pub Vec<String>);
#[derive(Clone, Debug)]
pub struct AssetReporter {
    pub asset_library_url: String,
    pub pings: Pings,
}
impl DownloadReporter for AssetReporter {
    fn download_starts(&mut self, _req: &RequestDescription) {}
    fn already_downloaded(&mut self, req: &RequestDescription, local_file: &str) {
        self.pings.0.push(format!("asset_file_succeeded:{}:{}:{}",
            self.asset_library_url, req.url, local_file));
    }
    fn download_error(&mut self, req: &RequestDescription, local_file: &str, _e: &str) {
        self.pings.0.push(format!("asset_file_failed:{}:{}:{}",
            self.asset_library_url, req.url, local_file));
    }
    fn download_progress(&mut self, req: &RequestDescription, progress: DownloadProgress) {
        // RNA only supports signed 32-bit: split size into high/low.
        let high = progress.disk_bytes_written >> 31;
        let low = progress.disk_bytes_written & 0x7FFF_FFFF;
        self.pings.0.push(format!("asset_file_progress:{}:{high}:{low}", req.url));
    }
    fn download_finished(&mut self, req: &RequestDescription, local_file: &str) {
        self.pings.0.push(format!("asset_file_succeeded:{}:{}:{}",
            self.asset_library_url, req.url, local_file));
    }
}
#[derive(Clone, Debug, Default)]
pub struct PreviewReporter {
    pub pings: Pings,
    pub touched: Vec<String>,
    pub warnings: Vec<String>,
}
impl DownloadReporter for PreviewReporter {
    fn download_starts(&mut self, _req: &RequestDescription) {}
    fn already_downloaded(&mut self, _req: &RequestDescription, local_file: &str) {
        self.touched.push(local_file.to_string());
        self.pings.0.push(format!("loaded_new_preview:{local_file}"));
    }
    fn download_error(&mut self, _req: &RequestDescription, local_file: &str, _e: &str) {
        self.pings.0.push(format!("loaded_new_preview:{local_file}"));
    }
    fn download_progress(&mut self, _req: &RequestDescription, _p: DownloadProgress) {}
    fn download_finished(&mut self, req: &RequestDescription, local_file: &str) {
        let content_type = req.response_headers.get("content-type")
            .cloned().unwrap_or_default();
        if !content_type.is_empty() && !content_type.starts_with("image/") {
            self.warnings.push(format!(
                "Thumbnail URL {:?} has content type {:?}, expected an image",
                req.url, content_type));
        }
        self.touched.push(local_file.to_string());
        self.pings.0.push(format!("loaded_new_preview:{local_file}"));
    }
}
/// Per-library downloader registries (assets and previews separate).
pub struct Registries<B: BackgroundDownloader> {
    pub assets: std::collections::HashMap<String, AssetDownloader<B>>,
    pub previews: std::collections::HashMap<String, AssetDownloader<B>>,
    pub pings: Pings,
}
impl<B: BackgroundDownloader> Default for Registries<B> {
    fn default() -> Self {
        Self { assets: Default::default(), previews: Default::default(),
            pings: Pings::default() }
    }
}
impl<B: BackgroundDownloader> Registries<B> {
    fn get_or_create<'a>(
        map: &'a mut std::collections::HashMap<String, AssetDownloader<B>>,
        library_url: &str, auth_token: &str, local_path: &str,
        blender_version: (u32, u32), side: QueueSide, parallel: usize,
        has_callback: bool, make_bg: &dyn Fn() -> B,
    ) -> &'a mut AssetDownloader<B> {
        if let Some(existing) = map.get(library_url) {
            assert_eq!(existing.local_path, local_path,
                "This code assumes that remote asset libraries do not move on the local disk");
        }
        map.entry(library_url.to_string()).or_insert_with(|| {
            let mut d = AssetDownloader::new(library_url, auth_token, local_path,
                blender_version, side, parallel, has_callback);
            d.start(make_bg);
            d
        })
    }
    pub fn download_asset_file(
        &mut self, library_url: &str, auth_token: &str, local_path: &str,
        asset_url: &str, asset_hash: &str, save_to: &str,
        blender_version: (u32, u32), make_bg: &dyn Fn() -> B,
    ) -> Result<String, String> {
        let downloader = Self::get_or_create(&mut self.assets, library_url,
            auth_token, local_path, blender_version, QueueSide::Back, 1, true, make_bg);
        let asset_url = if asset_url.is_empty() {
            let relative = save_to.strip_prefix(&format!("{local_path}/"))
                .unwrap_or(save_to);
            quote_path(relative)
        } else {
            asset_url.to_string()
        };
        let download_url = hashing_url(&asset_url, asset_hash);
        downloader.download_asset_file(&download_url, save_to, make_bg)
    }
    /// Returns true when a fresh-enough preview already exists (ping only).
    pub fn download_preview(
        &mut self, library_url: &str, auth_token: &str, local_path: &str,
        preview_url: &str, preview_hash: &str, dst_filepath: &str,
        existing_age_sec: Option<f64>, blender_version: (u32, u32),
        make_bg: &dyn Fn() -> B,
    ) -> Result<bool, String> {
        if let Some(age) = existing_age_sec {
            if age < PREVIEW_DOWNLOAD_AGE_THRESHOLD_SEC as f64 {
                self.pings.0.push(format!("loaded_new_preview:{dst_filepath}"));
                return Ok(true);
            }
        }
        let downloader = Self::get_or_create(&mut self.previews, library_url,
            auth_token, local_path, blender_version, QueueSide::Front, 5, false, make_bg);
        let download_url = hashing_url(preview_url, preview_hash);
        downloader.download_asset_file(&download_url, dst_filepath, make_bg)?;
        Ok(false)
    }
    pub fn cancel_download(&mut self, library_url: &str, full_asset_url: &str) {
        if let Some(downloader) = self.assets.get_mut(library_url) {
            downloader.cancel_download(full_asset_url);
        }
    }
    pub fn cancel_download_all_assets(&mut self) {
        for downloader in self.assets.values_mut() {
            downloader.cancel_and_shutdown();
        }
    }
    pub fn downloader_status(&self, library_url: &str) -> Option<DownloadStatus> {
        self.assets.get(library_url).map(|d| d.status)
    }
    pub fn any_asset_downloading(&self) -> bool {
        self.assets.values().any(|d| d.status == DownloadStatus::Downloading)
    }
    pub fn on_asset_download_queue_empty(&mut self) {
        if self.any_asset_downloading() { return; }
        self.pings.0.push("finished_download_queue".to_string());
    }
}
#[cfg(test)] mod tests { use super::*;
    #[derive(Default)]
    struct FakeBg { pending: usize, queued: Vec<String> }
    impl BackgroundDownloader for FakeBg {
        fn start(&mut self) {}
        fn queue_download(&mut self, url: &str, _to: &str, _m: &str,
                          _s: QueueSide) -> RequestDescription {
            self.pending += 1;
            self.queued.push(url.to_string());
            RequestDescription { method: "GET".into(), url: url.to_string(),
                response_headers: Default::default() }
        }
        fn cancel_download(&mut self, _r: &RequestDescription) {}
        fn shutdown(&mut self) { self.pending = 0; }
        fn update(&mut self) -> Result<(), BgError> { Ok(()) }
        fn num_pending_downloads(&self) -> usize { self.pending }
        fn all_downloads_done(&self) -> bool { self.pending == 0 }
        fn is_shutdown_requested(&self) -> bool { false }
    }
    #[test] fn registry_flow() {
        let mut reg: Registries<FakeBg> = Registries::default();
        let url = reg.download_asset_file("https://lib.test/", "", "/cache",
            "", "SHA256:abc", "models/chair.blend", (5, 0), &FakeBg::default).unwrap();
        assert_eq!(url, "https://lib.test/models/chair.blend?hash=abc");
        assert_eq!(reg.downloader_status("https://lib.test/"),
            Some(DownloadStatus::Downloading));
        assert!(reg.any_asset_downloading());
        let fresh = reg.download_preview("https://lib.test/", "", "/cache",
            "thumb.webp", "SHA256:x", "/cache/thumb.webp",
            Some(60.0), (5, 0), &FakeBg::default).unwrap();
        assert!(fresh);
        reg.cancel_download_all_assets();
        assert_eq!(reg.downloader_status("https://lib.test/"),
            Some(DownloadStatus::Cancelled));
    } }
