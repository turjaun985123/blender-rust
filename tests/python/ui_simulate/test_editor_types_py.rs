//! Opening every editor type and sub-mode variant in a grid of areas.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_editor_types.py";
pub const ORIGINAL_LINES: u32 = 212;
pub const STATUS: &str = "written-partial: RNA enum enumeration replaced by supplied variant specs; drawing replaced by region/setting validation";
use std::collections::{BTreeMap, BTreeSet};
pub const UNSETTABLE_EDITOR_TYPES: &[&str] = &["EMPTY","TOPBAR","STATUSBAR"];
/// (area type, space property, name prefix) for editors with sub-modes.
pub const VARIANT_SPECS: &[(&str,&str,&str)] = &[
    ("NODE_EDITOR","tree_type","NODE"), ("IMAGE_EDITOR","ui_mode","IMAGE"),
    ("DOPESHEET_EDITOR","ui_mode","DOPESHEET"), ("GRAPH_EDITOR","mode","GRAPH"),
    ("FILE_BROWSER","browse_mode","FILE_BROWSER"),
];
#[derive(Clone, Debug, PartialEq)]
pub struct Variant { pub name: String, pub area_type: String,
    pub settings: BTreeMap<String,String> }
pub fn editor_variants(area_types: &[String],
                       enum_items: &BTreeMap<String, Vec<String>>) -> Vec<Variant> {
    let mut variants = Vec::new();
    for area_type in area_types {
        if UNSETTABLE_EDITOR_TYPES.contains(&area_type.as_str()) { continue; }
        variants.push(Variant{name:area_type.clone(),area_type:area_type.clone(),settings:BTreeMap::new()});
        if let Some((_, prop, prefix)) = VARIANT_SPECS.iter().find(|(t,_,_)| t==area_type) {
            for ident in enum_items.get(*prop).cloned().unwrap_or_default() {
                if area_type=="IMAGE_EDITOR" && ident=="VIEW" { continue; }
                variants.push(Variant{name:format!("{prefix}:{ident}"),area_type:area_type.clone(),
                    settings:BTreeMap::from([(prop.to_string(), ident)])});
            }
        }
    }
    variants.push(Variant{name:"IMAGE:UV".into(),area_type:"IMAGE_EDITOR".into(),
        settings:BTreeMap::from([("ui_type".into(),"UV".into())])});
    let mut seen = BTreeSet::new();
    variants.retain(|v| seen.insert((v.area_type.clone(),
        v.settings.iter().map(|(k,val)| (k.clone(),val.clone())).collect::<Vec<_>>())));
    variants
}
#[derive(Clone, Debug)]
pub struct Area { pub area_type: String, pub x: i32, pub y: i32,
    pub regions: Vec<String>, pub settings: BTreeMap<String,String> }
pub fn sorted_grid_areas(areas: &[Area]) -> Vec<Area> {
    let mut v = areas.to_vec(); v.sort_by_key(|a| (-a.y, a.x)); v
}
pub fn apply_variant(area: &mut Area, variant: &Variant) {
    area.area_type = variant.area_type.clone();
    area.regions = vec!["WINDOW".into()];
    area.settings = variant.settings.clone();
}
pub fn validate(areas: &[Area], variants: &[Variant], apply_failures: &BTreeSet<String>) -> Vec<String> {
    let mut failures = Vec::new();
    for (area, variant) in areas.iter().zip(variants) {
        if apply_failures.contains(&variant.name) { continue; }
        if area.area_type != variant.area_type {
            failures.push(format!("{}: wrong editor type (expected {:?}, got {:?})",
                variant.name, variant.area_type, area.area_type)); continue;
        }
        if area.regions.is_empty() { failures.push(format!("{}: missing regions", variant.name)); continue; }
        if !area.regions.iter().any(|r| r=="WINDOW") {
            failures.push(format!("{}: missing WINDOW region", variant.name));
        }
        for (key, value) in &variant.settings {
            match area.settings.get(key) {
                Some(actual) if actual==value => {}
                Some(actual) => failures.push(format!(
                    "{}: setting {key:?} not retained (expected {value:?}, got {actual:?})", variant.name)),
                None => failures.push(format!("{}: error reading setting {key:?}", variant.name)),
            }
        }
    }
    failures
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_open_editor_types() {
        let area_types: Vec<String> = ["EMPTY","TOPBAR","STATUSBAR","VIEW_3D","NODE_EDITOR",
            "IMAGE_EDITOR","DOPESHEET_EDITOR","GRAPH_EDITOR","FILE_BROWSER","PROPERTIES"]
            .iter().map(|s|s.to_string()).collect();
        let enums = BTreeMap::from([
            ("tree_type".into(), vec!["ShaderNodeTree".into(),"CompositorNodeTree".into()]),
            ("ui_mode".into(), vec!["VIEW".into(),"PAINT".into(),"MASK".into()]),
            ("mode".into(), vec!["FCURVES".into(),"DRIVERS".into()]),
            ("browse_mode".into(), vec!["FILES".into(),"ASSETS".into()]),
        ]);
        let variants = editor_variants(&area_types, &enums);
        assert!(variants.iter().all(|v| !UNSETTABLE_EDITOR_TYPES.contains(&v.area_type.as_str())));
        assert!(variants.iter().any(|v| v.name=="IMAGE:UV"));
        assert!(!variants.iter().any(|v| v.name=="IMAGE:VIEW"));
        // Grid of areas, top-to-bottom then left-to-right.
        let mut areas: Vec<Area> = variants.iter().enumerate().map(|(i,_)| Area{
            area_type:String::new(),x:(i%8) as i32*100,y:1000-(i/8) as i32*100,
            regions:vec![],settings:BTreeMap::new()}).collect();
        areas = sorted_grid_areas(&areas);
        let mut part1 = Vec::new(); let mut apply_failures = BTreeSet::new();
        for (area, variant) in areas.iter_mut().zip(&variants) {
            apply_variant(area, variant);
            if area.regions.is_empty() {
                part1.push(format!("{}: no regions after open", variant.name));
                apply_failures.insert(variant.name.clone());
            }
        }
        let all = [part1, validate(&areas,&variants,&apply_failures)].concat();
        assert_eq!(all.len(), 0, "{} editor variant(s) failed:\n{}", all.len(), all.join("\n"));
    }
}
