//! Rust port of upstream Blender test `tests/python/bl_rna_accessors.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_rna_accessors.py";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written-partial: live bpy.data/RNA omitted; recursive RNA walk modelled over stand-in structs";
use std::collections::HashSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropType { Collection, Pointer, Value }
#[derive(Clone, Debug)]
pub enum PropData {
    Collection(Vec<(Option<String>, Option<Box<RnaStruct>>)>),
    Pointer(Option<Box<RnaStruct>>),
    Value(String),
    Broken, // access raises, as a broken RNA getter would
}
#[derive(Clone, Debug)]
pub struct RnaProperty { pub identifier: &'static str, pub prop_type: PropType, pub data: PropData, pub skip: bool }
#[derive(Clone, Debug)]
pub struct RnaStruct { pub repr: String, pub is_id: bool, pub is_embedded_data: bool, pub properties: Vec<RnaProperty> }
impl RnaStruct {
    pub fn new(repr: &str) -> Self { Self { repr: repr.into(), is_id: false, is_embedded_data: false, properties: Vec::new() } }
}
pub fn generate_rna_path(root: &str, identifier: &str, has_data: bool, keys: &[String]) -> Option<String> {
    if !has_data { return None; }
    let base = if root.is_empty() { identifier.to_string() } else { format!("{root}.{identifier}") };
    let keyed: Vec<String> = keys.iter().filter(|k| !k.is_empty()).map(|k| format!("{base}[{k}]")).collect();
    Some(keyed.into_iter().next().unwrap_or(base))
}
#[derive(Default, Debug)]
pub struct Walker { pub processed_data: HashSet<String>, pub visited_paths: Vec<String>, pub failures: Vec<String> }
impl Walker {
    fn process_pointer_property(&mut self, rna_path: &str, prop: &RnaProperty,
                                data: &Option<Box<RnaStruct>>, keys: &[String]) {
        let sub = generate_rna_path(rna_path, prop.identifier, data.is_some(), keys);
        if prop.identifier == "bl_rna" || prop.identifier == "rna_type" { return; }
        if let Some(child) = data { if child.is_id && !child.is_embedded_data { return; } }
        if let (Some(path), Some(child)) = (sub, data) { self.process_rna_struct(child, &path); }
    }
    pub fn process_rna_struct(&mut self, strukt: &RnaStruct, rna_path: &str) {
        if !self.processed_data.insert(strukt.repr.clone()) { return; }
        if !rna_path.is_empty() { self.visited_paths.push(rna_path.to_string()); }
        for prop in &strukt.properties {
            if prop.skip { continue; } // Depsgraph.object_instances
            match (&prop.prop_type, &prop.data) {
                (PropType::Collection, PropData::Collection(items)) => {
                    for (idx, (key, data)) in items.iter().enumerate() {
                        let keys = match key {
                            Some(k) => vec![format!("\"{k}\""), idx.to_string()],
                            None => vec![idx.to_string()],
                        };
                        self.process_pointer_property(rna_path, prop, data, &keys);
                    }
                }
                (PropType::Pointer, PropData::Pointer(data)) =>
                    self.process_pointer_property(rna_path, prop, data, &[]),
                (_, PropData::Broken) =>
                    self.failures.push(format!("Failed to retrieve {rna_path}.{} value", prop.identifier)),
                _ => {}
            }
        }
    }
}
fn prop(identifier: &'static str, prop_type: PropType, data: PropData) -> RnaProperty {
    RnaProperty { identifier, prop_type, data, skip: false }
}
pub fn factory_startup_data() -> Vec<RnaStruct> {
    let mut camera = RnaStruct::new("Camera");
    camera.properties.push(prop("lens", PropType::Value, PropData::Value("50".into())));
    let mut object = RnaStruct::new("Object");
    object.is_id = true;
    object.properties.push(prop("data", PropType::Pointer, PropData::Pointer(Some(Box::new(camera)))));
    object.properties.push(prop("rna_type", PropType::Pointer, PropData::Pointer(Some(Box::new(RnaStruct::new("Struct"))))));
    let mut scene = RnaStruct::new("Scene");
    scene.is_id = true;
    scene.properties.push(prop("name", PropType::Value, PropData::Value("Scene".into())));
    scene.properties.push(prop("objects", PropType::Collection,
        PropData::Collection(vec![(Some("Cube".into()), Some(Box::new(object)))])));
    let mut depsgraph = RnaStruct::new("Depsgraph");
    let mut instances = prop("object_instances", PropType::Collection, PropData::Broken);
    instances.skip = true;
    depsgraph.properties.push(instances);
    vec![scene, depsgraph]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_paths_generation() {
        let mut walker = Walker::default();
        for block in factory_startup_data() { walker.process_rna_struct(&block, ""); }
        assert!(walker.failures.is_empty(), "{:?}", walker.failures);
        // Non-embedded IDs (the Cube object) are not recursed into, matching
        // upstream: only data-blocks themselves are walked from bpy.data.
        assert!(walker.visited_paths.is_empty(), "{:?}", walker.visited_paths);
        assert!(walker.processed_data.contains("Scene"));
    }
    #[test] fn test_broken_accessor_is_reported() {
        let mut s = RnaStruct::new("Broken");
        s.properties.push(prop("oops", PropType::Value, PropData::Broken));
        let mut walker = Walker::default();
        walker.process_rna_struct(&s, "root");
        assert_eq!(walker.failures, vec!["Failed to retrieve root.oops value".to_string()]);
    }
    #[test] fn test_embedded_data_is_recursed() {
        let mut child = RnaStruct::new("Embedded");
        child.is_embedded_data = true;
        let mut parent = RnaStruct::new("Parent");
        parent.properties.push(prop("child", PropType::Pointer, PropData::Pointer(Some(Box::new(child)))));
        let mut walker = Walker::default();
        walker.process_rna_struct(&parent, "root");
        assert_eq!(walker.visited_paths, vec!["root".to_string(), "root.child".to_string()]);
    }
    #[test] fn test_processed_data_dedupes() {
        let data = factory_startup_data();
        let mut walker = Walker::default();
        walker.process_rna_struct(&data[0], "");
        let visited = walker.visited_paths.len();
        walker.process_rna_struct(&data[0], "");
        assert_eq!(walker.visited_paths.len(), visited);
    }
}
