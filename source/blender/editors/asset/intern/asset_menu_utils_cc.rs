//! Operator asset-reference properties, weak-ref resolution and catalog/asset menu drawing as layout actions.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_menu_utils.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_menu_utils.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 205;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetWeakReference { pub asset_library_type: i32,
    pub asset_library_identifier: String, pub relative_asset_identifier: String }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetRepresentation { pub name: String, pub weak_ref: AssetWeakReference,
    pub icon: i32, pub is_loaded: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct RnaPropertyDef { pub identifier: &'static str, pub label: &'static str,
    pub description: &'static str, pub kind: &'static str }
pub fn operator_asset_reference_props_register() -> Vec<RnaPropertyDef> {
    vec![
        RnaPropertyDef { identifier: "asset_library_type", label: "Asset Library Type",
            description: "Type of the asset library", kind: "enum" },
        RnaPropertyDef { identifier: "asset_library_identifier",
            label: "Asset Library Identifier",
            description: "Identifier of the asset library", kind: "string" },
        RnaPropertyDef { identifier: "relative_asset_identifier",
            label: "Relative Asset Identifier",
            description: "Relative identifier of the asset within its library", kind: "string" },
    ]
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorProps { pub asset_library_type: Option<i32>,
    pub asset_library_identifier: Option<String>,
    pub relative_asset_identifier: Option<String> }
pub fn operator_asset_reference_props_set(asset: &AssetRepresentation, props: &mut OperatorProps) {
    props.asset_library_type = Some(asset.weak_ref.asset_library_type);
    props.asset_library_identifier = Some(asset.weak_ref.asset_library_identifier.clone());
    props.relative_asset_identifier = Some(asset.weak_ref.relative_asset_identifier.clone());
}
pub fn operator_asset_reference_props_is_set(props: &OperatorProps) -> bool {
    props.asset_library_type.is_some() && props.asset_library_identifier.is_some()
        && props.relative_asset_identifier.is_some()
}
pub fn operator_asset_reference_props_get_weak_ref(props: &OperatorProps) -> AssetWeakReference {
    AssetWeakReference { asset_library_type: props.asset_library_type.unwrap_or(0),
        asset_library_identifier: props.asset_library_identifier.clone().unwrap_or_default(),
        relative_asset_identifier: props.relative_asset_identifier.clone().unwrap_or_default() }
}
pub fn find_asset_by_weak_ref<'a>(assets: &'a [AssetRepresentation],
                                  weak_ref: &AssetWeakReference)
    -> Option<&'a AssetRepresentation> {
    assets.iter().find(|a| &a.weak_ref == weak_ref)
}
#[derive(Clone, Debug, PartialEq)]
pub enum ResolveOutcome<'a> { Found(&'a AssetRepresentation), Loading, NotFound }
pub fn resolve_weak_ref<'a>(assets: &'a [AssetRepresentation], weak_ref: &AssetWeakReference,
                            library_loading: bool) -> ResolveOutcome<'a> {
    match find_asset_by_weak_ref(assets, weak_ref) {
        Some(a) => ResolveOutcome::Found(a),
        None if library_loading => ResolveOutcome::Loading,
        None => ResolveOutcome::NotFound,
    }
}
pub const LOADING_MESSAGE: &str = "Asset loading is unfinished";
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutAction {
    Column { context: Vec<(String, String)>, menu: String, label: String },
    AssetRow { label: String, icon: i32, enabled: bool, operator: Option<String>,
               props: OperatorProps },
    Label(String),
}
pub fn draw_menu_for_catalog(catalog_path: &str, catalog_name: &str, menu_name: &str)
    -> LayoutAction {
    LayoutAction::Column { context: vec![("asset_catalog_path".into(), catalog_path.into())],
        menu: menu_name.into(), label: catalog_name.into() }
}
pub fn draw_node_menu_for_catalog(catalog_path: &str, catalog_name: &str, menu_name: &str,
                                  operator_id: &str) -> LayoutAction {
    LayoutAction::Column { context: vec![("asset_catalog_path".into(), catalog_path.into()),
                                         ("operator_id".into(), operator_id.into())],
        menu: menu_name.into(), label: catalog_name.into() }
}
pub fn draw_asset_menu_item(asset: Option<&AssetRepresentation>, operator: Option<&str>)
    -> LayoutAction {
    match asset {
        None => LayoutAction::AssetRow { label: String::new(), icon: 0, enabled: false,
            operator: None, props: OperatorProps::default() },
        Some(asset) => {
            let mut props = OperatorProps::default();
            if operator.is_some() { operator_asset_reference_props_set(asset, &mut props); }
            LayoutAction::AssetRow { label: asset.name.clone(), icon: asset.icon,
                enabled: asset.is_loaded, operator: operator.map(|s| s.to_string()), props }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn asset() -> AssetRepresentation {
        AssetRepresentation { name: "Chair".into(),
            weak_ref: AssetWeakReference { asset_library_type: 100,
                asset_library_identifier: "Mine".into(),
                relative_asset_identifier: "a.blend/Object/Chair".into() },
            icon: 42, is_loaded: true }
    }
    #[test] fn props_roundtrip() {
        let a = asset();
        let mut props = OperatorProps::default();
        assert!(!operator_asset_reference_props_is_set(&props));
        operator_asset_reference_props_set(&a, &mut props);
        assert!(operator_asset_reference_props_is_set(&props));
        assert_eq!(operator_asset_reference_props_get_weak_ref(&props), a.weak_ref);
        assert_eq!(operator_asset_reference_props_register().len(), 3);
    }
    #[test] fn menu_items() {
        let a = asset();
        match draw_asset_menu_item(Some(&a), Some("object.add")) {
            LayoutAction::AssetRow { enabled, props, .. } => {
                assert!(enabled && operator_asset_reference_props_is_set(&props));
            }
            _ => panic!("expected row"),
        }
        assert!(matches!(draw_menu_for_catalog("Props", "Props", "MENU"),
                         LayoutAction::Column { .. }));
    }
}
