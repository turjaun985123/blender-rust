//! Supported asset ID types and filter-flag declarations.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_type.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_type.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdType { Brush, Material, Collection, Object, Action, World, NodeTree, Scene, Other }
impl IdType {
    pub fn code(self) -> &'static str { match self { Self::Brush => "BR", Self::Material => "MA",
        Self::Collection => "GR", Self::Object => "OB", Self::Action => "AC", Self::World => "WO",
        Self::NodeTree => "NT", Self::Scene => "SCE", Self::Other => "" } }
    pub fn filter_flag(self) -> i64 { match self { Self::Brush => 1 << 0, Self::Material => 1 << 1,
        Self::Collection => 1 << 2, Self::Object => 1 << 3, Self::Action => 1 << 4,
        Self::World => 1 << 5, Self::NodeTree => 1 << 6, Self::Scene => 1 << 7, Self::Other => 0 } }
}
pub const NON_EXPERIMENTAL: [IdType; 8] = [IdType::Brush, IdType::Material, IdType::Collection,
    IdType::Object, IdType::Action, IdType::World, IdType::NodeTree, IdType::Scene];
pub const ED_ASSET_TYPE_IDS_NON_EXPERIMENTAL_FLAGS: i64 = (1 << 0) | (1 << 1) | (1 << 2)
    | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 6) | (1 << 7);
pub fn id_type_is_non_experimental(ty: IdType) -> bool { NON_EXPERIMENTAL.contains(&ty) }
pub fn id_type_is_supported(ty: IdType, extended_asset_browser: bool) -> bool {
    // The experimental flag currently does not widen the set upstream.
    let _ = extended_asset_browser;
    id_type_is_non_experimental(ty)
}
pub fn types_supported_as_filter_flags(extended_asset_browser: bool) -> i64 {
    let _ = extended_asset_browser;
    ED_ASSET_TYPE_IDS_NON_EXPERIMENTAL_FLAGS
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flags() {
        assert!(id_type_is_non_experimental(IdType::Object));
        assert!(!id_type_is_supported(IdType::Other, false));
        assert!(!id_type_is_supported(IdType::Other, true));
        assert_eq!(NON_EXPERIMENTAL.iter().map(|t| t.filter_flag()).sum::<i64>(),
                   ED_ASSET_TYPE_IDS_NON_EXPERIMENTAL_FLAGS);
    }
}
