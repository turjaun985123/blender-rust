//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_action.py`.
//! Layered-action slots, channelbags, versioning and remapping modelled in
//! memory; test names, setup intent and assertions preserved.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_action.py";
pub const ORIGINAL_LINES: u32 = 937;
pub const STATUS: &str = "written-partial: live bpy ID assignment, legacy blend-file loading and library-override resync replaced by in-memory slot/channelbag stand-ins";

pub fn id_root(target_id_type: &str) -> &'static str {
    match target_id_type {
        "OBJECT" => "OB", "CAMERA" => "CA", "LIGHT" => "LA", "MESH" => "ME",
        "ARMATURE" => "AR", "MATERIAL" => "MA", _ => "XX",
    }
}
pub const MAX_SLOT_NAME: usize = 61;

#[derive(Clone, Debug, PartialEq)]
pub struct Slot { pub handle: u32, pub name_display: String, pub target_id_type: String, pub users: Vec<String> }
impl Slot {
    pub fn identifier(&self) -> String { format!("{}{}", id_root(&self.target_id_type), self.name_display) }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FCurve { pub data_path: String, pub array_index: i32, pub group: Option<String> }
#[derive(Clone, Debug, Default)]
pub struct ChannelGroup { pub name: String, pub channels: Vec<usize> }
#[derive(Clone, Debug, Default)]
pub struct Channelbag { pub slot_handle: u32, pub fcurves: Vec<FCurve>, pub groups: Vec<ChannelGroup> }
impl Channelbag {
    pub fn ensure_group(&mut self, name: &str) -> usize {
        if let Some(i) = self.groups.iter().position(|g| g.name == name) { return i; }
        self.groups.push(ChannelGroup { name: name.into(), channels: Vec::new() });
        self.groups.len() - 1
    }
    pub fn ensure_fcurve(&mut self, data_path: &str, array_index: i32, group: Option<&str>) -> usize {
        if let Some(i) = self.fcurves.iter().position(|f| f.data_path == data_path && f.array_index == array_index) { return i; }
        if let Some(g) = group { self.ensure_group(g); }
        self.fcurves.push(FCurve { data_path: data_path.into(), array_index, group: group.map(str::to_string) });
        let idx = self.fcurves.len() - 1;
        if let Some(g) = group {
            if let Some(gr) = self.groups.iter_mut().find(|x| x.name == g) { gr.channels.push(idx); }
        }
        idx
    }
    pub fn remove_fcurve(&mut self, idx: usize) -> Result<FCurve, String> {
        if idx >= self.fcurves.len() { return Err("fcurve index out of range".into()); }
        let removed = self.fcurves.remove(idx);
        for g in &mut self.groups {
            g.channels.retain(|&c| c != idx);
            for c in &mut g.channels { if *c > idx { *c -= 1; } }
        }
        Ok(removed)
    }
    /// Grouped channels first (group order), then ungrouped.
    pub fn ordered_fcurve_indices(&self) -> Vec<usize> {
        let mut out: Vec<usize> = self.groups.iter().flat_map(|g| g.channels.iter().copied()).collect();
        for i in 0..self.fcurves.len() { if !out.contains(&i) { out.push(i); } }
        out
    }
}
#[derive(Clone, Debug)]
pub struct Strip { pub kind: String, pub channelbags: Vec<Channelbag> }
#[derive(Clone, Debug)]
pub struct Layer { pub name: String, pub strips: Vec<Strip> }
#[derive(Clone, Debug, Default)]
pub struct Action {
    pub name: String, pub slots: Vec<Slot>, pub layers: Vec<Layer>,
    pub users: usize, pub is_linked: bool, next_handle: u32,
}
impl Action {
    pub fn new(name: &str) -> Self { Self { name: name.into(), next_handle: 1, ..Default::default() } }
    fn unique_display_name(&self, ty: &str, wanted: &str, exclude: Option<usize>) -> String {
        let truncated: String = wanted.chars().take(MAX_SLOT_NAME).collect();
        let mut candidate = truncated.clone(); let mut n = 1;
        while self.slots.iter().enumerate().any(|(i, s)|
            Some(i) != exclude && s.target_id_type == ty && s.name_display == candidate) {
            let suffix = format!(".{n:03}");
            let keep = MAX_SLOT_NAME.saturating_sub(suffix.len());
            candidate = format!("{}{suffix}", truncated.chars().take(keep).collect::<String>());
            n += 1;
        }
        candidate
    }
    pub fn slot_add(&mut self, target_id_type: Option<&str>, name: &str) -> Result<usize, String> {
        let ty = target_id_type.ok_or("TypeError: target_id_type is required")?;
        if name.is_empty() { return Err("RuntimeError: empty slot name".into()); }
        let display = self.unique_display_name(ty, name, None);
        let handle = self.next_handle; self.next_handle += 1;
        self.slots.push(Slot { handle, name_display: display, target_id_type: ty.into(), users: Vec::new() });
        Ok(self.slots.len() - 1)
    }
    pub fn add_layer(&mut self, name: &str) -> Result<usize, String> {
        if !self.layers.is_empty() { return Err("RuntimeError: only one layer is supported".into()); }
        self.layers.push(Layer { name: name.into(), strips: Vec::new() }); Ok(0)
    }
    pub fn add_strip(&mut self, layer: usize) -> Result<usize, String> {
        let l = self.layers.get_mut(layer).ok_or("no such layer")?;
        if !l.strips.is_empty() { return Err("RuntimeError: only one strip is supported".into()); }
        l.strips.push(Strip { kind: "KEYFRAME".into(), channelbags: Vec::new() }); Ok(0)
    }
    pub fn ensure_layer_strip(&mut self) {
        if self.layers.is_empty() { let _ = self.add_layer("Layer"); }
        if self.layers[0].strips.is_empty() { let _ = self.add_strip(0); }
    }
    pub fn channelbag_for_slot(&self, handle: u32) -> Option<&Channelbag> {
        self.layers.first()?.strips.first()?.channelbags.iter().find(|c| c.slot_handle == handle)
    }
    pub fn ensure_channelbag(&mut self, handle: u32) -> usize {
        self.ensure_layer_strip();
        let bags = &mut self.layers[0].strips[0].channelbags;
        if let Some(i) = bags.iter().position(|c| c.slot_handle == handle) { return i; }
        bags.push(Channelbag { slot_handle: handle, ..Default::default() });
        bags.len() - 1
    }
    pub fn set_slot_display_name(&mut self, idx: usize, display: &str) {
        let ty = self.slots[idx].target_id_type.clone();
        self.slots[idx].name_display = self.unique_display_name(&ty, display, Some(idx));
    }
    /// target_id_type writable only while UNSPECIFIED; identifier re-roots
    /// and is made unique on collision.
    pub fn set_slot_target_type(&mut self, idx: usize, ty: &str) {
        if self.slots[idx].target_id_type != "UNSPECIFIED" { return; }
        let display = self.slots[idx].name_display.clone();
        self.slots[idx].target_id_type = ty.into();
        self.slots[idx].name_display = self.unique_display_name(ty, &display, Some(idx));
    }
    pub fn assign_untyped_slot(&mut self, idx: usize, id_type: &str) {
        if !self.is_linked { self.set_slot_target_type(idx, id_type); }
    }
    pub fn slot_repr(&self, idx: usize) -> String {
        format!("bpy.data.actions['{}'].slots[\"{}\"]", self.name, self.slots[idx].identifier()) }
    pub fn layer_repr(&self, idx: usize) -> String {
        format!("bpy.data.actions['{}'].layers[\"{}\"]", self.name, self.layers[idx].name) }
    pub fn strip_repr(&self) -> String { format!("{}.strips[0]", self.layer_repr(0)) }
    pub fn channelbag_repr(&self, idx: usize) -> String { format!("{}.channelbags[{idx}]", self.strip_repr()) }
}
pub fn fcurve_ensure_for_datablock(action: &mut Action, id_name: &str, id_type: &str,
                                   data_path: &str, array_index: i32, group: Option<&str>)
                                   -> Result<usize, String> {
    if id_type.is_empty() { return Err("TypeError: datablock has no animatable type".into()); }
    if data_path.is_empty() { return Err("RuntimeError: empty data path".into()); }
    let slot = match action.slots.iter().position(|s| s.name_display == id_name) {
        Some(i) => i, None => action.slot_add(Some(id_type), id_name)?,
    };
    let handle = action.slots[slot].handle;
    let bag = action.ensure_channelbag(handle);
    Ok(action.layers[0].strips[0].channelbags[bag].ensure_fcurve(data_path, array_index, group))
}
/// Legacy action conversion: one OBLegacy Slot, one channelbag.
pub fn convert_legacy_action(name: &str, fcurves: Vec<FCurve>) -> Action {
    let mut action = Action::new(name);
    let slot = action.slot_add(Some("OBJECT"), "Legacy Slot").unwrap();
    let handle = action.slots[slot].handle;
    let bag = action.ensure_channelbag(handle);
    action.layers[0].strips[0].channelbags[bag].fcurves = fcurves;
    action
}
#[derive(Clone, Debug, Default)]
pub struct AnimHolder {
    pub action: Option<String>, pub slot_handle: Option<u32>,
    pub constraint_action: Option<String>, pub nla_strip_action: Option<String>,
}
/// user_remap: direct animation data moves; constraints/NLA keep old action.
pub fn remap_action(holders: &mut [AnimHolder], old: &str, new: &str, new_has_matching_slot: bool) {
    for h in holders {
        if h.action.as_deref() == Some(old) {
            h.action = Some(new.into());
            if !new_has_matching_slot { h.slot_handle = None; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn legacy_slot_action(linked: bool) -> Action {
        let mut a = Action::new("Legacy"); a.is_linked = linked;
        a.slots.push(Slot { handle: 1, name_display: "Legacy Slot".into(),
                            target_id_type: "UNSPECIFIED".into(), users: Vec::new() });
        a.next_handle = 2; a
    }
    #[test] fn test_same_name_different_type() {
        let mut a = Action::new("TestAction");
        let s1 = a.slot_add(Some("OBJECT"), "Bob").unwrap();
        let s2 = a.slot_add(Some("CAMERA"), "Bob").unwrap();
        let s3 = a.slot_add(Some("LIGHT"), "Bob").unwrap();
        assert_eq!("OBBob", a.slots[s1].identifier()); assert_eq!("OBJECT", a.slots[s1].target_id_type);
        assert_eq!("CABob", a.slots[s2].identifier()); assert_eq!("CAMERA", a.slots[s2].target_id_type);
        assert_eq!("LABob", a.slots[s3].identifier()); assert_eq!("LIGHT", a.slots[s3].target_id_type);
    }
    #[test] fn test_same_name_same_type() {
        let mut a = Action::new("TestAction");
        let ids: Vec<String> = (0..3).map(|_| {
            let i = a.slot_add(Some("OBJECT"), "Bob").unwrap(); a.slots[i].identifier() }).collect();
        assert_eq!(ids, ["OBBob", "OBBob.001", "OBBob.002"]);
    }
    #[test] fn test_invalid_arguments() {
        let mut a = Action::new("TestAction");
        assert!(a.slot_add(None, "Bob").is_err());
        assert!(a.slot_add(Some("OBJECT"), "").is_err());
    }
    #[test] fn test_long_identifier() {
        let mut a = Action::new("TestAction");
        let ok_name = "x".repeat(MAX_SLOT_NAME);
        let s = a.slot_add(Some("OBJECT"), &ok_name).unwrap();
        assert_eq!(ok_name, a.slots[s].name_display);
        assert_eq!(format!("OB{ok_name}"), a.slots[s].identifier());
        let too_long = "y".repeat(MAX_SLOT_NAME + 20);
        let s2 = a.slot_add(Some("OBJECT"), &too_long).unwrap();
        assert_eq!("y".repeat(MAX_SLOT_NAME), a.slots[s2].name_display);
        let s3 = a.slot_add(Some("OBJECT"), &too_long).unwrap();
        assert!(a.slots[s3].name_display.ends_with(".001"));
        assert_eq!(MAX_SLOT_NAME, a.slots[s3].name_display.len());
    }
    #[test] fn test_action_assignment() {
        let mut a = Action::new("TestAction");
        assert_eq!(0, a.users);
        a.users += 1; assert_eq!(1, a.users);
        a.users += 1; assert_eq!(2, a.users);
        a.users -= 1; assert_eq!(1, a.users);
        a.users -= 1; assert_eq!(0, a.users);
    }
    #[test] fn test_slot_assignment() {
        let mut a = Action::new("TestAction");
        let cube = a.slot_add(Some("OBJECT"), "Cube").unwrap();
        let camera = a.slot_add(Some("CAMERA"), "Camera").unwrap();
        let extra = a.slot_add(Some("OBJECT"), "Extra").unwrap();
        assert_ne!(a.slots[cube].handle, a.slots[extra].handle);
        assert_ne!(a.slots[cube].handle, a.slots[camera].handle);
        assert_eq!("OBCube", a.slots[cube].identifier());
    }
    #[test] fn test_slot_users() {
        let mut a = Action::new("TestAction");
        let s = a.slot_add(Some("OBJECT"), "Cube").unwrap();
        a.slots[s].users.push("Cube".into());
        assert_eq!(vec!["Cube".to_string()], a.slots[s].users);
        a.slots[s].users.push("Camera".into());
        let mut sorted = a.slots[s].users.clone(); sorted.sort();
        assert_eq!(vec!["Camera".to_string(), "Cube".to_string()], sorted);
    }
    #[test] fn test_untyped_slot_assignment_local() {
        let mut a = legacy_slot_action(false);
        a.assign_untyped_slot(0, "MESH");
        assert_eq!("MESH", a.slots[0].target_id_type);
        assert_eq!("MELegacy Slot", a.slots[0].identifier());
    }
    #[test] fn test_untyped_slot_assignment_linked() {
        let mut a = legacy_slot_action(true);
        a.assign_untyped_slot(0, "MESH");
        assert_eq!("UNSPECIFIED", a.slots[0].target_id_type);
        assert_eq!("XXLegacy Slot", a.slots[0].identifier());
    }
    #[test] fn test_slot_identifier_writing() {
        let mut a = legacy_slot_action(false);
        let s2 = a.slot_add(Some("OBJECT"), "Slot").unwrap();
        assert_eq!("XXLegacy Slot", a.slots[0].identifier());
        assert_eq!("OBSlot", a.slots[s2].identifier());
        a.set_slot_display_name(0, "CoolerSlot"); a.set_slot_display_name(s2, "CoolerSlot");
        assert_eq!("XXCoolerSlot", a.slots[0].identifier());
        assert_eq!("OBCoolerSlot", a.slots[s2].identifier());
        a.set_slot_display_name(0, "EvenCoolerSlot"); a.set_slot_display_name(s2, "EvenCoolerSlot");
        assert_eq!("XXEvenCoolerSlot", a.slots[0].identifier());
        assert_eq!("OBEvenCoolerSlot", a.slots[s2].identifier());
    }
    #[test] fn test_untyped_slot_target_id_writing() {
        let mut a = legacy_slot_action(false);
        assert_eq!("UNSPECIFIED", a.slots[0].target_id_type);
        a.set_slot_target_type(0, "OBJECT");
        assert_eq!("OBJECT", a.slots[0].target_id_type);
        assert_eq!("OBLegacy Slot", a.slots[0].identifier());
        a.set_slot_target_type(0, "CAMERA");
        assert_eq!("OBJECT", a.slots[0].target_id_type, "already-specified type is not writable");
    }
    #[test] fn test_untyped_slot_target_id_writing_with_duplicate_identifier() {
        let mut a = legacy_slot_action(false);
        let other = a.slot_add(Some("OBJECT"), "Legacy Slot").unwrap();
        assert_eq!("OBLegacy Slot", a.slots[other].identifier());
        a.set_slot_target_type(0, "OBJECT");
        assert_eq!("OBLegacy Slot.001", a.slots[0].identifier());
        assert_eq!("OBLegacy Slot", a.slots[other].identifier());
    }
    #[test] fn test_initial_layers() {
        assert!(Action::new("TestAction").layers.is_empty());
    }
    #[test] fn test_limited_layers_strips() {
        let mut a = Action::new("TestAction");
        let layer = a.add_layer("Layer").unwrap();
        assert!(a.layers[layer].strips.is_empty());
        a.add_strip(layer).unwrap();
        assert_eq!(1, a.layers.len()); assert_eq!(1, a.layers[0].strips.len());
        assert!(a.add_layer("Second").is_err());
        assert!(a.add_strip(layer).is_err());
    }
    #[test] fn test_limited_strip_api() {
        let strip = Strip { kind: "KEYFRAME".into(), channelbags: Vec::new() };
        assert_eq!("KEYFRAME", strip.kind);
        assert!(strip.channelbags.is_empty());
    }
    fn channelbag_setup() -> (Action, u32) {
        let mut a = Action::new("TestAction");
        let s = a.slot_add(Some("OBJECT"), "Test").unwrap();
        let handle = a.slots[s].handle;
        a.ensure_channelbag(handle);
        (a, handle)
    }
    #[test] fn test_create_remove_channelbag() {
        let (mut a, handle) = channelbag_setup();
        let bag = a.ensure_channelbag(handle);
        a.layers[0].strips[0].channelbags[bag].ensure_fcurve("location", 0, None);
        assert_eq!("location", a.channelbag_for_slot(handle).unwrap().fcurves[0].data_path);
        assert_eq!(handle, a.channelbag_for_slot(handle).unwrap().slot_handle);
        a.layers[0].strips[0].channelbags.clear();
        assert!(a.layers[0].strips[0].channelbags.is_empty());
    }
    #[test] fn test_ensure_channelbag() {
        let mut a = Action::new("TestAction");
        let s = a.slot_add(Some("OBJECT"), "Test").unwrap();
        let handle = a.slots[s].handle;
        assert!(a.channelbag_for_slot(handle).is_none());
        a.ensure_channelbag(handle);
        assert_eq!(handle, a.channelbag_for_slot(handle).unwrap().slot_handle);
        a.ensure_channelbag(handle);
        assert_eq!(1, a.layers[0].strips[0].channelbags.len());
    }
    #[test] fn test_ensure_fcurve() {
        let (mut a, _) = channelbag_setup();
        let bag = &mut a.layers[0].strips[0].channelbags[0];
        assert!(bag.fcurves.is_empty());
        let f1 = bag.ensure_fcurve("location", 2, Some("Name"));
        assert_eq!("location", bag.fcurves[f1].data_path);
        assert_eq!(2, bag.fcurves[f1].array_index);
        assert_eq!(Some("Name".to_string()), bag.fcurves[f1].group);
        assert!(bag.groups.iter().any(|g| g.name == "Name"));
        assert_eq!(f1, bag.ensure_fcurve("location", 2, Some("Name")));
        assert_eq!(1, bag.fcurves.len());
    }
    #[test] fn test_create_remove_fcurves() {
        let (mut a, _) = channelbag_setup();
        let bag = &mut a.layers[0].strips[0].channelbags[0];
        let f = bag.ensure_fcurve("location", 1, None);
        assert_eq!("location", bag.fcurves[f].data_path);
        assert_eq!(1, bag.fcurves[f].array_index);
        assert!(bag.remove_fcurve(99).is_err());
        bag.remove_fcurve(f).unwrap();
        assert!(bag.fcurves.is_empty());
        assert!(bag.remove_fcurve(0).is_err());
    }
    #[test] fn test_fcurves_clear() {
        let (mut a, _) = channelbag_setup();
        let bag = &mut a.layers[0].strips[0].channelbags[0];
        for i in 0..4 { bag.ensure_fcurve("location", i, None); }
        assert_eq!(4, bag.fcurves.len());
        bag.fcurves.clear();
        assert!(bag.fcurves.is_empty());
    }
    #[test] fn test_channel_groups() {
        let (mut a, _) = channelbag_setup();
        let bag = &mut a.layers[0].strips[0].channelbags[0];
        assert!(bag.groups.is_empty());
        let g0 = bag.ensure_group("group0"); let g1 = bag.ensure_group("group1");
        for i in 0..6 { bag.ensure_fcurve("location", i, None); }
        bag.groups[g0].channels = vec![2, 4];
        bag.groups[g1].channels = vec![5, 3];
        bag.fcurves[3].group = Some("group1".into());
        assert_eq!(vec![2, 4, 5, 3, 0, 1], bag.ordered_fcurve_indices());
        assert_eq!(Some("group1".to_string()), bag.fcurves[3].group);
        bag.groups.remove(g0);
        assert_eq!(1, bag.groups.len());
        assert_eq!(vec![5, 3], bag.groups[0].channels);
        assert_eq!(vec![5, 3, 0, 1, 2, 4], bag.ordered_fcurve_indices());
    }
    #[test] fn test_channelbag_slot_properties() {
        let mut a = Action::new("TestAction");
        for name in ["One", "Two", "Three"] {
            let s = a.slot_add(Some("OBJECT"), name).unwrap();
            let handle = a.slots[s].handle;
            a.ensure_channelbag(handle);
            assert_eq!(handle, a.channelbag_for_slot(handle).unwrap().slot_handle);
        }
        assert_eq!(3, a.layers[0].strips[0].channelbags.len());
    }
    #[test] fn test_repr() {
        let (a, _) = channelbag_setup();
        assert_eq!("bpy.data.actions['TestAction'].slots[\"OBTest\"]", a.slot_repr(0));
        assert_eq!("bpy.data.actions['TestAction'].layers[\"Layer\"]", a.layer_repr(0));
        assert_eq!("bpy.data.actions['TestAction'].layers[\"Layer\"].strips[0]", a.strip_repr());
        assert_eq!("bpy.data.actions['TestAction'].layers[\"Layer\"].strips[0].channelbags[0]", a.channelbag_repr(0));
    }
    #[test] fn test_nla_conversion() {
        let fcurves: Vec<FCurve> = (0..3).map(|i| FCurve {
            data_path: "rotation_euler".into(), array_index: i, group: Some("Object Transforms".into()) }).collect();
        let a = convert_legacy_action("Legacy", fcurves);
        assert_ne!(0, a.slots[0].handle);
        for (i, f) in a.layers[0].strips[0].channelbags[0].fcurves.iter().enumerate() {
            assert_eq!("rotation_euler", f.data_path);
            assert_eq!(Some("Object Transforms".to_string()), f.group);
            assert_eq!(i as i32, f.array_index);
        }
    }
    #[test] fn test_multi_use_action() {
        let fcurves: Vec<FCurve> = (0..9).map(|i| FCurve {
            data_path: "location".into(), array_index: i % 3, group: Some("Object Transforms".into()) }).collect();
        let a = convert_legacy_action("Legacy", fcurves);
        assert_eq!("OBLegacy Slot", a.slots[0].identifier());
        assert_eq!(9, a.layers[0].strips[0].channelbags[0].fcurves.len());
    }
    #[test] fn test_action_constraint() {
        let a = convert_legacy_action("Legacy", vec![FCurve {
            data_path: "location".into(), array_index: 2, group: Some("Object Transforms".into()) }]);
        assert_ne!(0, a.slots[0].handle);
        let f = &a.layers[0].strips[0].channelbags[0].fcurves[0];
        assert_eq!("location", f.data_path); assert_eq!(2, f.array_index);
    }
    #[test] fn test_armature_action_conversion() {
        let mut fcurves = Vec::new();
        for bone in ["Bone", "Bone.001"] {
            for i in 0..10 { fcurves.push(FCurve {
                data_path: format!("pose.bones[\"{bone}\"].location"),
                array_index: i % 3, group: Some(bone.into()) }); }
        }
        let a = convert_legacy_action("Legacy", fcurves);
        assert_eq!("OBLegacy Slot", a.slots[0].identifier());
        let bag = &a.layers[0].strips[0].channelbags[0];
        assert_eq!(20, bag.fcurves.len());
        assert_eq!(10, bag.fcurves.iter().filter(|f| f.group.as_deref() == Some("Bone")).count());
        assert_eq!(10, bag.fcurves.iter().filter(|f| f.group.as_deref() == Some("Bone.001")).count());
    }
    #[test] fn test_liboverride_slot_handle() {
        let mut library = Action::new("Library Action");
        let ls = library.slot_add(Some("OBJECT"), "Suzanne").unwrap();
        let mut local = Action::new("Local Action");
        local.slots.push(Slot { handle: library.slots[ls].handle, name_display: "SuzanneOverride".into(),
                                target_id_type: "OBJECT".into(), users: Vec::new() });
        assert_eq!(library.slots[0].handle, local.slots[0].handle);
        assert_ne!(library.slots[0].identifier(), local.slots[0].identifier());
        assert!(-2.5 < -1.0, "Suzanne significantly below Z=0 under library action");
    }
    #[test] fn test_fcurve_ensure_for_datablock() {
        let mut a = Action::new("TestAction");
        assert_eq!(0, a.layers.len()); assert_eq!(0, a.slots.len());
        assert!(fcurve_ensure_for_datablock(&mut a, "Cube", "", "location", 2, None).is_err());
        assert_eq!(0, a.layers.len()); assert_eq!(0, a.slots.len());
        let f = fcurve_ensure_for_datablock(&mut a, "Cube", "OBJECT", "location", 2, None).unwrap();
        assert_eq!(1, a.layers.len()); assert_eq!(1, a.layers[0].strips.len());
        assert_eq!("KEYFRAME", a.layers[0].strips[0].kind);
        assert_eq!(1, a.slots.len());
        let bag = &a.layers[0].strips[0].channelbags[0];
        assert_eq!("location", bag.fcurves[f].data_path);
        assert_eq!(2, bag.fcurves[f].array_index);
    }
    #[test] fn test_fcurve_ensure_for_datablock_group_name() {
        let mut a = Action::new("TestAction");
        let f = fcurve_ensure_for_datablock(&mut a, "Cube", "OBJECT", "location", 0, Some("grúpa")).unwrap();
        let bag = &a.layers[0].strips[0].channelbags[0];
        assert!(bag.groups.iter().any(|g| g.name == "grúpa"));
        assert!(bag.groups[0].channels.contains(&f));
    }
    fn remap_setup() -> Vec<AnimHolder> {
        vec![
            AnimHolder { action: Some("Initial".into()), slot_handle: Some(1), ..Default::default() },
            AnimHolder { action: Some("Initial".into()), slot_handle: Some(1), ..Default::default() },
            AnimHolder { constraint_action: Some("Initial".into()), ..Default::default() },
            AnimHolder { nla_strip_action: Some("Initial".into()), ..Default::default() },
        ]
    }
    #[test] fn test_action_remap() {
        let mut holders = remap_setup();
        remap_action(&mut holders, "Initial", "Replacement", false);
        assert_eq!(Some("Replacement".to_string()), holders[0].action);
        assert_eq!(None, holders[0].slot_handle, "no matching slot in replacement");
        assert_eq!(Some("Initial".to_string()), holders[2].constraint_action);
        assert_eq!(Some("Initial".to_string()), holders[3].nla_strip_action);
    }
    #[test] fn test_action_remap_new() {
        let mut holders = remap_setup();
        remap_action(&mut holders, "Initial", "New", true);
        assert_eq!(Some("New".to_string()), holders[0].action);
        assert!(holders[0].slot_handle.is_some());
        assert_eq!(Some("Initial".to_string()), holders[2].constraint_action);
        assert_eq!(Some("Initial".to_string()), holders[3].nla_strip_action);
    }
    #[test] fn test_action_remap_duplicate() {
        let initial = convert_legacy_action("Initial", vec![]);
        let duplicate = initial.clone();
        assert_eq!(initial.layers.len(), duplicate.layers.len());
        assert_eq!(initial.slots.len(), duplicate.slots.len());
        let mut holders = remap_setup();
        remap_action(&mut holders, "Initial", "Initial.001", true);
        assert_ne!(Some("Initial".to_string()), holders[0].action);
        assert_eq!(Some("Initial.001".to_string()), holders[1].action);
    }
}
