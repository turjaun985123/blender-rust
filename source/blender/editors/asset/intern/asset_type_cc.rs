//! Non-experimental asset ID types and supported filter flags.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_type.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_type.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 50;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType { Brush, Material, Collection, Object, Action, World, NodeTree, Scene, Other }
impl IdType {
    pub fn from_code(code: &str) -> Self {
        match code { "BR" => Self::Brush, "MA" => Self::Material, "GR" => Self::Collection,
            "OB" => Self::Object, "AC" => Self::Action, "WO" => Self::World,
            "NT" => Self::NodeTree, "SCE" => Self::Scene, _ => Self::Other }
    }
    pub fn filter_flag(self) -> i64 {
        match self { Self::Brush => 1 << 0, Self::Material => 1 << 1,
            Self::Collection => 1 << 2, Self::Object => 1 << 3, Self::Action => 1 << 4,
            Self::World => 1 << 5, Self::NodeTree => 1 << 6, Self::Scene => 1 << 7,
            Self::Other => 0 }
    }
}
pub const NON_EXPERIMENTAL: [IdType; 8] = [IdType::Brush, IdType::Material,
    IdType::Collection, IdType::Object, IdType::Action, IdType::World,
    IdType::NodeTree, IdType::Scene];
pub const FILTER_FLAGS_NON_EXPERIMENTAL: i64 = 0xff;
pub fn id_type_is_non_experimental(ty: IdType) -> bool { NON_EXPERIMENTAL.contains(&ty) }
pub fn id_type_is_supported(ty: IdType, extended_asset_browser: bool) -> bool {
    // The experimental flag currently does not widen the set upstream.
    let _ = extended_asset_browser;
    id_type_is_non_experimental(ty)
}
pub fn types_supported_as_filter_flags(extended_asset_browser: bool) -> i64 {
    let _ = extended_asset_browser;
    FILTER_FLAGS_NON_EXPERIMENTAL
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn supported_types() {
        assert!(id_type_is_supported(IdType::from_code("OB"), false));
        assert!(!id_type_is_supported(IdType::from_code("ME"), true));
        assert_eq!(NON_EXPERIMENTAL.iter().map(|t| t.filter_flag()).sum::<i64>(),
                   types_supported_as_filter_flags(false));
    }
}
