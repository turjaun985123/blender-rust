//! USD asset utilities interface: resolver copy/import, UDIM, textures dir, source-path property, relative paths.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_asset_utils.hh";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: ArResolver/ID modeled as stand-in records";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TexNameCollisionMode { Overwrite, UseExisting, Rename }

#[derive(Debug, Clone, Default)]
pub struct IdRecord {
    pub name: String,
    pub properties: std::collections::HashMap<String, String>,
}
