//! Animation RNA: AnimData (action/slot assignment, NLA tracks, drivers),
//! KeyingSet/KeyingSetPath/KeyingSetInfo definitions and collection APIs,
//! keying-flag properties, enum tables and override-apply helpers,
//! modelled over stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_animation.cc";
pub const ORIGINAL_LINES: usize = 1831;
pub const STATUS: &str = "written-partial: real depsgraph tagging, Python KeyingSetInfo registration, driver/NLA evaluation and ID user counting need RNA/animrig runtime";

// DNA_anim_enums.h / DNA_anim_types.h values.
pub const INSERTKEY_NEEDED: i32 = 1 << 0;
pub const INSERTKEY_MATRIX: i32 = 1 << 1;
pub const INSERTKEY_REPLACE: i32 = 1 << 4;
pub const INSERTKEY_AVAILABLE: i32 = 1 << 10;
pub const KSP_GROUP_NAMED: i32 = 0;
pub const KSP_GROUP_NONE: i32 = 1;
pub const KSP_GROUP_KSNAME: i32 = 2;
pub const KSP_FLAG_WHOLE_ARRAY: i32 = 1 << 0;
pub const KEYINGSET_ABSOLUTE: i32 = 1 << 1;
pub const ADT_NLA_EVAL_OFF: i32 = 1 << 1;
pub const ADT_NLA_EDIT_ON: i32 = 1 << 2;
pub const ADT_CURVES_ALWAYS_VISIBLE: i32 = 1 << 17;
pub const ID_OB: i32 = ((b'B' as i32) << 8) | (b'O' as i32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}
const fn item(value: i32, identifier: &'static str, name: &'static str, description: &'static str) -> EnumItem {
    EnumItem { value, identifier, name, description }
}
pub const ENUM_KEYINGSET_PATH_GROUPING: &[EnumItem] = &[
    item(KSP_GROUP_NAMED, "NAMED", "Named Group", ""),
    item(KSP_GROUP_NONE, "NONE", "None", ""),
    item(KSP_GROUP_KSNAME, "KEYINGSET", "Keying Set Name", ""),
];
pub const ENUM_KEYING_FLAG: &[EnumItem] = &[
    item(INSERTKEY_NEEDED, "INSERTKEY_NEEDED", "Only Needed",
         "Only insert keyframes where they're needed in the relevant F-Curves"),
    item(INSERTKEY_MATRIX, "INSERTKEY_VISUAL", "Visual Keying",
         "Insert keyframes based on 'visual transforms'"),
];
pub const ENUM_KEYING_FLAG_API: &[EnumItem] = &[
    item(INSERTKEY_NEEDED, "INSERTKEY_NEEDED", "Only Needed",
         "Only insert keyframes where they're needed in the relevant F-Curves"),
    item(INSERTKEY_MATRIX, "INSERTKEY_VISUAL", "Visual Keying",
         "Insert keyframes based on 'visual transforms'"),
    item(INSERTKEY_REPLACE, "INSERTKEY_REPLACE", "Replace Existing", "Only replace existing keyframes"),
    item(INSERTKEY_AVAILABLE, "INSERTKEY_AVAILABLE", "Only Available",
         "Don't create F-Curves when they don't already exist"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
    pub sdna: &'static str,
    pub flag_bit: i32,
    pub negative: bool,
    pub label: &'static str,
    pub description: &'static str,
    pub range: Option<(f64, f64)>,
    pub default_value: Option<f64>,
    pub editable: bool,
    pub hidden: bool,
    pub overridable_library: bool,
}
const fn prop(identifier: &'static str, kind: &'static str, sdna: &'static str,
              label: &'static str, description: &'static str) -> PropDef {
    PropDef { identifier, kind, subtype: "", sdna, flag_bit: 0, negative: false,
              label, description, range: None, default_value: None,
              editable: true, hidden: false, overridable_library: false }
}
const fn flag_prop(identifier: &'static str, sdna: &'static str, bit: i32,
                   label: &'static str, description: &'static str) -> PropDef {
    PropDef { flag_bit: bit, ..prop(identifier, "bool", sdna, label, description) }
}

/// Shared keying-flag properties (KeyingSet, KeyingSetPath).
pub const COMMON_KEYING_FLAG_PROPS: &[PropDef] = &[
    flag_prop("use_insertkey_override_needed", "keyingoverride", INSERTKEY_NEEDED,
              "Override Insert Keyframes Default- Only Needed",
              "Override default setting to only insert keyframes where they are needed"),
    flag_prop("use_insertkey_override_visual", "keyingoverride", INSERTKEY_MATRIX,
              "Override Insert Keyframes Default - Visual",
              "Override default setting to insert keyframes based on 'visual transforms'"),
    flag_prop("use_insertkey_needed", "keyingflag", INSERTKEY_NEEDED,
              "Insert Keyframes - Only Needed",
              "Only insert keyframes where they're needed in the relevant F-Curves"),
    flag_prop("use_insertkey_visual", "keyingflag", INSERTKEY_MATRIX,
              "Insert Keyframes - Visual",
              "Insert keyframes based on 'visual transforms'"),
];

pub const KEYINGSET_INFO_PROPS: &[PropDef] = &[
    prop("bl_idname", "string", "idname", "ID Name", "Custom ID for the Keying Set"),
    prop("bl_label", "string", "name", "UI Name", ""),
    prop("bl_description", "string", "description", "Description", "A short description of the keying set"),
];
pub const KEYINGSET_PATH_PROPS: &[PropDef] = &[
    prop("id", "pointer<ID>", "id", "ID-Block", "ID-Block that keyframes for Keying Set should be added to (for Absolute Keying Sets only)"),
    PropDef { default_value: Some(ID_OB as f64),
              ..prop("id_type", "enum", "idtype", "ID Type", "Type of ID-block that can be used") },
    prop("group", "string", "group", "Group Name", "Name of Action Group to assign setting(s) for this path to"),
    prop("group_method", "enum", "groupmode", "Grouping Method", "Method used to define which Group-name to use"),
    prop("data_path", "string", "rna_path", "Data Path", "Path to property setting"),
    prop("array_index", "int", "array_index", "RNA Array Index", "Index to the specific setting if applicable"),
    flag_prop("use_entire_array", "flag", KSP_FLAG_WHOLE_ARRAY, "Entire Array",
              "When an 'array/vector' type is chosen (Location, Rotation, Color, etc.), entire array is to be used"),
];
pub const KEYINGSET_PROPS: &[PropDef] = &[
    prop("bl_idname", "string", "idname", "ID Name", "Custom ID for the Keying Set"),
    prop("bl_label", "string", "name", "UI Name", ""),
    prop("bl_description", "string", "description", "Description", "A short description of the keying set"),
    prop("type_info", "pointer<KeyingSetInfo>", "", "Type Info", "Callback function defines for built-in Keying Sets"),
    prop("paths", "collection<KeyingSetPath>", "paths", "Paths", "Keying Set Paths to define settings that get keyframed together"),
    PropDef { editable: false, ..flag_prop("is_path_absolute", "flag", KEYINGSET_ABSOLUTE, "Absolute",
              "Keying Set defines specific paths/settings to be keyframed (i.e. is not reliant on context info)") },
];
pub const ANIMDATA_PROPS: &[PropDef] = &[
    PropDef { overridable_library: true,
              ..prop("nla_tracks", "collection<NlaTrack>", "nla_tracks", "NLA Tracks", "Collection of NLA Tracks") },
    PropDef { overridable_library: true,
              ..prop("action", "pointer<Action>", "action", "Action", "Active Action for this data-block") },
    prop("action_extrapolation", "enum", "act_extendmode", "Action Extrapolation",
         "Action to take for gaps past the Active Action's range (when evaluating with NLA)"),
    prop("action_blend_type", "enum", "act_blendmode", "Action Blending",
         "Method used for combining Active Action's result with result of NLA stack"),
    PropDef { subtype: "FACTOR", range: Some((0.0, 1.0)), default_value: Some(1.0),
              ..prop("action_influence", "float", "act_influence", "Action Influence",
                     "Amount the Active Action contributes to the result of the NLA stack") },
    PropDef { hidden: true, ..prop("action_tweak_storage", "pointer<Action>", "tmpact",
              "Tweak Mode Action Storage", "Storage to temporarily hold the main action while in tweak mode") },
    PropDef { hidden: true, ..prop("action_slot_handle_tweak_storage", "int", "tmp_slot_handle",
              "Tweak Mode Action Slot Storage", "Storage to temporarily hold the main action slot while in tweak mode") },
    prop("drivers", "collection<FCurve>", "drivers", "Drivers", "The Drivers/Expressions for this data-block"),
    PropDef { negative: true, ..flag_prop("use_nla", "flag", ADT_NLA_EVAL_OFF,
              "NLA Evaluation Enabled", "NLA stack is evaluated when evaluating this block") },
    flag_prop("use_tweak_mode", "flag", ADT_NLA_EDIT_ON, "Use NLA Tweak Mode",
              "Whether to enable or disable tweak mode in NLA"),
    flag_prop("use_pin", "flag", ADT_CURVES_ALWAYS_VISIBLE, "Pin in Graph Editor", ""),
    prop("action_slot_handle", "int", "slot_handle", "Action Slot Handle",
         "A number that identifies which sub-set of the Action is considered to be for this data-block"),
    prop("last_slot_identifier", "string", "last_slot_identifier", "Last Action Slot Identifier",
         "The identifier of the most recently assigned action slot"),
    prop("action_slot", "pointer<ActionSlot>", "", "Action Slot",
         "The slot identifies which sub-set of the Action is considered to be for this data-block"),
    prop("action_suitable_slots", "collection<ActionSlot>", "", "Slots",
         "The list of slots in this animation data-block"),
];
/// Pointer added to every animatable data-block.
pub const ANIMDATA_COMMON: PropDef = PropDef { editable: false, overridable_library: true,
    ..prop("animation_data", "pointer<AnimData>", "adt", "Animation Data", "Animation data for this data-block") };

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub props: &'static [PropDef],
}
pub const STRUCTS: &[StructDef] = &[
    StructDef { identifier: "AnimData", sdna: "AnimData", label: "Animation Data",
        description: "Animation data for data-block", props: ANIMDATA_PROPS },
    StructDef { identifier: "KeyingSet", sdna: "KeyingSet", label: "Keying Set",
        description: "Settings that should be keyframed together", props: KEYINGSET_PROPS },
    StructDef { identifier: "KeyingSetPath", sdna: "KS_Path", label: "Keying Set Path",
        description: "Path to a setting for use in a Keying Set", props: KEYINGSET_PATH_PROPS },
    StructDef { identifier: "KeyingSetInfo", sdna: "KeyingSetInfo", label: "Keying Set Info",
        description: "Callback function defines for builtin Keying Sets", props: KEYINGSET_INFO_PROPS },
    StructDef { identifier: "KeyingSetPaths", sdna: "KeyingSet", label: "Keying set paths",
        description: "Collection of keying set paths",
        props: &[
            prop("active", "pointer<KeyingSetPath>", "", "Active Keying Set", "Active Keying Set used to insert/delete keyframes"),
            prop("active_index", "int", "active_path", "Active Path Index", "Current Keying Set index"),
        ] },
    StructDef { identifier: "NlaTracks", sdna: "AnimData", label: "NLA Tracks",
        description: "Collection of NLA Tracks",
        props: &[prop("active", "pointer<NlaTrack>", "", "Active Track", "Active NLA Track")] },
    StructDef { identifier: "AnimDataDrivers", sdna: "AnimData", label: "Drivers",
        description: "Collection of Driver F-Curves", props: &[] },
];

pub const FUNCTIONS: &[(&str, &str, &str)] = &[
    ("KeyingSetInfo", "poll", "Test if Keying Set can be used or not"),
    ("KeyingSetInfo", "iterator", "Call generate() on the structs which have properties to be keyframed"),
    ("KeyingSetInfo", "generate", "Add Paths to the Keying Set to keyframe the properties of the given data"),
    ("KeyingSetPaths", "add", "Add a new path for the Keying Set"),
    ("KeyingSetPaths", "remove", "Remove the given path from the Keying Set"),
    ("KeyingSetPaths", "clear", "Remove all the paths from the Keying Set"),
    ("KeyingSet", "refresh", "Refresh Keying Set to ensure that it is valid for the current context"),
    ("NlaTracks", "new", "Add a new NLA Track"),
    ("NlaTracks", "remove", "Remove a NLA Track"),
    ("AnimDataDrivers", "new", "Add a new driver"),
    ("AnimDataDrivers", "remove", "Remove a driver"),
    ("AnimDataDrivers", "from_existing", "Add a new driver given an existing one"),
    ("AnimDataDrivers", "find", "Find a driver F-Curve. Note that this function performs a linear scan of all driver F-Curves."),
    ("AnimData", "nla_tweak_strip_time_to_scene", "Convert a time value from the local time of the tweaked strip to scene time"),
    ("AnimData", "fix_paths_rename_all", "Rename the property paths in the animation system"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportList { pub errors: Vec<String> }

// ---- stand-in data ----
#[derive(Clone, Debug, PartialEq)]
pub struct ActionSlot {
    pub handle: i32,
    pub identifier: String,
    pub idtype: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub name: String,
    pub slots: Vec<ActionSlot>,
}
impl Action {
    pub fn slot_by_handle(&self, handle: i32) -> Option<&ActionSlot> {
        self.slots.iter().find(|s| s.handle == handle)
    }
    pub fn slot_by_identifier(&self, identifier: &str) -> Option<&ActionSlot> {
        self.slots.iter().find(|s| s.identifier == identifier)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub data_path: String,
    pub array_index: i32,
    pub driver_expression: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NlaTrack {
    pub name: String,
    pub active: bool,
    pub strips: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnimData {
    pub owner_name: String,
    pub owner_id_type: i32,
    pub action: Option<Action>,
    pub slot_handle: i32,
    pub last_slot_identifier: String,
    pub tmpact: Option<Action>,
    pub tmp_slot_handle: i32,
    pub act_extendmode: i32,
    pub act_blendmode: i32,
    pub act_influence: f32,
    pub flag: i32,
    pub nla_tracks: Vec<NlaTrack>,
    pub drivers: Vec<FCurve>,
    pub update_tagged: bool,
}
impl AnimData {
    pub fn new(owner_name: &str, owner_id_type: i32) -> Self {
        Self { owner_name: owner_name.into(), owner_id_type, action: None, slot_handle: 0,
               last_slot_identifier: String::new(), tmpact: None, tmp_slot_handle: 0,
               act_extendmode: 0, act_blendmode: 0, act_influence: 1.0, flag: 0,
               nla_tracks: Vec::new(), drivers: Vec::new(), update_tagged: false }
    }
    pub fn path(&self) -> String { "animation_data".to_string() }

    /// Assign an action: auto-select the slot matching the last identifier,
    /// else a suitable slot for this ID type, else none.
    pub fn set_action(&mut self, action: Option<Action>) {
        self.action = action;
        self.slot_handle = 0;
        if let Some(action) = &self.action {
            let chosen = action.slot_by_identifier(&self.last_slot_identifier)
                .or_else(|| action.slots.iter()
                    .find(|s| s.idtype == 0 || s.idtype == self.owner_id_type));
            if let Some(slot) = chosen {
                self.slot_handle = slot.handle;
                self.last_slot_identifier = slot.identifier.clone();
            }
        }
        self.update_tagged = true;
    }
    pub fn action_slot(&self) -> Option<&ActionSlot> {
        if self.slot_handle == 0 { return None; }
        self.action.as_ref().and_then(|a| a.slot_by_handle(self.slot_handle))
    }
    pub fn set_action_slot(&mut self, identifier: Option<&str>, reports: &mut ReportList) {
        match identifier {
            None => { self.slot_handle = 0; }
            Some(identifier) => {
                match self.action.as_ref().and_then(|a| a.slot_by_identifier(identifier)) {
                    Some(slot) => {
                        self.slot_handle = slot.handle;
                        self.last_slot_identifier = slot.identifier.clone();
                    }
                    None => reports.errors.push(format!(
                        "Slot '{identifier}' does not belong to the assigned Action")),
                }
            }
        }
        self.update_tagged = true;
    }
    pub fn set_action_slot_handle(&mut self, handle: i32) {
        if handle == 0 {
            self.slot_handle = 0;
        } else if let Some(slot) = self.action.as_ref().and_then(|a| a.slot_by_handle(handle)) {
            self.slot_handle = handle;
            self.last_slot_identifier = slot.identifier.clone();
        } else {
            self.slot_handle = 0;
        }
        self.update_tagged = true;
    }
    pub fn suitable_slots(&self) -> Vec<&ActionSlot> {
        match &self.action {
            None => Vec::new(),
            Some(action) => action.slots.iter()
                .filter(|s| s.idtype == 0 || s.idtype == self.owner_id_type).collect(),
        }
    }
    pub fn set_act_influence(&mut self, value: f32) {
        self.act_influence = value.clamp(0.0, 1.0);
        self.update_tagged = true;
    }
    pub fn use_nla(&self) -> bool { self.flag & ADT_NLA_EVAL_OFF == 0 }
    pub fn set_use_nla(&mut self, value: bool) {
        if value { self.flag &= !ADT_NLA_EVAL_OFF; } else { self.flag |= ADT_NLA_EVAL_OFF; }
        self.update_tagged = true;
    }
    pub fn use_tweak_mode(&self) -> bool { self.flag & ADT_NLA_EDIT_ON != 0 }
    /// Entering tweak mode stashes the action; leaving restores it.
    pub fn set_tweak_mode(&mut self, value: bool) {
        if value == self.use_tweak_mode() { return; }
        if value {
            self.tmpact = self.action.take();
            self.tmp_slot_handle = self.slot_handle;
            self.slot_handle = 0;
            self.flag |= ADT_NLA_EDIT_ON;
        } else {
            self.action = self.tmpact.take();
            self.slot_handle = self.tmp_slot_handle;
            self.tmp_slot_handle = 0;
            self.flag &= !ADT_NLA_EDIT_ON;
        }
        self.update_tagged = true;
    }
    pub fn use_pin(&self) -> bool { self.flag & ADT_CURVES_ALWAYS_VISIBLE != 0 }
    pub fn set_use_pin(&mut self, value: bool) {
        if value { self.flag |= ADT_CURVES_ALWAYS_VISIBLE; }
        else { self.flag &= !ADT_CURVES_ALWAYS_VISIBLE; }
    }

    // NLA tracks
    pub fn nla_track_new(&mut self, prev: Option<usize>) -> usize {
        let name = unique_name(
            &self.nla_tracks.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), "NlaTrack");
        let track = NlaTrack { name, active: false, strips: Vec::new() };
        let index = match prev {
            Some(p) if p < self.nla_tracks.len() => { self.nla_tracks.insert(p + 1, track); p + 1 }
            _ => { self.nla_tracks.push(track); self.nla_tracks.len() - 1 }
        };
        index
    }
    pub fn nla_track_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.nla_tracks.len() {
            reports.errors.push("NLA Track not found".into());
            return;
        }
        self.nla_tracks.remove(index);
    }
    pub fn nla_track_active(&self) -> Option<usize> {
        self.nla_tracks.iter().position(|t| t.active)
    }
    pub fn set_nla_track_active(&mut self, index: Option<usize>) {
        for (i, track) in self.nla_tracks.iter_mut().enumerate() {
            track.active = Some(i) == index;
        }
    }

    // Drivers
    pub fn driver_find(&self, data_path: &str, index: i32) -> Option<usize> {
        self.drivers.iter().position(|d| d.data_path == data_path && d.array_index == index)
    }
    pub fn driver_new(&mut self, data_path: &str, index: i32, reports: &mut ReportList)
        -> Option<usize>
    {
        if self.driver_find(data_path, index).is_some() {
            reports.errors.push(format!("Driver already exists for '{data_path}'"));
            return None;
        }
        self.drivers.push(FCurve { data_path: data_path.into(), array_index: index,
                                   driver_expression: String::new() });
        Some(self.drivers.len() - 1)
    }
    pub fn driver_from_existing(&mut self, source: &FCurve) -> usize {
        self.drivers.push(source.clone());
        self.drivers.len() - 1
    }
    pub fn driver_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.drivers.len() {
            reports.errors.push("Driver not found".into());
            return;
        }
        self.drivers.remove(index);
    }

    /// Override apply for tweak mode: re-apply the tweak flag through the
    /// setter so the action stash stays consistent.
    pub fn tweakmode_override_apply(&mut self, value: bool) -> bool {
        self.set_tweak_mode(value);
        true
    }
    /// Override apply for NLA tracks: replace the track list, keeping a
    /// single active track.
    pub fn nla_tracks_override_apply(&mut self, tracks: Vec<NlaTrack>) -> bool {
        self.nla_tracks = tracks;
        let mut seen_active = false;
        for track in &mut self.nla_tracks {
            if track.active && seen_active { track.active = false; }
            seen_active |= track.active;
        }
        self.update_tagged = true;
        true
    }
    /// Slot-handle override diff: emit when the action changed even if the
    /// numeric handle is the same.
    pub fn slot_handle_override_diff(action_a: Option<&str>, action_b: Option<&str>,
                                     handle_a: i32, handle_b: i32) -> bool {
        action_a != action_b || handle_a != handle_b
    }
}

// ---- Keying sets ----
#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSetPath {
    pub id_name: Option<String>,
    pub idtype: i32,
    pub group: String,
    pub groupmode: i32,
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i32,
    pub keyingflag: i32,
    pub keyingoverride: i32,
}
impl KeyingSetPath {
    pub fn use_entire_array(&self) -> bool { self.flag & KSP_FLAG_WHOLE_ARRAY != 0 }
    /// Group name this path keys into, by grouping method.
    pub fn effective_group(&self, keyingset_name: &str) -> Option<String> {
        match self.groupmode {
            KSP_GROUP_NAMED => Some(self.group.clone()),
            KSP_GROUP_KSNAME => Some(keyingset_name.to_string()),
            _ => None,
        }
    }
    /// Setting id_type clears a target ID of a different type.
    pub fn set_id_type(&mut self, idtype: i32, current_id_type: Option<i32>) {
        self.idtype = idtype;
        if current_id_type.is_some() && current_id_type != Some(idtype) {
            self.id_name = None;
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSet {
    pub idname: String,
    pub name: String,
    pub description: String,
    pub type_info: Option<String>,
    pub paths: Vec<KeyingSetPath>,
    pub active_path: i32,
    pub flag: i32,
    pub keyingflag: i32,
    pub keyingoverride: i32,
}
impl KeyingSet {
    pub fn new(name: &str) -> Self {
        Self { idname: String::new(), name: name.into(), description: String::new(),
               type_info: None, paths: Vec::new(), active_path: 0, flag: 0,
               keyingflag: 0, keyingoverride: 0 }
    }
    pub fn is_path_absolute(&self) -> bool { self.flag & KEYINGSET_ABSOLUTE != 0 }
    pub fn set_name(&mut self, name: &str) { self.name = name.to_string(); }

    pub fn paths_add(&mut self, target_id: &str, target_id_type: i32, data_path: &str,
                     index: i32, group_method: i32, group_name: &str) -> usize {
        self.paths.push(KeyingSetPath {
            id_name: Some(target_id.into()), idtype: target_id_type,
            group: group_name.into(), groupmode: group_method,
            rna_path: data_path.into(), array_index: index,
            flag: if index < 0 { KSP_FLAG_WHOLE_ARRAY } else { 0 },
            keyingflag: 0, keyingoverride: 0,
        });
        if self.is_path_absolute() { /* already absolute */ }
        else { self.flag |= KEYINGSET_ABSOLUTE; }
        self.paths.len() - 1
    }
    pub fn paths_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.paths.len() {
            reports.errors.push("Path not found in Keying Set".into());
            return;
        }
        self.paths.remove(index);
    }
    pub fn paths_clear(&mut self, reports: &mut ReportList) {
        if self.type_info.is_some() {
            reports.errors.push("Cannot clear paths of a built-in Keying Set".into());
            return;
        }
        self.paths.clear();
        self.active_path = 0;
    }
    pub fn active_path_index(&self) -> i32 {
        if self.paths.is_empty() { -1 }
        else { self.active_path.clamp(0, self.paths.len() as i32 - 1) }
    }
    pub fn set_active_path_index(&mut self, value: i32) {
        self.active_path = if self.paths.is_empty() { 0 }
            else { value.clamp(0, self.paths.len() as i32 - 1) };
    }
    pub fn active_path_index_range(&self) -> (i32, i32) {
        (0, (self.paths.len() as i32 - 1).max(0))
    }
}

/// Effective keying flags: override bits replace the defaults where set.
pub fn effective_keying_flags(keyingflag: i32, keyingoverride: i32, defaults: i32) -> i32 {
    let mut result = defaults;
    for bit in [INSERTKEY_NEEDED, INSERTKEY_MATRIX] {
        if keyingoverride & bit != 0 {
            if keyingflag & bit != 0 { result |= bit; } else { result &= !bit; }
        }
    }
    result
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSetInfo {
    pub idname: String,
    pub name: String,
    pub description: String,
    pub keyingflag: i32,
    pub keyingoverride: i32,
    pub registered: bool,
}
impl KeyingSetInfo {
    /// Registering derives bl_idname from the class name when unset.
    pub fn register(&mut self, class_name: &str) -> bool {
        if self.idname.is_empty() { self.idname = class_name.to_string(); }
        self.registered = true;
        true
    }
    pub fn unregister(&mut self) -> bool {
        let was = self.registered;
        self.registered = false;
        was
    }
    pub fn poll(&self, context_valid: bool) -> bool { context_valid }
}

pub fn unique_name(existing: &[&str], name: &str) -> String {
    if !existing.contains(&name) { return name.to_string(); }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.contains(&candidate.as_str()) { return candidate; }
    }
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn action() -> Action {
        Action { name: "Walk".into(), slots: vec![
            ActionSlot { handle: 1, identifier: "OBCube".into(), idtype: ID_OB },
            ActionSlot { handle: 2, identifier: "MESh".into(), idtype: 0x454d },
        ]}
    }
    #[test]
    fn defs_and_enums() {
        assert_eq!(STRUCTS.len(), 7);
        assert_eq!(ENUM_KEYING_FLAG_API.len(), 4);
        assert_eq!(ENUM_KEYINGSET_PATH_GROUPING[2].value, KSP_GROUP_KSNAME);
        assert_eq!(COMMON_KEYING_FLAG_PROPS.len(), 4);
    }
    #[test]
    fn action_slot_assignment() {
        let mut adt = AnimData::new("Cube", ID_OB);
        adt.set_action(Some(action()));
        assert_eq!(adt.action_slot().unwrap().identifier, "OBCube");
        assert_eq!(adt.suitable_slots().len(), 1);
        let mut rep = ReportList::default();
        adt.set_action_slot(Some("Nope"), &mut rep);
        assert_eq!(rep.errors.len(), 1);
        adt.set_action_slot_handle(2);
        assert_eq!(adt.last_slot_identifier, "MESh");
        adt.set_action_slot_handle(99);
        assert_eq!(adt.slot_handle, 0);
        // Re-assigning prefers the last identifier.
        adt.set_action(Some(action()));
        assert_eq!(adt.action_slot().unwrap().identifier, "MESh");
        adt.set_action(None);
        assert!(adt.action_slot().is_none());
    }
    #[test]
    fn tweak_and_flags() {
        let mut adt = AnimData::new("Cube", ID_OB);
        adt.set_action(Some(action()));
        adt.set_tweak_mode(true);
        assert!(adt.use_tweak_mode() && adt.action.is_none() && adt.tmpact.is_some());
        adt.set_tweak_mode(false);
        assert!(!adt.use_tweak_mode() && adt.action.is_some());
        assert!(adt.use_nla());
        adt.set_use_nla(false);
        assert!(!adt.use_nla());
        adt.set_act_influence(2.0);
        assert_eq!(adt.act_influence, 1.0);
        assert!(AnimData::slot_handle_override_diff(Some("A"), Some("B"), 1, 1));
    }
    #[test]
    fn nla_and_drivers() {
        let mut adt = AnimData::new("Cube", ID_OB);
        let t0 = adt.nla_track_new(None);
        let t1 = adt.nla_track_new(Some(t0));
        assert_eq!(adt.nla_tracks[t1].name, "NlaTrack.001");
        adt.set_nla_track_active(Some(t1));
        assert_eq!(adt.nla_track_active(), Some(t1));
        let mut rep = ReportList::default();
        let d = adt.driver_new("location", 0, &mut rep).unwrap();
        assert!(adt.driver_new("location", 0, &mut rep).is_none());
        assert_eq!(adt.driver_find("location", 0), Some(d));
        adt.driver_remove(d, &mut rep);
        assert!(adt.drivers.is_empty());
        adt.nla_track_remove(9, &mut rep);
        assert_eq!(rep.errors.len(), 2);
    }
    #[test]
    fn keyingset_flow() {
        let mut ks = KeyingSet::new("LocRot");
        let p = ks.paths_add("Cube", ID_OB, "location", -1, KSP_GROUP_KSNAME, "");
        assert!(ks.is_path_absolute());
        assert!(ks.paths[p].use_entire_array());
        assert_eq!(ks.paths[p].effective_group("LocRot"), Some("LocRot".into()));
        ks.paths_add("Cube", ID_OB, "rotation_euler", 0, KSP_GROUP_NONE, "");
        assert_eq!(ks.paths[1].effective_group("LocRot"), None);
        ks.set_active_path_index(9);
        assert_eq!(ks.active_path_index(), 1);
        let mut rep = ReportList::default();
        ks.paths_clear(&mut rep);
        assert!(ks.paths.is_empty() && rep.errors.is_empty());
        assert_eq!(effective_keying_flags(INSERTKEY_NEEDED, INSERTKEY_NEEDED, 0), INSERTKEY_NEEDED);
        assert_eq!(effective_keying_flags(0, INSERTKEY_NEEDED, INSERTKEY_NEEDED), 0);
        let mut info = KeyingSetInfo { idname: String::new(), name: "Loc".into(),
            description: String::new(), keyingflag: 0, keyingoverride: 0, registered: false };
        assert!(info.register("BUILTIN_KSI_location"));
        assert_eq!(info.idname, "BUILTIN_KSI_location");
        assert!(info.unregister() && !info.unregister());
    }
}
