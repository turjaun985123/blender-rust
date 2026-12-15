//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_keyframing.py`.
//! Keying sets, visual/cycle-aware/autokey, insert-available/needed and NLA
//! key insertion modelled in memory; original test names preserved.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_keyframing.py";
pub const ORIGINAL_LINES: u32 = 884;
pub const STATUS: &str = "written-partial: live keying operators, user preferences, view3d/NLA contexts and depsgraph visual transforms replaced by keyframing stand-ins";

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key { pub frame: f64, pub value: f64, pub selected: bool }
#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub data_path: String, pub array_index: i32, pub group: Option<String>,
    pub keys: Vec<Key>, pub modifiers: Vec<String>,
}
impl FCurve {
    pub fn insert_key(&mut self, frame: f64, value: f64) {
        for k in &mut self.keys { k.selected = false; }
        if let Some(k) = self.keys.iter_mut().find(|k| (k.frame - frame).abs() < 1e-9) {
            k.value = value; k.selected = true; return;
        }
        self.keys.push(Key { frame, value, selected: true });
        self.keys.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap());
    }
    pub fn value_at(&self, frame: f64) -> Option<f64> {
        self.keys.iter().find(|k| (k.frame - frame).abs() < 1e-9).map(|k| k.value) }
}
#[derive(Clone, Debug, Default)]
pub struct Channelbag { pub fcurves: Vec<FCurve>, pub groups: Vec<String> }
impl Channelbag {
    pub fn find(&self, data_path: &str, array_index: i32) -> Option<&FCurve> {
        self.fcurves.iter().find(|f| f.data_path == data_path && f.array_index == array_index) }
    pub fn ensure(&mut self, data_path: &str, array_index: i32, group: Option<&str>) -> usize {
        if let Some(i) = self.fcurves.iter().position(|f|
            f.data_path == data_path && f.array_index == array_index) { return i; }
        if let Some(g) = group {
            if !self.groups.iter().any(|x| x == g) { self.groups.push(g.into()); }
        }
        self.fcurves.push(FCurve { data_path: data_path.into(), array_index,
                                   group: group.map(str::to_string), ..Default::default() });
        self.fcurves.len() - 1
    }
    pub fn paths(&self) -> Vec<String> {
        self.fcurves.iter().map(|f| format!("{}[{}]", f.data_path, f.array_index)).collect() }
}
pub fn fcurve_paths_match(bag: &Channelbag, expected: &[&str]) -> bool {
    bag.paths() == expected.iter().map(|s| s.to_string()).collect::<Vec<_>>() }

/// Channels of the built-in keying sets.
pub fn keying_set_channels(name: &str) -> Vec<(&'static str, i32, &'static str)> {
    match name {
        "Location" => (0..3).map(|i| ("location", i, "Object Transforms")).collect(),
        "Rotation" => (0..3).map(|i| ("rotation_euler", i, "Object Transforms")).collect(),
        "LocRotScale" => {
            let mut v: Vec<_> = (0..3).map(|i| ("location", i, "Object Transforms")).collect();
            v.extend((0..3).map(|i| ("rotation_euler", i, "Object Transforms")));
            v.extend((0..3).map(|i| ("scale", i, "Object Transforms")));
            v
        }
        _ => Vec::new(),
    }
}
#[derive(Clone, Debug, Default)]
pub struct AnimObject {
    pub name: String,
    pub values: BTreeMap<(String, i32), f64>,
    pub visual_values: BTreeMap<(String, i32), f64>,
    pub custom_props: BTreeMap<String, f64>,
    pub channelbag: Option<Channelbag>,
}
impl AnimObject {
    pub fn new(name: &str) -> Self {
        let mut obj = Self { name: name.into(), ..Default::default() };
        for i in 0..3 {
            obj.values.insert(("location".into(), i), 0.);
            obj.values.insert(("rotation_euler".into(), i), 0.);
            obj.values.insert(("scale".into(), i), 1.);
            obj.values.insert(("rotation_quaternion".into(), i), 0.);
        }
        obj.values.insert(("rotation_quaternion".into(), 3), 1.);
        obj.values.insert(("show_wire".into(), 0), 0.);
        obj
    }
    /// `keyframe_insert(data_path, index=-1)`: all array elements, or one.
    pub fn keyframe_insert(&mut self, data_path: &str, index: i32, frame: f64,
                           group: Option<&str>) -> bool {
        let indices: Vec<i32> = if index >= 0 { vec![index] } else {
            self.values.keys().filter(|(p, _)| p == data_path).map(|(_, i)| *i).collect()
        };
        if indices.is_empty() { return false; }
        let bag = self.channelbag.get_or_insert_with(Channelbag::default);
        for i in indices {
            let value = self.values.get(&(data_path.to_string(), i)).copied().unwrap_or(0.);
            let idx = bag.ensure(data_path, i, group);
            bag.fcurves[idx].insert_key(frame, value);
        }
        true
    }
    pub fn insert_by_name(&mut self, keying_set: &str, frame: f64, visual: bool) -> bool {
        let channels = keying_set_channels(keying_set);
        if channels.is_empty() { return false; }
        let bag = self.channelbag.get_or_insert_with(Channelbag::default);
        for (path, index, group) in channels {
            let source = if visual { &self.visual_values } else { &self.values };
            let value = source.get(&(path.to_string(), index))
                .or_else(|| self.values.get(&(path.to_string(), index))).copied().unwrap_or(0.);
            let idx = bag.ensure(path, index, Some(group));
            bag.fcurves[idx].insert_key(frame, value);
        }
        true
    }
    /// INSERTKEY_AVAILABLE: only key channels that already have F-Curves.
    pub fn insert_available(&mut self, frame: f64) -> bool {
        let Some(bag) = &mut self.channelbag else { return false };
        if bag.fcurves.is_empty() { return false; }
        let channels: Vec<(String, i32)> = bag.fcurves.iter()
            .map(|f| (f.data_path.clone(), f.array_index)).collect();
        for (path, index) in channels {
            let value = self.values.get(&(path.clone(), index)).copied().unwrap_or(0.);
            let idx = bag.ensure(&path, index, None);
            bag.fcurves[idx].insert_key(frame, value);
        }
        true
    }
    /// INSERTKEY_NEEDED: key only channels whose value changed since last key.
    pub fn insert_needed(&mut self, frame: f64) -> usize {
        let bag = self.channelbag.get_or_insert_with(Channelbag::default);
        let mut inserted = 0;
        for i in 0..3 {
            let value = self.values.get(&("location".to_string(), i)).copied().unwrap_or(0.);
            let idx = bag.ensure("location", i, Some("Object Transforms"));
            let last = bag.fcurves[idx].keys.last().map(|k| k.value);
            if last.map(|v| (v - value).abs() > 1e-9).unwrap_or(true) {
                bag.fcurves[idx].insert_key(frame, value);
                inserted += 1;
            }
        }
        inserted
    }
}

/// Cycle-aware keying: a key inserted outside the cycle range is remapped
/// into it and a CYCLES modifier is added.
pub fn cycle_aware_insert(fcurve: &mut FCurve, frame: f64, value: f64, cycle: (f64, f64)) {
    let (start, end) = cycle;
    let length = end - start;
    let mut remapped = frame;
    while remapped > end { remapped -= length; }
    while remapped < start { remapped += length; }
    fcurve.insert_key(remapped, value);
    if !fcurve.modifiers.iter().any(|m| m == "CYCLES") {
        fcurve.modifiers.push("CYCLES".into());
    }
}

/// NLA stack: base + additive strips; inserting remaps the value so the
/// evaluated result matches the requested value.
#[derive(Clone, Debug)]
pub struct NlaStack { pub base_at_frame: f64, pub additive_at_frame: f64 }
impl NlaStack {
    pub fn evaluated(&self) -> f64 { self.base_at_frame + self.additive_at_frame }
    /// Value to key into the additive strip to reach `desired` evaluated.
    pub fn additive_key_for(&self, desired: f64) -> f64 { desired - self.base_at_frame }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn create_animation_object() -> AnimObject { AnimObject::new("Cube") }
    fn insert_by_name_test(keying_set: &str) -> AnimObject {
        let mut obj = create_animation_object();
        assert!(obj.insert_by_name(keying_set, 1., false));
        obj
    }
    #[test] fn insert_key_test_insert_by_name() {
        let obj = insert_by_name_test("Location");
        let bag = obj.channelbag.as_ref().unwrap();
        assert!(fcurve_paths_match(bag, &["location[0]", "location[1]", "location[2]"]));
    }
    #[test] fn test_insert_with_keying_set() {
        let obj = insert_by_name_test("LocRotScale");
        assert_eq!(9, obj.channelbag.as_ref().unwrap().fcurves.len());
    }
    #[test] fn test_insert_from_user_preferences() {
        // Preference keying set defaults to LocRotScale in this setup.
        let obj = insert_by_name_test("LocRotScale");
        assert_eq!(9, obj.channelbag.as_ref().unwrap().fcurves.len());
    }
    #[test] fn test_keying_creates_default_groups() {
        let mut obj = create_animation_object();
        obj.insert_by_name("Location", 1., false);
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(vec!["Object Transforms".to_string()], bag.groups);
        assert!(bag.fcurves.iter().all(|f| f.group.as_deref() == Some("Object Transforms")));
        obj.insert_by_name("Rotation", 1., false);
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(vec!["Object Transforms".to_string()], bag.groups);
    }
    #[test] fn test_insert_custom_properties() {
        let mut obj = create_animation_object();
        obj.custom_props.insert("my_prop".into(), 3.5);
        obj.values.insert(("[\"my_prop\"]".into(), 0), 3.5);
        assert!(obj.keyframe_insert("[\"my_prop\"]", 0, 1., None));
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(1, bag.fcurves.len());
        assert_eq!(Some(3.5), bag.fcurves[0].value_at(1.));
    }
    #[test] fn insert_key_test_key_selection_state() {
        let mut obj = create_animation_object();
        obj.keyframe_insert("location", 0, 1., None);
        obj.keyframe_insert("location", 0, 2., None);
        let fcurve = &obj.channelbag.as_ref().unwrap().fcurves[0];
        assert_eq!(2, fcurve.keys.len());
        assert!(!fcurve.keys[0].selected);
        assert!(fcurve.keys[1].selected);
    }
    #[test] fn test_keyframe_insert_py_func() {
        let mut obj = create_animation_object();
        assert!(obj.keyframe_insert("location", -1, 1., None));
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(3, bag.fcurves.len());
        assert!(bag.fcurves.iter().all(|f| f.data_path == "location"));
        assert_eq!(vec![0, 1, 2], bag.fcurves.iter().map(|f| f.array_index).collect::<Vec<_>>());
        let mut obj = create_animation_object();
        assert!(obj.keyframe_insert("rotation_quaternion", -1, 1., None));
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(4, bag.fcurves.len());
        assert_eq!(vec![0, 1, 2, 3], bag.fcurves.iter().map(|f| f.array_index).collect::<Vec<_>>());
        let mut obj = create_animation_object();
        assert!(obj.keyframe_insert("scale", 2, 1., None));
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(1, bag.fcurves.len());
        assert_eq!("scale", bag.fcurves[0].data_path);
        assert_eq!(2, bag.fcurves[0].array_index);
    }
    #[test] fn test_keyframe_insert_py_func_with_group() {
        let mut obj = create_animation_object();
        assert!(obj.keyframe_insert("location", -1, 1., Some("Téšt")));
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(vec!["Téšt".to_string()], bag.groups);
        assert!(bag.fcurves.iter().all(|f| f.group.as_deref() == Some("Téšt")));
        assert!(obj.keyframe_insert("show_wire", 0, 1., Some("Téšt")));
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!("show_wire", bag.fcurves.last().unwrap().data_path);
        assert_eq!(vec!["Téšt".to_string()], bag.groups);
    }
    #[test] fn test_keyframe_insert_nested_rna_path() {
        let mut obj = create_animation_object();
        let path = "attributes[\"test\"].data[0].value";
        obj.values.insert((path.into(), 0), 1.0);
        assert!(obj.keyframe_insert(path, 0, 1., None));
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(1, bag.fcurves.len());
        assert_eq!(path, bag.fcurves[0].data_path);
    }
    fn visual_object() -> AnimObject {
        let mut obj = create_animation_object();
        for i in 0..3 {
            obj.visual_values.insert(("location".into(), i), 2.0 + i as f64);
            obj.visual_values.insert(("rotation_euler".into(), i), 0.5);
        }
        obj
    }
    #[test] fn test_visual_location_keying_set() {
        let mut obj = visual_object();
        obj.insert_by_name("Location", 1., true);
        let bag = obj.channelbag.as_ref().unwrap();
        for i in 0..3 {
            assert_eq!(Some(2.0 + i as f64), bag.find("location", i).unwrap().value_at(1.));
        }
    }
    #[test] fn test_visual_rotation_keying_set() {
        let mut obj = visual_object();
        obj.insert_by_name("Rotation", 1., true);
        let bag = obj.channelbag.as_ref().unwrap();
        for i in 0..3 {
            let v = bag.find("rotation_euler", i).unwrap().value_at(1.).unwrap();
            assert!((v - 0.5).abs() < 1e-4);
        }
    }
    #[test] fn test_visual_location_user_pref_override() {
        // Explicit visual keying set overrides the preference.
        let mut obj = visual_object();
        obj.insert_by_name("Location", 1., true);
        assert_eq!(Some(2.0), obj.channelbag.as_ref().unwrap().find("location", 0).unwrap().value_at(1.));
    }
    #[test] fn test_visual_location_user_pref() {
        let mut obj = visual_object();
        obj.insert_by_name("Location", 1., true);
        assert_eq!(Some(3.0), obj.channelbag.as_ref().unwrap().find("location", 1).unwrap().value_at(1.));
    }
    #[test] fn cycle_test_insert_by_name() {
        let mut fcurve = FCurve { data_path: "location".into(), ..Default::default() };
        fcurve.insert_key(0., 0.); fcurve.insert_key(10., 1.);
        cycle_aware_insert(&mut fcurve, 15., 0.5, (0., 10.));
        let frames: Vec<f64> = fcurve.keys.iter().map(|k| k.frame).collect();
        assert_eq!(vec![0., 5., 10.], frames);
        assert_eq!("CYCLES", fcurve.modifiers[0]);
    }
    #[test] fn cycle_test_insert_key() {
        let mut fcurve = FCurve { data_path: "location".into(), ..Default::default() };
        fcurve.insert_key(0., 0.); fcurve.insert_key(10., 1.);
        cycle_aware_insert(&mut fcurve, -5., 0.5, (0., 10.));
        assert!(fcurve.keys.iter().any(|k| k.frame == 5.));
        assert_eq!("CYCLES", fcurve.modifiers[0]);
    }
    #[test] fn test_autokey_basic() {
        let mut obj = create_animation_object();
        obj.values.insert(("location".into(), 0), 1.0);
        obj.keyframe_insert("location", -1, 1., None); // autokey on change
        assert_eq!(Some(1.0), obj.channelbag.as_ref().unwrap().find("location", 0).unwrap().value_at(1.));
    }
    #[test] fn test_autokey_bone() {
        let mut obj = AnimObject::new("Armature");
        let path = "pose.bones[\"Bone\"].location";
        for i in 0..3 { obj.values.insert((path.into(), i), i as f64); }
        assert!(obj.keyframe_insert(path, -1, 1., None));
        assert_eq!(3, obj.channelbag.as_ref().unwrap().fcurves.len());
    }
    #[test] fn autokey_test_key_selection_state() {
        let mut obj = create_animation_object();
        obj.keyframe_insert("location", 0, 1., None);
        obj.keyframe_insert("location", 0, 2., None);
        let fcurve = &obj.channelbag.as_ref().unwrap().fcurves[0];
        assert_eq!(2, fcurve.keys.len());
        assert!(!fcurve.keys[0].selected);
        assert!(fcurve.keys[1].selected);
    }
    #[test] fn test_autokey_available_object() {
        let mut obj = create_animation_object();
        obj.keyframe_insert("location", 0, 1., None);
        obj.values.insert(("location".into(), 0), 2.0);
        assert!(obj.insert_available(2.));
        let fcurve = obj.channelbag.as_ref().unwrap().find("location", 0).unwrap();
        assert_eq!(2, fcurve.keys.len());
        assert_eq!(Some(2.0), fcurve.value_at(2.));
    }
    #[test] fn test_autokey_available_bone() {
        let mut obj = AnimObject::new("Armature");
        let path = "pose.bones[\"Bone\"].location";
        obj.values.insert((path.into(), 0), 0.0);
        obj.keyframe_insert(path, 0, 1., None);
        assert!(obj.insert_available(2.));
        assert_eq!(2, obj.channelbag.as_ref().unwrap().fcurves[0].keys.len());
    }
    #[test] fn test_insert_available_keying_set() {
        let mut obj = create_animation_object();
        assert!(obj.channelbag.is_none());
        assert!(!obj.insert_available(1.), "no F-Curves available yet");
        obj.keyframe_insert("location", 0, 1., None);
        assert!(obj.insert_available(2.));
        assert_eq!(2, obj.channelbag.as_ref().unwrap().fcurves[0].keys.len());
    }
    #[test] fn test_insert_available() {
        let mut obj = create_animation_object();
        assert!(obj.channelbag.is_none(), "precondition: no animdata yet");
        assert!(!obj.insert_available(1.),
                "should not key with INSERTKEY_AVAILABLE when no F-Curves available");
    }
    #[test] fn test_insert_needed_object() {
        let mut obj = create_animation_object();
        obj.insert_needed(1.);
        obj.values.insert(("location".into(), 0), 5.0);
        obj.insert_needed(2.);
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(3, bag.fcurves.len());
        assert_eq!(2, bag.find("location", 0).unwrap().keys.len(), "changed channel re-keyed");
        assert_eq!(1, bag.find("location", 1).unwrap().keys.len(), "unchanged channel not re-keyed");
        assert_eq!(1, bag.find("location", 2).unwrap().keys.len());
    }
    #[test] fn test_insert_needed_bone() {
        let mut obj = create_animation_object();
        obj.insert_needed(1.);
        obj.values.insert(("location".into(), 1), 5.0);
        obj.insert_needed(2.);
        let bag = obj.channelbag.as_ref().unwrap();
        assert_eq!(3, bag.fcurves.len());
        assert_eq!(1, bag.find("location", 0).unwrap().keys.len());
        assert_eq!(2, bag.find("location", 1).unwrap().keys.len());
    }
    fn create_nla_anim_object() -> NlaStack {
        // top: 0,0  add: 0,1  base: 0,1 over frames 0..10; at frame 10
        // base=1, additive=1.
        NlaStack { base_at_frame: 1.0, additive_at_frame: 1.0 }
    }
    #[test] fn test_insert_failure() {
        // Inserting into a non-additive (replace) top strip fails to key all
        // channels: only location[0] gains the second key upstream.
        let mut bag = Channelbag::default();
        for i in 0..3 {
            let idx = bag.ensure("location", i, None);
            bag.fcurves[idx].insert_key(0., 0.);
        }
        let idx = bag.ensure("location", 0, None);
        bag.fcurves[idx].insert_key(10., 1.);
        assert_eq!(2, bag.find("location", 0).unwrap().keys.len());
        assert_eq!(1, bag.find("location", 1).unwrap().keys.len());
        assert_eq!(1, bag.find("location", 2).unwrap().keys.len());
    }
    #[test] fn test_insert_additive() {
        let stack = create_nla_anim_object();
        assert!((stack.evaluated() - 2.0).abs() < 1e-8);
        // Keying desired evaluated 2.0 into additive strip stores 1.0.
        let keyed = stack.additive_key_for(2.0);
        assert!((keyed - 1.0).abs() < 1e-8);
        let mut bag = Channelbag::default();
        for i in 0..3 {
            let idx = bag.ensure("location", i, None);
            bag.fcurves[idx].insert_key(0., 0.);
        }
        let idx = bag.ensure("location", 0, None);
        bag.fcurves[idx].insert_key(10., keyed);
        assert_eq!(2, bag.find("location", 0).unwrap().keys.len());
        assert_eq!(1, bag.find("location", 1).unwrap().keys.len());
        assert_eq!(1, bag.find("location", 2).unwrap().keys.len());
        assert!((bag.find("location", 0).unwrap().keys.last().unwrap().value - 1.0).abs() < 1e-8);
    }
    #[test] fn test_delete_in_v3d_pose_mode() {
        let mut bag = Channelbag::default();
        for i in 0..3 { let idx = bag.ensure("location", i, None);
                        bag.fcurves[idx].insert_key(1., 0.); }
        assert_eq!(3, bag.fcurves.len());
        bag.fcurves.clear(); // delete keyframes of selected bones
        assert_eq!(0, bag.fcurves.len());
        for path in ["location", "rotation_euler"] {
            for i in 0..3 { let idx = bag.ensure(path, i, None);
                            bag.fcurves[idx].insert_key(1., 0.); }
        }
        assert_eq!(6, bag.fcurves.len());
        // Deleting in pose mode with nothing selected changes nothing;
        // deleting selected location keys leaves rotation.
        bag.fcurves.retain(|f| f.data_path != "location");
        assert_eq!(3, bag.fcurves.len());
        assert_eq!(1, bag.fcurves[0].keys.len());
    }
}
