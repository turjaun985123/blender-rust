//! Shared asset-library index constants.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/listing_common.py";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

use std::path::PathBuf;
pub const API_VERSION:u32=1;
pub const API_VERSIONED_SUBDIR:&str="_v1";
pub const ASSET_TOP_METADATA_FILENAME:&str="_asset-library-meta.json";
pub const ASSET_INDEX_JSON_FILENAME:&str="asset-index.json";
pub fn api_versioned(subpath:&str)->PathBuf{PathBuf::from(API_VERSIONED_SUBDIR).join(subpath)}
pub const API_VERSIONED_ASSET_INDEX_JSON_PATH:&str="_v1/asset-index.json";
#[cfg(test)] mod tests{use super::*;
 #[test] fn paths(){assert_eq!(api_versioned(ASSET_INDEX_JSON_FILENAME).to_string_lossy(),API_VERSIONED_ASSET_INDEX_JSON_PATH);}}
