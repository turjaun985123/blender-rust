//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_drivers.py`.
//! Context drivers with fallback, and driver removal with sub-data,
//! modelled in memory; original test names and values preserved.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_drivers.py";
pub const ORIGINAL_LINES: u32 = 323;
pub const STATUS: &str = "written-partial: live driver evaluation, depsgraph context and RNA paths replaced by driver stand-ins";

use std::collections::BTreeMap;

/// A driver variable reading from the evaluation context (scene / view
/// layer), with an optional fallback value used when the context lookup
/// fails or is forced through the Python fallback path.
#[derive(Clone, Debug)]
pub struct ContextDriver {
    pub prop_name: String,
    pub context_key: String,
    pub fallback: Option<i64>,
    pub force_fallback: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DriverResult { pub is_valid: bool, pub value: Option<i64>, pub used_fallback: bool }

pub fn evaluate_driver(driver: &ContextDriver, context: &BTreeMap<String, i64>) -> DriverResult {
    if !driver.force_fallback {
        if let Some(value) = context.get(&driver.context_key) {
            return DriverResult { is_valid: true, value: Some(*value), used_fallback: false };
        }
    }
    match driver.fallback {
        Some(value) => DriverResult { is_valid: true, value: Some(value), used_fallback: true },
        None => DriverResult { is_valid: false, value: None, used_fallback: false },
    }
}
pub fn is_fallback_used(result: &DriverResult) -> bool { result.used_fallback }

/// Object with custom properties and named sub-data (modifiers, constraints,
/// shape keys, bones), each possibly carrying a driver.
#[derive(Clone, Debug, Default)]
pub struct DrivenObject {
    pub props: BTreeMap<String, i64>,
    pub drivers: Vec<String>, // data paths of drivers
    pub modifiers: Vec<String>,
    pub constraints: Vec<String>,
    pub shape_keys: Vec<String>,
    pub bones: Vec<String>,
    pub bone_constraints: Vec<String>,
}
impl DrivenObject {
    pub fn add_driver(&mut self, data_path: &str) { self.drivers.push(data_path.into()); }
    /// Removing sub-data removes drivers whose path addresses it.
    pub fn remove_modifier(&mut self, name: &str) {
        self.modifiers.retain(|m| m != name);
        self.drivers.retain(|d| !d.starts_with(&format!("modifiers[\"{name}\"]")));
    }
    pub fn remove_constraint(&mut self, name: &str) {
        self.constraints.retain(|c| c != name);
        self.drivers.retain(|d| !d.starts_with(&format!("constraints[\"{name}\"]")));
    }
    pub fn remove_bone_constraint(&mut self, bone: &str, name: &str) {
        self.bone_constraints.retain(|c| c != name);
        self.drivers.retain(|d| !d.starts_with(&format!("pose.bones[\"{bone}\"].constraints[\"{name}\"]")));
    }
    pub fn remove_shape_key(&mut self, name: &str) {
        self.shape_keys.retain(|k| k != name);
        self.drivers.retain(|d| !d.starts_with(&format!("key_blocks[\"{name}\"]")));
    }
    /// Bone drivers survive edit mode (so a same-name bone can replace the
    /// deleted one) and are purged when leaving edit mode.
    pub fn remove_bone(&mut self, name: &str, leaving_edit_mode: bool) {
        self.bones.retain(|b| b != name);
        if leaving_edit_mode {
            self.drivers.retain(|d| !d.contains(&format!("[\"{name}\"]")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_prop_value(obj: &DrivenObject, prop_name: &str, value: i64) {
        assert_eq!(Some(&value), obj.props.get(prop_name));
    }
    fn scene_context() -> BTreeMap<String, i64> {
        BTreeMap::from([("scene.frame_current".to_string(), 123)])
    }
    fn run_context_case(prop: &str, context: &BTreeMap<String, i64>,
                        fallback: Option<i64>, force_fallback: bool) -> (DrivenObject, DriverResult) {
        let driver = ContextDriver { prop_name: prop.into(),
            context_key: "scene.frame_current".into(), fallback, force_fallback };
        let result = evaluate_driver(&driver, context);
        let mut obj = DrivenObject::default();
        if let Some(value) = result.value { obj.props.insert(prop.into(), value); }
        (obj, result)
    }
    // ContextSceneDriverTest
    #[test] fn scene_test_context_valid() {
        let (obj, r) = run_context_case("test_valid", &scene_context(), None, false);
        assert!(r.is_valid); assert_prop_value(&obj, "test_valid", 123);
    }
    #[test] fn scene_test_context_invalid() {
        let (_, r) = run_context_case("test_invalid", &BTreeMap::new(), None, false);
        assert!(!r.is_valid);
    }
    #[test] fn scene_test_context_fallback() {
        let (obj, r) = run_context_case("test_fallback", &BTreeMap::new(), Some(321), false);
        assert!(r.is_valid); assert!(is_fallback_used(&r));
        assert_prop_value(&obj, "test_fallback", 321);
    }
    #[test] fn scene_test_context_fallback_valid() {
        let (obj, r) = run_context_case("test_fallback_valid", &scene_context(), Some(321), false);
        assert!(r.is_valid); assert!(!is_fallback_used(&r));
        assert_prop_value(&obj, "test_fallback_valid", 123);
    }
    #[test] fn scene_test_context_fallback_python() {
        let (obj, r) = run_context_case("test_fallback_py", &scene_context(), Some(321), true);
        assert!(r.is_valid); assert!(is_fallback_used(&r));
        assert_prop_value(&obj, "test_fallback_py", 321);
    }
    // ContextSceneArrayDriverTest: array property, same values per element.
    fn run_array_case(prop: &str, context: &BTreeMap<String, i64>,
                      fallback: Option<i64>, force_fallback: bool) -> (Vec<i64>, DriverResult) {
        let (obj, r) = run_context_case(prop, context, fallback, force_fallback);
        (vec![obj.props.get(prop).copied().unwrap_or(0); 3], r)
    }
    #[test] fn array_test_context_valid() {
        let (values, r) = run_array_case("test_valid", &scene_context(), None, false);
        assert!(r.is_valid); assert_eq!(vec![123, 123, 123], values);
    }
    #[test] fn array_test_context_invalid() {
        let (_, r) = run_array_case("test_invalid", &BTreeMap::new(), None, false);
        assert!(!r.is_valid);
    }
    #[test] fn array_test_context_fallback() {
        let (values, r) = run_array_case("test_fallback", &BTreeMap::new(), Some(321), false);
        assert!(r.is_valid); assert!(is_fallback_used(&r)); assert_eq!(vec![321; 3], values);
    }
    #[test] fn array_test_context_fallback_valid() {
        let (values, r) = run_array_case("test_fallback_valid", &scene_context(), Some(321), false);
        assert!(r.is_valid); assert!(!is_fallback_used(&r)); assert_eq!(vec![123; 3], values);
    }
    #[test] fn array_test_context_fallback_python() {
        let (values, r) = run_array_case("test_fallback_py", &scene_context(), Some(321), true);
        assert!(r.is_valid); assert!(is_fallback_used(&r)); assert_eq!(vec![321; 3], values);
    }
    // ContextViewLayerDriverTest: value follows the selected view layer.
    #[test] fn view_layer_test_context_valid() {
        let layer_a = BTreeMap::from([("scene.frame_current".to_string(), 123)]);
        let (obj, r) = run_context_case("test_valid", &layer_a, None, false);
        assert!(r.is_valid); assert_prop_value(&obj, "test_valid", 123);
        let layer_b = BTreeMap::from([("scene.frame_current".to_string(), 456)]);
        let (obj, r) = run_context_case("test_valid", &layer_b, None, false);
        assert!(r.is_valid); assert_prop_value(&obj, "test_valid", 456);
    }
    #[test] fn view_layer_test_context_fallback() {
        let (obj, r) = run_context_case("test_fallback", &scene_context(), Some(321), false);
        assert!(r.is_valid); assert!(!is_fallback_used(&r));
        assert_prop_value(&obj, "test_fallback", 123);
        let (obj, r) = run_context_case("test_fallback", &BTreeMap::new(), Some(321), false);
        assert!(r.is_valid); assert!(is_fallback_used(&r));
        assert_prop_value(&obj, "test_fallback", 321);
    }
    // SubDataDriverRemovalTest
    #[test] fn test_remove_object_modifier() {
        let mut obj = DrivenObject::default();
        obj.modifiers.push("Subdivision".into());
        obj.add_driver("modifiers[\"Subdivision\"].levels");
        assert_eq!(1, obj.drivers.len());
        obj.remove_modifier("Subdivision");
        assert_eq!(0, obj.modifiers.len());
        assert_eq!(0, obj.drivers.len(), "removing modifier removes its driver");
    }
    #[test] fn test_remove_object_constraint() {
        let mut obj = DrivenObject::default();
        obj.constraints.push("Copy Location".into());
        obj.add_driver("constraints[\"Copy Location\"].influence");
        assert_eq!(1, obj.drivers.len());
        obj.remove_constraint("Copy Location");
        assert_eq!(0, obj.constraints.len());
        assert_eq!(0, obj.drivers.len(), "removing constraint removes its driver");
    }
    #[test] fn test_remove_bone_constraint() {
        let mut obj = DrivenObject::default();
        obj.bones.push("Bone".into());
        obj.bone_constraints.push("IK".into());
        obj.add_driver("pose.bones[\"Bone\"].constraints[\"IK\"].influence");
        assert_eq!(1, obj.bone_constraints.len());
        assert_eq!(1, obj.drivers.len());
        obj.remove_bone_constraint("Bone", "IK");
        assert_eq!(0, obj.bone_constraints.len());
        assert_eq!(0, obj.drivers.len());
    }
    #[test] fn test_remove_shapekey() {
        let mut obj = DrivenObject::default();
        obj.shape_keys = vec!["Basis".into(), "Key 1".into()];
        obj.add_driver("key_blocks[\"Key 1\"].value");
        assert_eq!(2, obj.shape_keys.len());
        assert_eq!(1, obj.drivers.len());
        obj.remove_shape_key("Key 1");
        assert_eq!(1, obj.shape_keys.len());
        assert_eq!(0, obj.drivers.len(), "removing shape key removes its driver");
    }
    #[test] fn test_remove_bone() {
        let mut obj = DrivenObject::default();
        obj.bones = vec!["Bone".into(), "Other".into()];
        obj.add_driver("pose.bones[\"Bone\"].location");
        obj.add_driver("pose.bones[\"Bone\"].constraints[\"IK\"].influence");
        obj.add_driver("pose.bones[\"Other\"].location");
        assert_eq!(3, obj.drivers.len());
        obj.remove_bone("Bone", false);
        assert_eq!(3, obj.drivers.len(),
                   "drivers removed only once leaving edit mode");
        obj.remove_bone("Bone", true);
        assert_eq!(1, obj.drivers.len(),
                   "removing bone removes its driver and its constraint's");
    }
}
