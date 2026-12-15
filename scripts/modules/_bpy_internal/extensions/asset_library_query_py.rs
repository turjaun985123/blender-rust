//! Asset library auth token query.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/extensions/asset_library_query.py";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written-partial: bl_pkg asset_auth_token_from_url omitted (stand-in callback); query contract ported";

pub const ALL_EXPORTS:&[&str]=&["token_from_asset_url"];
/// Access token of the extension repository an asset library was installed from,
/// or None when not from an extension / repository defines no token.
pub fn token_from_asset_url<F:Fn(&str)->Option<String>>(remote_url:&str,lookup:F)->Option<String>{
 lookup(remote_url)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn lookup(){assert_eq!(token_from_asset_url("https://x",|_|Some("t".into())),Some("t".into()));}}
