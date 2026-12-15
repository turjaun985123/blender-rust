//! `blender -c asset_listing` entry point, late-importing the cli module
//! so it (and its dependencies) load only when actually used.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/__init__.py";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";
pub const SUBMODULES: &[&str] = &["asset_downloader", "blender_asset_library_openapi", "cli",
    "cli_listing_downloader", "cli_listing_generator", "cli_listing_generator_asset_finder",
    "cli_listing_generator_pagination", "hashing", "http_metadata", "json_parsing",
    "listing_asset_catalogs", "listing_common", "listing_downloader", "sync_mutex"];
/// Outcome of the late-imported `cli.main(args)` stand-in.
pub enum CliOutcome { Ok, SystemExitInt(i32), SystemExitOther, Raised(String) }
/// Port of `asset_listing_main`: int SystemExit codes pass through, other
/// SystemExit payloads become 2, other exceptions print a traceback and
/// become 1, success is 0.
pub fn asset_listing_main<F: FnOnce(&[String]) -> CliOutcome>(args: &[String], cli_main: F) -> i32 {
    match cli_main(args) {
        CliOutcome::Ok => 0,
        CliOutcome::SystemExitInt(code) => code,
        CliOutcome::SystemExitOther => 2,
        CliOutcome::Raised(traceback) => { eprintln!("{traceback}"); 1 }
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn exit_codes() {
        assert_eq!(asset_listing_main(&[], |_| CliOutcome::Ok), 0);
        assert_eq!(asset_listing_main(&[], |_| CliOutcome::SystemExitInt(7)), 7);
        assert_eq!(asset_listing_main(&[], |_| CliOutcome::SystemExitOther), 2);
        assert_eq!(asset_listing_main(&[], |_| CliOutcome::Raised("tb".into())), 1);
    } }
