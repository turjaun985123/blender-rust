//! CLI: download and parse a remote asset library index, polling the
//! downloader headlessly until done. The listing downloader is a
//! stand-in trait; argument parsing and the poll loop are ported.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/cli_listing_downloader.py";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: listing_downloader.RemoteAssetListingDownloader (stand-in)";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliArguments { pub url: String }
pub const SUBCOMMAND: &str = "download";
pub const SUBCOMMAND_HELP: &str = "Download and parse a remote asset library index";
pub const URL_HELP: &str = "URL of the remote asset library";
pub const DOWNLOAD_LOCATION: &str = "_asset_download_location";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiVersionError(pub String);
impl std::fmt::Display for ApiVersionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for ApiVersionError {}
/// _parse_cli_args: urlparse validation (errors only logged upstream).
pub fn parse_cli_args(url: &str) -> Result<CliArguments, String> {
    // urllib.parse.urlparse raises ValueError on invalid IPv6 etc.
    if url.contains('[') && !url.contains(']') {
        return Err("Invalid IPv6 URL".into());
    }
    if url.chars().any(|c| c.is_control()) {
        return Err("invalid URL specified".into());
    }
    Ok(CliArguments { url: url.to_string() })
}
pub trait ListingDownloader {
    fn download_and_process(&mut self);
    fn on_timer_event(&mut self);
    fn poll_interval(&self) -> f64;
    fn is_done(&self) -> bool;
}
/// cli_main: construct downloader at ./_asset_download_location, start,
/// poll with sleep until the done callback fires. Sleep is injected.
pub fn cli_main<D: ListingDownloader, S: FnMut(f64)>(
    url: &str, cwd: &str,
    make_downloader: &dyn Fn(&str, &str, &str) -> D,
    mut sleep: S,
) -> Result<String, String> {
    let arguments = parse_cli_args(url)?;
    let base_path = format!("{cwd}/{DOWNLOAD_LOCATION}");
    let mut downloader = make_downloader(&arguments.url, "", &base_path);
    downloader.download_and_process();
    while !downloader.is_done() {
        downloader.on_timer_event();
        sleep(downloader.poll_interval());
    }
    Ok("Done!".to_string())
}
/// add_cli_parser table entry.
pub const CLI_TABLE: &[(&str, &str)] = &[
    ("download", SUBCOMMAND_HELP),
    ("url", URL_HELP),
];
#[cfg(test)] mod tests { use super::*;
    struct Fake { polls: usize }
    impl ListingDownloader for Fake {
        fn download_and_process(&mut self) {}
        fn on_timer_event(&mut self) { self.polls += 1; }
        fn poll_interval(&self) -> f64 { 0.01 }
        fn is_done(&self) -> bool { self.polls >= 3 }
    }
    #[test] fn poll_until_done() {
        let mut sleeps = 0;
        let out = cli_main("https://example.test/lib", "/tmp",
            &|_, _, _| Fake { polls: 0 }, |_| sleeps += 1).unwrap();
        assert_eq!(out, "Done!");
        assert_eq!(sleeps, 3);
        assert!(parse_cli_args("https://[::1").is_err());
    } }
