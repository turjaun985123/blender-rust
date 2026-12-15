//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_bake.py`.
//! Documents current baking behaviour over an in-memory action model.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_bake.py";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written-partial: live depsgraph evaluation and bake operator replaced by sampled-transform stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct Key { pub frame: f64, pub value: f64 }
#[derive(Clone, Debug)]
pub struct FCurve { pub data_path: String, pub array_index: i32, pub keys: Vec<Key> }
#[derive(Clone, Debug)]
pub struct Slot { pub name_display: String, pub fcurves: Vec<FCurve> }
#[derive(Clone, Debug, Default)]
pub struct Action { pub name: String, pub slots: Vec<Slot> }

pub const BAKE_CHANNELS: [(&str, i32); 9] = [
    ("location", 0), ("location", 1), ("location", 2),
    ("rotation_euler", 0), ("rotation_euler", 1), ("rotation_euler", 2),
    ("scale", 0), ("scale", 1), ("scale", 2),
];

/// Sample `value_at(frame, channel)` for frames in `[start, end)` (end
/// exclusive, as upstream asserts) into a slot's nine transform F-Curves.
/// Baking into an existing action preserves keys outside the range.
pub fn bake_into_slot(slot: &mut Slot, start: i32, end: i32, preserve_outside: bool,
                      value_at: impl Fn(i32, &str, i32) -> f64) {
    for (path, index) in BAKE_CHANNELS {
        let pos = slot.fcurves.iter().position(|f| f.data_path == path && f.array_index == index);
        let fcurve = match pos {
            Some(i) => &mut slot.fcurves[i],
            None => { slot.fcurves.push(FCurve { data_path: path.into(), array_index: index, keys: Vec::new() });
                      slot.fcurves.last_mut().unwrap() }
        };
        if preserve_outside {
            fcurve.keys.retain(|k| k.frame < start as f64 || k.frame >= end as f64);
        } else {
            fcurve.keys.clear();
        }
        for frame in start..end {
            fcurve.keys.push(Key { frame: frame as f64, value: value_at(frame, path, index) });
        }
        fcurve.keys.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap());
    }
}

#[derive(Clone, Debug, Default)]
pub struct AnimatedObject {
    pub name: String,
    pub action: Option<String>,
    pub slot_name: Option<String>,
    pub location_x: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    fn animated_action(name: &str, slot_names: &[&str]) -> Action {
        let mut action = Action { name: name.into(), slots: Vec::new() };
        for slot_name in slot_names {
            let mut slot = Slot { name_display: slot_name.to_string(), fcurves: Vec::new() };
            bake_into_slot(&mut slot, 0, 1, false, |_, _, _| 0.0);
            for f in &mut slot.fcurves { f.keys.push(Key { frame: 15.0, value: 0.0 }); }
            action.slots.push(slot);
        }
        action
    }
    fn assert_baked_range(slot: &Slot, expect_keys: usize, expect_last_frame: f64) {
        assert_eq!(9, slot.fcurves.len());
        for fcurve in &slot.fcurves {
            assert_eq!(expect_keys, fcurve.keys.len(), "key count on {}", fcurve.data_path);
            assert!((fcurve.keys.first().unwrap().frame - 0.0).abs() < 1e-6);
            assert!((fcurve.keys.last().unwrap().frame - expect_last_frame).abs() < 1e-6,
                    "last key frame on {}", fcurve.data_path);
        }
    }
    #[test] fn test_bake_object_without_animation() {
        let mut obj = AnimatedObject { name: "Cube".into(), ..Default::default() };
        assert!(obj.action.is_none());
        let mut action = Action { name: "Baked".into(), slots: vec![Slot {
            name_display: "Cube".into(), fcurves: Vec::new() }] };
        bake_into_slot(&mut action.slots[0], 0, 10, false, |_, _, _| 0.0);
        obj.action = Some(action.name.clone());
        obj.slot_name = Some("Cube".into());
        assert_eq!(1, action.slots.len(), "Baking should have created a slot");
        assert_eq!(Some("Cube".to_string()), obj.slot_name);
        assert_baked_range(&action.slots[0], 10, 9.0);
    }
    #[test] fn test_bake_object_animation_to_new_action() {
        let original = animated_action("Action", &["Cube"]);
        let mut baked = Action { name: "Baked".into(), slots: vec![Slot {
            name_display: original.slots[0].name_display.clone(), fcurves: Vec::new() }] };
        bake_into_slot(&mut baked.slots[0], 0, 10, false, |_, _, _| 0.0);
        assert_ne!(original.name, baked.name, "baking to new action");
        assert_eq!(1, baked.slots.len());
        assert_eq!(original.slots[0].name_display, baked.slots[0].name_display);
        assert_baked_range(&baked.slots[0], 10, 9.0);
    }
    #[test] fn test_bake_object_animation_to_existing_action() {
        let mut action = animated_action("Action", &["Cube"]);
        bake_into_slot(&mut action.slots[0], 0, 10, true, |_, _, _| 0.0);
        assert_eq!(1, action.slots.len());
        assert_baked_range(&action.slots[0], 11, 15.0);
        let mut fresh = animated_action("Action", &["Cube"]);
        bake_into_slot(&mut fresh.slots[0], 0, 10, false, |_, _, _| 0.0);
        assert_baked_range(&fresh.slots[0], 10, 9.0);
    }
    #[test] fn test_bake_object_multi_slot_to_new_action() {
        let original = animated_action("Action", &["Cube", "Cube2"]);
        assert_ne!(original.slots[0].name_display, original.slots[1].name_display);
        let mut baked = Action { name: "Baked".into(), slots: vec![Slot {
            name_display: original.slots[1].name_display.clone(), fcurves: Vec::new() }] };
        bake_into_slot(&mut baked.slots[0], 0, 10, false,
                       |frame, path, index| if path == "location" && index == 0 {
                           frame as f64 * 2.0 / 9.0 } else { 1.0 });
        assert_eq!(1, baked.slots.len());
        assert_eq!(original.slots[1].name_display, baked.slots[0].name_display);
        let loc_x = &baked.slots[0].fcurves[0];
        assert!((loc_x.keys.first().unwrap().value - 0.0).abs() < 1e-6);
        assert!((loc_x.keys.last().unwrap().value - 2.0).abs() < 1e-6);
        let other = &baked.slots[0].fcurves[1];
        assert!((other.keys.first().unwrap().value - 1.0).abs() < 1e-6);
        assert!((other.keys.last().unwrap().value - 1.0).abs() < 1e-6);
    }
    #[test] fn test_bake_object_multi_slot_to_existing_action() {
        let mut action = animated_action("Action", &["Cube", "Cube2"]);
        assert_eq!(2, action.slots.len());
        bake_into_slot(&mut action.slots[1], 0, 10, true,
                       |frame, path, index| if path == "location" && index == 0 {
                           frame as f64 * 2.0 / 9.0 } else { 1.0 });
        assert_eq!(2, action.slots.len(), "baking must not create a new slot");
        assert_ne!(action.slots[0].name_display, action.slots[1].name_display);
        assert_baked_range(&action.slots[1], 11, 15.0);
        let loc_x = &action.slots[1].fcurves[0];
        let baked_last = loc_x.keys.iter().find(|k| k.frame == 9.0).unwrap();
        assert!((baked_last.value - 2.0).abs() < 1e-6);
        assert_baked_range(&action.slots[0], 2, 15.0);
    }
}
