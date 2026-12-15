//! Rust equivalent of upstream `keyframing_test.cc` scenarios: action
//! reuse, element selection, pose-bone paths, only-available/replace/
//! needed, optional frame/group, and NLA time remapping.
//! Stand-in: IDs own property maps and an optional layered action.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/keyframing_test.cc";
pub const ORIGINAL_LINES: u32 = 973;
pub const STATUS: &str = "written-partial: multi-user action sharing modelled by action name/slot bookkeeping rather than shared pointers";

use std::collections::HashMap;

pub const INSERTKEY_NEEDED: i16 = 1 << 0;
pub const INSERTKEY_REPLACE: i16 = 1 << 4;
pub const INSERTKEY_AVAILABLE: i16 = 1 << 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SingleKeyingResult {
    Success = 0,
    UnknownFailure,
    CannotCreateFcurve,
    NoKeyNeeded,
    CannotResolvePath,
}

#[derive(Clone, Debug, Default)]
pub struct CombinedKeyingResult {
    counts: HashMap<i32, i32>,
}
impl CombinedKeyingResult {
    fn add(&mut self, result: SingleKeyingResult) {
        *self.counts.entry(result as i32).or_default() += 1;
    }
    pub fn get_count(&self, result: SingleKeyingResult) -> i32 {
        self.counts.get(&(result as i32)).copied().unwrap_or(0)
    }
}

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub group_name: Option<String>,
    pub keys: Vec<(f32, f32)>,
}
impl FCurve {
    fn evaluate(&self, frame: f32) -> f32 {
        if frame <= self.keys[0].0 { return self.keys[0].1; }
        for pair in self.keys.windows(2) {
            if frame <= pair[1].0 {
                let t = (frame - pair[0].0) / (pair[1].0 - pair[0].0);
                return pair[0].1 + t * (pair[1].1 - pair[0].1);
            }
        }
        self.keys[self.keys.len() - 1].1
    }
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub handle: i32,
    pub identifier: String,
    pub idtype: String,
}

#[derive(Clone, Debug)]
pub struct Action {
    pub name: String,
    pub slots: Vec<Slot>,
    pub fcurves_by_slot: HashMap<i32, Vec<FCurve>>,
    pub user_count: i32,
}
impl Action {
    fn new(name: &str) -> Self {
        Self {
            name: name.into(), slots: Vec::new(),
            fcurves_by_slot: HashMap::new(), user_count: 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
    pub idtype: String,
    pub properties: HashMap<String, Vec<f32>>,
    pub action: Option<Action>,
    pub slot_handle: i32,
    /// NLA tweak remap offset (action frame = scene frame - offset).
    pub nla_frame_offset: f32,
}
impl Id {
    fn new(name: &str, idtype: &str) -> Self {
        Self {
            name: name.into(), idtype: idtype.into(),
            properties: HashMap::new(), action: None, slot_handle: 0,
            nla_frame_offset: 0.0,
        }
    }
    fn object() -> Self {
        let mut id = Self::new("OBCube", "OB");
        id.properties.insert("location".into(), vec![1.0, 2.0, 3.0]);
        id.properties.insert("rotation_euler".into(), vec![0.1, 0.2, 0.3]);
        id.properties.insert("scale".into(), vec![1.0, 1.0, 1.0]);
        id.properties.insert("hide_render".into(), vec![0.0]);
        id.properties.insert(
            "pose.bones[\"Bone\"].location".into(), vec![4.0, 5.0, 6.0]);
        id
    }
    fn fcurves(&self) -> &[FCurve] {
        match &self.action {
            Some(action) => action.fcurves_by_slot
                .get(&self.slot_handle).map(|v| v.as_slice()).unwrap_or(&[]),
            None => &[],
        }
    }
}

#[derive(Clone, Debug)]
pub struct RnaPath {
    pub path: String,
    pub index: Option<i32>,
}
impl RnaPath {
    fn new(path: &str) -> Self { Self { path: path.into(), index: None } }
    fn with_index(path: &str, index: i32) -> Self {
        Self { path: path.into(), index: Some(index) }
    }
}

fn default_group(path: &str) -> Option<String> {
    if let Some(rest) = path.strip_prefix("pose.bones[\"") {
        if let Some(end) = rest.find('"') {
            return Some(rest[..end].to_string());
        }
    }
    if path.contains("location") || path.contains("rotation") || path.contains("scale") {
        return Some("Object Transforms".into());
    }
    None
}

pub fn insert_keyframes(
    id: &mut Id,
    channel_group: Option<&str>,
    rna_paths: &[RnaPath],
    frame: Option<f32>,
    eval_time: f32,
    flag: i16,
) -> CombinedKeyingResult {
    let mut combined = CombinedKeyingResult::default();
    let scene_frame = frame.unwrap_or(eval_time);
    let fcurve_frame = scene_frame - id.nla_frame_offset;
    if id.action.is_none() {
        if flag & INSERTKEY_AVAILABLE != 0 {
            combined.add(SingleKeyingResult::CannotCreateFcurve);
            return combined;
        }
        let base = &id.name[2.min(id.name.len())..];
        id.action = Some(Action::new(&format!("{base}Action")));
    }
    // Ensure a suitable slot, reusing an existing one for this ID type.
    if id.slot_handle == 0 {
        let action = id.action.as_mut().unwrap();
        let existing = action.slots.iter()
            .find(|s| s.idtype == id.idtype).map(|s| s.handle);
        id.slot_handle = match existing {
            Some(handle) => handle,
            None => {
                let handle = action.slots.len() as i32 + 1;
                action.slots.push(Slot {
                    handle,
                    identifier: format!("{}Slot", id.idtype),
                    idtype: id.idtype.clone(),
                });
                handle
            }
        };
    }
    for rna_path in rna_paths {
        let Some(values) = id.properties.get(&rna_path.path).cloned() else {
            combined.add(SingleKeyingResult::CannotResolvePath);
            continue;
        };
        let indices: Vec<i32> = match rna_path.index {
            Some(index) => vec![index],
            None => (0..values.len() as i32).collect(),
        };
        for index in indices {
            let action = id.action.as_mut().unwrap();
            let bag = action.fcurves_by_slot.entry(id.slot_handle).or_default();
            let existing = bag.iter_mut().find(|f| {
                f.rna_path == rna_path.path && f.array_index == index
            });
            let fcu = match existing {
                Some(fcu) => fcu,
                None => {
                    if flag & (INSERTKEY_REPLACE | INSERTKEY_AVAILABLE) != 0 {
                        combined.add(SingleKeyingResult::CannotCreateFcurve);
                        continue;
                    }
                    bag.push(FCurve {
                        rna_path: rna_path.path.clone(),
                        array_index: index,
                        group_name: channel_group.map(|g| g.to_string())
                            .or_else(|| default_group(&rna_path.path)),
                        keys: Vec::new(),
                    });
                    bag.last_mut().unwrap()
                }
            };
            let value = values[index as usize];
            if flag & INSERTKEY_NEEDED != 0 && !fcu.keys.is_empty() {
                let needed = match fcu.keys.iter().find(|(f, _)| *f == fcurve_frame) {
                    Some((_, v)) => *v != value,
                    None => (fcu.evaluate(fcurve_frame) - value).abs() > f32::EPSILON,
                };
                if !needed {
                    combined.add(SingleKeyingResult::NoKeyNeeded);
                    continue;
                }
            }
            match fcu.keys.iter_mut().find(|(f, _)| *f == fcurve_frame) {
                Some(key) => key.1 = value,
                None => {
                    if flag & INSERTKEY_REPLACE != 0 {
                        combined.add(SingleKeyingResult::UnknownFailure);
                        continue;
                    }
                    let pos = fcu.keys.iter().position(|(f, _)| *f > fcurve_frame)
                        .unwrap_or(fcu.keys.len());
                    fcu.keys.insert(pos, (fcurve_frame, value));
                }
            }
            combined.add(SingleKeyingResult::Success);
        }
    }
    combined
}

#[cfg(test)]
mod tests {
    use super::*;

    fn successes(result: &CombinedKeyingResult) -> i32 {
        result.get_count(SingleKeyingResult::Success)
    }

    #[test]
    fn non_array_property() {
        let mut id = Id::object();
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::new("hide_render")], Some(1.0), 1.0, 0);
        assert_eq!(successes(&result), 1);
        assert_eq!(id.fcurves().len(), 1);
        assert_eq!(id.fcurves()[0].array_index, 0);
    }

    #[test]
    fn action_reuse() {
        let mut id = Id::object();
        insert_keyframes(&mut id, None, &[RnaPath::new("location")], Some(1.0), 1.0, 0);
        let name = id.action.as_ref().unwrap().name.clone();
        insert_keyframes(&mut id, None, &[RnaPath::new("scale")], Some(1.0), 1.0, 0);
        assert_eq!(id.action.as_ref().unwrap().name, name);
        assert_eq!(id.action.as_ref().unwrap().slots.len(), 1);
    }

    #[test]
    fn action_reuse_material() {
        let mut material = Id::new("MAMaterial", "MA");
        material.properties.insert("diffuse_color".into(), vec![1.0, 0.0, 0.0, 1.0]);
        insert_keyframes(&mut material, None, &[RnaPath::new("diffuse_color")],
                         Some(1.0), 1.0, 0);
        let slot_idtype = material.action.as_ref().unwrap().slots[0].idtype.clone();
        assert_eq!(slot_idtype, "MA");
        insert_keyframes(&mut material, None, &[RnaPath::new("diffuse_color")],
                         Some(5.0), 5.0, 0);
        assert_eq!(material.action.as_ref().unwrap().slots.len(), 1);
    }

    #[test]
    fn action_reuse_multiuser() {
        // Two IDs sharing one action (by name) get separate slots by type.
        let mut cube = Id::object();
        insert_keyframes(&mut cube, None, &[RnaPath::new("location")], Some(1.0), 1.0, 0);
        let mut shared = cube.action.clone().unwrap();
        shared.user_count = 2;
        let mut material = Id::new("MAMaterial", "MA");
        material.properties.insert("diffuse_color".into(), vec![1.0, 0.0, 0.0, 1.0]);
        material.action = Some(shared);
        insert_keyframes(&mut material, None, &[RnaPath::new("diffuse_color")],
                         Some(1.0), 1.0, 0);
        let action = material.action.as_ref().unwrap();
        assert_eq!(action.user_count, 2);
        assert_eq!(action.slots.len(), 2);
        assert_ne!(material.slot_handle, cube.slot_handle);
    }

    #[test]
    fn single_and_all_elements() {
        let mut id = Id::object();
        insert_keyframes(&mut id, None, &[RnaPath::with_index("location", 2)],
                         Some(1.0), 1.0, 0);
        assert_eq!(id.fcurves().len(), 1);
        assert_eq!(id.fcurves()[0].array_index, 2);
        let mut id = Id::object();
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::new("location")], Some(1.0), 1.0, 0);
        assert_eq!(successes(&result), 3);
        assert_eq!(id.fcurves().len(), 3);
    }

    #[test]
    fn pose_bone_paths() {
        for _ in 0..2 {
            // Both the pose-bone RNA pointer and owner-ID pointer forms
            // resolve to the same full path in this stand-in.
            let mut id = Id::object();
            let result = insert_keyframes(
                &mut id, None,
                &[RnaPath::new("pose.bones[\"Bone\"].location")],
                Some(1.0), 1.0, 0);
            assert_eq!(successes(&result), 3);
            assert_eq!(id.fcurves()[0].group_name.as_deref(), Some("Bone"));
        }
    }

    #[test]
    fn multiple_properties_and_ids() {
        let mut id = Id::object();
        let result = insert_keyframes(
            &mut id, None,
            &[RnaPath::new("location"), RnaPath::new("rotation_euler"),
              RnaPath::new("scale")],
            Some(1.0), 1.0, 0);
        assert_eq!(successes(&result), 9);
        let mut other = Id::object();
        other.name = "OBSphere".into();
        for target in [&mut id, &mut other] {
            insert_keyframes(target, None, &[RnaPath::new("location")],
                             Some(2.0), 2.0, 0);
        }
        assert!(id.action.is_some() && other.action.is_some());
    }

    #[test]
    fn only_available() {
        let mut id = Id::object();
        let result = insert_keyframes(&mut id, None, &[RnaPath::new("location")],
                                      Some(1.0), 1.0, INSERTKEY_AVAILABLE);
        assert_eq!(successes(&result), 0);
        assert!(id.action.is_none());
        insert_keyframes(&mut id, None, &[RnaPath::with_index("location", 0)],
                         Some(1.0), 1.0, 0);
        // Available-only keys existing curves but creates no new ones.
        let result = insert_keyframes(&mut id, None, &[RnaPath::new("location")],
                                      Some(2.0), 2.0, INSERTKEY_AVAILABLE);
        assert_eq!(successes(&result), 1);
        assert_eq!(id.fcurves().len(), 1);
    }

    #[test]
    fn only_replace() {
        let mut id = Id::object();
        insert_keyframes(&mut id, None, &[RnaPath::with_index("location", 0)],
                         Some(1.0), 1.0, 0);
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::with_index("location", 0)],
            Some(2.0), 2.0, INSERTKEY_REPLACE);
        assert_eq!(successes(&result), 0);
        id.properties.insert("location".into(), vec![9.0, 2.0, 3.0]);
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::with_index("location", 0)],
            Some(1.0), 1.0, INSERTKEY_REPLACE);
        assert_eq!(successes(&result), 1);
        assert_eq!(id.fcurves()[0].keys, [(1.0, 9.0)]);
    }

    #[test]
    fn only_needed() {
        let mut id = Id::object();
        insert_keyframes(&mut id, None, &[RnaPath::with_index("location", 0)],
                         Some(1.0), 1.0, 0);
        id.properties.insert("location".into(), vec![3.0, 2.0, 3.0]);
        insert_keyframes(&mut id, None, &[RnaPath::with_index("location", 0)],
                         Some(11.0), 11.0, 0);
        // Value 2.0 at frame 6 is already on the curve: not needed.
        id.properties.insert("location".into(), vec![2.0, 2.0, 3.0]);
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::with_index("location", 0)],
            Some(6.0), 6.0, INSERTKEY_NEEDED);
        assert_eq!(result.get_count(SingleKeyingResult::NoKeyNeeded), 1);
        assert_eq!(id.fcurves()[0].keys.len(), 2);
    }

    #[test]
    fn optional_frame_and_channel_group() {
        let mut id = Id::object();
        insert_keyframes(&mut id, Some("My Group"), &[RnaPath::new("location")],
                         None, 7.0, 0);
        assert_eq!(id.fcurves()[0].keys[0].0, 7.0);
        assert_eq!(id.fcurves()[0].group_name.as_deref(), Some("My Group"));
        let mut id = Id::object();
        insert_keyframes(&mut id, None, &[RnaPath::new("location")], None, 7.0, 0);
        assert_eq!(id.fcurves()[0].group_name.as_deref(), Some("Object Transforms"));
    }

    #[test]
    fn nla_time_remapping() {
        let mut id = Id::object();
        id.nla_frame_offset = 10.0;
        insert_keyframes(&mut id, None, &[RnaPath::with_index("location", 0)],
                         Some(15.0), 15.0, 0);
        assert_eq!(id.fcurves()[0].keys[0].0, 5.0);
    }
}
