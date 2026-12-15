// Layered Action RNA: Action/Slot/Layer/Strip/Channelbag/Group structs,
// DopeSheet filter settings, pose markers, frame-range logic and the
// collection APIs (slots/layers/strips/channelbags/F-Curves/groups),
// modelled over stand-in animrig data. Layer influence/mix_mode are
// disabled upstream (#if 0) and kept as a disabled table here too.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_action.cc";
pub const ORIGINAL_LINES: usize = 2582;
pub const STATUS: &str = "written-partial: real animrig Action storage, ID user counting, depsgraph tagging and Python registration need animrig/RNA runtime";

pub const MAXFRAMEF: f32 = 1_048_574.0;
pub const MINAFRAMEF: f32 = -1_048_574.0;
/// DNA_ID_enums.h MAKE_ID2('O','B') = ('B'<<8)|'O'.
pub const ID_OB: i32 = ((b'B' as i32) << 8) | (b'O' as i32);
pub const ACT_FRAME_RANGE: i32 = 1 << 12;
pub const ACT_CYCLIC: i32 = 1 << 13;
pub const AGRP_SELECTED: i32 = 1 << 0;
pub const AGRP_PROTECTED: i32 = 1 << 2;
pub const AGRP_EXPANDED: i32 = 1 << 3;
pub const AGRP_MUTED: i32 = 1 << 4;
pub const AGRP_EXPANDED_G: i32 = 1 << 6;
pub const AGRP_CURVES_ALWAYS_VISIBLE: i32 = 1 << 17;
pub const SLOT_FLAG_EXPANDED: i32 = 1 << 0;
pub const SLOT_FLAG_SELECTED: i32 = 1 << 1;
pub const SLOT_FLAG_ACTIVE: i32 = 1 << 2;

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

/// Disabled upstream; values from animrig Layer::MixMode.
pub const ENUM_LAYER_MIX_MODE_DISABLED: &[EnumItem] = &[
    item(0, "REPLACE", "Replace", "Channels in this layer override the same channels from underlying layers"),
    item(1, "OFFSET", "Offset", "Channels in this layer are added to underlying layers as sequential operations"),
    item(2, "ADD", "Add", "Channels in this layer are added to underlying layers on a per-channel basis"),
    item(3, "SUBTRACT", "Subtract", "Channels in this layer are subtracted to underlying layers on a per-channel basis"),
    item(4, "MULTIPLY", "Multiply", "Channels in this layer are multiplied with underlying layers on a per-channel basis"),
];
pub const ENUM_STRIP_TYPE: &[EnumItem] = &[
    item(0, "KEYFRAME", "Keyframe", "Strip containing keyframes on F-Curves"),
];
pub const DEFAULT_SLOT_TARGET_ID_TYPE_ITEMS: &[EnumItem] = &[
    item(0, "UNSPECIFIED", "Unspecified",
         "Not yet specified. When this slot is first assigned to a data-block, this will be set to the type of that data-block"),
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
    pub editable: bool,
    pub animatable: bool,
}
const fn prop(identifier: &'static str, kind: &'static str, sdna: &'static str,
              label: &'static str, description: &'static str) -> PropDef {
    PropDef { identifier, kind, subtype: "", sdna, flag_bit: 0, negative: false,
              label, description, range: None, editable: true, animatable: true }
}
const fn flag_prop(identifier: &'static str, sdna: &'static str, bit: i32, negative: bool,
                   label: &'static str, description: &'static str) -> PropDef {
    PropDef { flag_bit: bit, negative, ..prop(identifier, "bool", sdna, label, description) }
}

// DNA_action_types.h DopeSheet flags (filterflag / flag / filterflag2).
pub const ADS_FILTER_ONLYSEL: i32 = 1 << 0;
pub const ADS_FILTER_SUMMARY: i32 = 1 << 4;
pub const ADS_FILTER_ONLY_SLOTS_OF_ACTIVE: i32 = 1 << 5;
pub const ADS_FILTER_NOSHAPEKEYS: i32 = 1 << 6;
pub const ADS_FILTER_NOMESH: i32 = 1 << 7;
pub const ADS_FILTER_NOOBJ: i32 = 1 << 8;
pub const ADS_FILTER_NOLAT: i32 = 1 << 9;
pub const ADS_FILTER_NOCAM: i32 = 1 << 10;
pub const ADS_FILTER_NOMAT: i32 = 1 << 11;
pub const ADS_FILTER_NOLAM: i32 = 1 << 12;
pub const ADS_FILTER_NOCUR: i32 = 1 << 13;
pub const ADS_FILTER_NOWOR: i32 = 1 << 14;
pub const ADS_FILTER_NOSCE: i32 = 1 << 15;
pub const ADS_FILTER_NOPART: i32 = 1 << 16;
pub const ADS_FILTER_NOMBA: i32 = 1 << 17;
pub const ADS_FILTER_NOARM: i32 = 1 << 18;
pub const ADS_FILTER_NONTREE: i32 = 1 << 19;
pub const ADS_FILTER_NOTEX: i32 = 1 << 20;
pub const ADS_FILTER_NOSPK: i32 = 1 << 21;
pub const ADS_FILTER_NOLINESTYLE: i32 = 1 << 22;
pub const ADS_FILTER_NOMODIFIERS: i32 = 1 << 23;
pub const ADS_FILTER_NOGPENCIL: i32 = 1 << 24;
pub const ADS_FILTER_NLA_NOACT: i32 = 1 << 25;
pub const ADS_FILTER_INCL_HIDDEN: i32 = 1 << 26;
pub const ADS_FILTER_ONLY_ERRORS: i32 = 1 << 28;
pub const ADS_FILTER_NOCACHEFILES: i32 = 1 << 1;
pub const ADS_FILTER_NOMOVIECLIPS: i32 = 1 << 2;
pub const ADS_FILTER_NOHAIR: i32 = 1 << 3;
pub const ADS_FILTER_NOPOINTCLOUD: i32 = 1 << 4;
pub const ADS_FILTER_NOVOLUME: i32 = 1 << 5;
pub const ADS_FILTER_DRIVER_FALLBACK_AS_ERROR: i32 = 1 << 6;
pub const ADS_FILTER_NOLIGHTPROBE: i32 = 1 << 7;
pub const ADS_FLAG_SUMMARY_COLLAPSED: i32 = 1 << 0;
pub const ADS_FLAG_SHOW_DBFILTERS: i32 = 1 << 1;
pub const ADS_FLAG_FUZZY_NAMES: i32 = 1 << 2;
pub const ADS_FLAG_NO_DB_SORT: i32 = 1 << 3;
pub const ADS_FLAG_INVERT_FILTER: i32 = 1 << 4;
pub const ADS_FLAG_MINIMAL_GROUPING: i32 = 1 << 5;

macro_rules! ds_flag {
    ($id:literal, $field:literal, $bit:expr, $neg:expr, $label:literal, $desc:literal) => {
        flag_prop($id, $field, $bit, $neg, $label, $desc)
    };
}
pub const DOPESHEET_PROPS: &[PropDef] = &[
    prop("source", "pointer<ID>", "source", "Source", "ID-Block representing source data, usually ID_SCE (i.e. Scene)"),
    ds_flag!("show_datablock_filters", "flag", ADS_FLAG_SHOW_DBFILTERS, false, "Show Data-Block Filters", "Show options for whether channels related to certain types of data are included"),
    ds_flag!("show_only_selected", "filterflag", ADS_FILTER_ONLYSEL, false, "Only Show Selected", "Only include channels relating to selected objects and data"),
    ds_flag!("show_only_slot_of_active_object", "filterflag", ADS_FILTER_ONLY_SLOTS_OF_ACTIVE, false, "Only Show Slot of Active Object", "Only show the slot of the active Object. Otherwise show all the Action's Slots"),
    ds_flag!("show_hidden", "filterflag", ADS_FILTER_INCL_HIDDEN, false, "Show Hidden", "Include channels from objects/bone that are not visible"),
    ds_flag!("use_datablock_sort", "flag", ADS_FLAG_NO_DB_SORT, true, "Sort Data-Blocks", "Alphabetically sorts data-blocks - mainly objects in the scene (disable to increase viewport speed)"),
    ds_flag!("use_filter_invert", "flag", ADS_FLAG_INVERT_FILTER, false, "Invert", "Invert filter search"),
    ds_flag!("use_minimal_grouping", "flag", ADS_FLAG_MINIMAL_GROUPING, false, "Minimal Grouping", "Don't show channel groups with a single child"),
    ds_flag!("show_only_errors", "filterflag", ADS_FILTER_ONLY_ERRORS, false, "Only Show Errors", "Only include F-Curves and drivers that are disabled or have errors"),
    prop("filter_collection", "pointer<Collection>", "filter_grp", "Filtering Collection", "Collection that included object should be a member of"),
    prop("filter_fcurve_name", "string", "searchstr", "F-Curve Name Filter", "F-Curve live filtering string"),
    prop("filter_text", "string", "searchstr", "Name Filter", "Live filtering string"),
    ds_flag!("use_multi_word_filter", "flag", ADS_FLAG_FUZZY_NAMES, false, "Multi-Word Fuzzy Filter", "Perform fuzzy/multi-word matching. Warning: May be slow"),
    ds_flag!("show_missing_nla", "filterflag", ADS_FILTER_NLA_NOACT, true, "Include Missing NLA", "Include animation data-blocks with no NLA data (NLA editor only)"),
    ds_flag!("show_summary", "filterflag", ADS_FILTER_SUMMARY, false, "Display Summary", "Display an additional 'summary' line (Dope Sheet editors only)"),
    ds_flag!("show_expanded_summary", "flag", ADS_FLAG_SUMMARY_COLLAPSED, true, "Collapse Summary", "Collapse summary when shown, so all other channels get hidden (Dope Sheet editors only)"),
    ds_flag!("show_transforms", "filterflag", ADS_FILTER_NOOBJ, true, "Display Transforms", "Include visualization of object-level animation data (mostly transforms)"),
    ds_flag!("show_shapekeys", "filterflag", ADS_FILTER_NOSHAPEKEYS, true, "Display Shape Keys", "Include visualization of shape key related animation data"),
    ds_flag!("show_modifiers", "filterflag", ADS_FILTER_NOMODIFIERS, true, "Display Modifier Data", "Include visualization of animation data related to data-blocks linked to modifiers"),
    ds_flag!("show_meshes", "filterflag", ADS_FILTER_NOMESH, true, "Display Meshes", "Include visualization of mesh related animation data"),
    ds_flag!("show_lattices", "filterflag", ADS_FILTER_NOLAT, true, "Display Lattices", "Include visualization of lattice related animation data"),
    ds_flag!("show_cameras", "filterflag", ADS_FILTER_NOCAM, true, "Display Camera", "Include visualization of camera related animation data"),
    ds_flag!("show_materials", "filterflag", ADS_FILTER_NOMAT, true, "Display Material", "Include visualization of material related animation data"),
    ds_flag!("show_lights", "filterflag", ADS_FILTER_NOLAM, true, "Display Light", "Include visualization of light related animation data"),
    ds_flag!("show_linestyles", "filterflag", ADS_FILTER_NOLINESTYLE, true, "Display Line Style", "Include visualization of Line Style related Animation data"),
    ds_flag!("show_textures", "filterflag", ADS_FILTER_NOTEX, true, "Display Texture", "Include visualization of texture related animation data"),
    ds_flag!("show_curves", "filterflag", ADS_FILTER_NOCUR, true, "Display Curve", "Include visualization of curve related animation data"),
    ds_flag!("show_worlds", "filterflag", ADS_FILTER_NOWOR, true, "Display World", "Include visualization of world related animation data"),
    ds_flag!("show_scenes", "filterflag", ADS_FILTER_NOSCE, true, "Display Scene", "Include visualization of scene related animation data"),
    ds_flag!("show_particles", "filterflag", ADS_FILTER_NOPART, true, "Display Particle", "Include visualization of particle related animation data"),
    ds_flag!("show_metaballs", "filterflag", ADS_FILTER_NOMBA, true, "Display Metaball", "Include visualization of metaball related animation data"),
    ds_flag!("show_armatures", "filterflag", ADS_FILTER_NOARM, true, "Display Armature", "Include visualization of armature related animation data"),
    ds_flag!("show_nodes", "filterflag", ADS_FILTER_NONTREE, true, "Display Node", "Include visualization of node related animation data"),
    ds_flag!("show_speakers", "filterflag", ADS_FILTER_NOSPK, true, "Display Speaker", "Include visualization of speaker related animation data"),
    ds_flag!("show_cache_files", "filterflag2", ADS_FILTER_NOCACHEFILES, true, "Display Cache Files", "Include visualization of cache file related animation data"),
    ds_flag!("show_hair_curves", "filterflag2", ADS_FILTER_NOHAIR, true, "Display Hair", "Include visualization of hair related animation data"),
    ds_flag!("show_pointclouds", "filterflag2", ADS_FILTER_NOPOINTCLOUD, true, "Display Point Cloud", "Include visualization of point cloud related animation data"),
    ds_flag!("show_volumes", "filterflag2", ADS_FILTER_NOVOLUME, true, "Display Volume", "Include visualization of volume related animation data"),
    ds_flag!("show_lightprobes", "filterflag2", ADS_FILTER_NOLIGHTPROBE, true, "Display Light Probe", "Include visualization of light probe related animation data"),
    ds_flag!("show_gpencil", "filterflag", ADS_FILTER_NOGPENCIL, true, "Display Grease Pencil", "Include visualization of Grease Pencil related animation data and frames"),
    ds_flag!("show_movieclips", "filterflag2", ADS_FILTER_NOMOVIECLIPS, true, "Display Movie Clips", "Include visualization of movie clip related animation data"),
    ds_flag!("show_driver_fallback_as_error", "filterflag2", ADS_FILTER_DRIVER_FALLBACK_AS_ERROR, false, "Variable Fallback As Error", "Include drivers that relied on any fallback values for their evaluation in the Only Show Errors filter, even if the driver evaluation succeeded"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DopeSheet {
    pub flag: i32,
    pub filterflag: i32,
    pub filterflag2: i32,
    pub searchstr: String,
    pub source: Option<String>,
    pub filter_collection: Option<String>,
}
impl DopeSheet {
    fn field(&self, name: &str) -> i32 {
        match name { "flag" => self.flag, "filterflag" => self.filterflag, _ => self.filterflag2 }
    }
    fn field_mut(&mut self, name: &str) -> &mut i32 {
        match name { "flag" => &mut self.flag, "filterflag" => &mut self.filterflag, _ => &mut self.filterflag2 }
    }
    pub fn get_bool(&self, identifier: &str) -> Option<bool> {
        let def = DOPESHEET_PROPS.iter().find(|p| p.identifier == identifier && p.kind == "bool")?;
        let set = self.field(def.sdna) & def.flag_bit != 0;
        Some(set != def.negative)
    }
    pub fn set_bool(&mut self, identifier: &str, value: bool) -> bool {
        let Some(def) = DOPESHEET_PROPS.iter().find(|p| p.identifier == identifier && p.kind == "bool")
        else { return false };
        let (field, bit, negative) = (def.sdna, def.flag_bit, def.negative);
        if value != negative { *self.field_mut(field) |= bit; }
        else { *self.field_mut(field) &= !bit; }
        true
    }
}

// ---- animrig stand-ins ----
#[derive(Clone, Debug, PartialEq)]
pub struct Keyframe {
    pub frame: f32,
    pub value: f32,
    pub selected: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub data_path: String,
    pub array_index: i32,
    pub group_name: Option<String>,
    pub keys: Vec<Keyframe>,
}
impl FCurve {
    pub fn frame_range(&self) -> Option<(f32, f32)> {
        let first = self.keys.iter().map(|k| k.frame).fold(f32::INFINITY, f32::min);
        let last = self.keys.iter().map(|k| k.frame).fold(f32::NEG_INFINITY, f32::max);
        if self.keys.is_empty() { None } else { Some((first, last)) }
    }
    pub fn key_insert(&mut self, frame: f32, value: f32) {
        if let Some(key) = self.keys.iter_mut().find(|k| k.frame == frame) {
            key.value = value;
        } else {
            self.keys.push(Keyframe { frame, value, selected: true });
            self.keys.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap());
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActionGroup {
    pub name: String,
    pub flag: i32,
}
impl ActionGroup {
    pub fn get_bool(&self, identifier: &str) -> Option<bool> {
        let bit = match identifier {
            "select" => AGRP_SELECTED, "lock" => AGRP_PROTECTED, "mute" => AGRP_MUTED,
            "show_expanded" => AGRP_EXPANDED, "show_expanded_graph" => AGRP_EXPANDED_G,
            "use_pin" => AGRP_CURVES_ALWAYS_VISIBLE, _ => return None,
        };
        Some(self.flag & bit != 0)
    }
}

pub const ACTION_GROUP_PROPS: &[PropDef] = &[
    prop("name", "string", "name", "Name", ""),
    flag_prop("select", "flag", AGRP_SELECTED, false, "Select", "Action group is selected"),
    flag_prop("lock", "flag", AGRP_PROTECTED, false, "Lock", "Action group is locked"),
    flag_prop("mute", "flag", AGRP_MUTED, false, "Mute", "Action group is muted"),
    flag_prop("show_expanded", "flag", AGRP_EXPANDED, false, "Expanded", "Action group is expanded except in graph editor"),
    flag_prop("show_expanded_graph", "flag", AGRP_EXPANDED_G, false, "Expanded in Graph Editor", "Action group is expanded in graph editor"),
    flag_prop("use_pin", "flag", AGRP_CURVES_ALWAYS_VISIBLE, false, "Pin in Graph Editor", ""),
    prop("channels", "collection<FCurve>", "", "Channels", "F-Curves in this group"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Channelbag {
    pub slot_handle: i32,
    pub fcurves: Vec<FCurve>,
    pub groups: Vec<ActionGroup>,
}
impl Channelbag {
    pub fn new(slot_handle: i32) -> Self {
        Self { slot_handle, fcurves: Vec::new(), groups: Vec::new() }
    }
    pub fn fcurve_find(&self, data_path: &str, index: i32) -> Option<usize> {
        self.fcurves.iter().position(|f| f.data_path == data_path && f.array_index == index)
    }
    pub fn group_ensure(&mut self, name: &str) {
        if !name.is_empty() && !self.groups.iter().any(|g| g.name == name) {
            self.groups.push(ActionGroup { name: name.to_string(), flag: AGRP_EXPANDED });
        }
    }
    pub fn fcurve_new(&mut self, data_path: &str, index: i32, group_name: &str) -> usize {
        self.group_ensure(group_name);
        self.fcurves.push(FCurve { data_path: data_path.into(), array_index: index,
            group_name: if group_name.is_empty() { None } else { Some(group_name.into()) },
            keys: Vec::new() });
        self.fcurves.len() - 1
    }
    pub fn fcurve_ensure(&mut self, data_path: &str, index: i32, group_name: &str) -> usize {
        self.fcurve_find(data_path, index)
            .unwrap_or_else(|| self.fcurve_new(data_path, index, group_name))
    }
    pub fn fcurve_new_from_fcurve(&mut self, source: &FCurve, data_path: Option<&str>) -> usize {
        let mut copy = source.clone();
        if let Some(path) = data_path { copy.data_path = path.to_string(); }
        self.fcurves.push(copy);
        self.fcurves.len() - 1
    }
    pub fn fcurve_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.fcurves.len() {
            reports.errors.push("F-Curve not found in channelbag".into());
            return;
        }
        self.fcurves.remove(index);
    }
    pub fn fcurve_clear(&mut self) { self.fcurves.clear(); }
    pub fn group_new(&mut self, name: &str) -> usize {
        let unique = unique_name(&self.groups.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), name);
        self.groups.push(ActionGroup { name: unique, flag: AGRP_EXPANDED });
        self.groups.len() - 1
    }
    pub fn group_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.groups.len() {
            reports.errors.push("Action group not found".into());
            return;
        }
        let removed = self.groups.remove(index);
        for fc in &mut self.fcurves {
            if fc.group_name.as_deref() == Some(removed.name.as_str()) { fc.group_name = None; }
        }
    }
    /// Channels of a group (ActionGroup.channels iterator).
    pub fn group_channels(&self, group_name: &str) -> Vec<usize> {
        self.fcurves.iter().enumerate()
            .filter(|(_, f)| f.group_name.as_deref() == Some(group_name))
            .map(|(i, _)| i).collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub strip_type: i32,
    pub channelbags: Vec<Channelbag>,
}
impl Strip {
    pub fn channelbag_for_slot(&self, slot_handle: i32) -> Option<usize> {
        self.channelbags.iter().position(|c| c.slot_handle == slot_handle)
    }
    pub fn channelbag(&mut self, slot_handle: i32, ensure: bool) -> Option<usize> {
        if let Some(i) = self.channelbag_for_slot(slot_handle) { return Some(i); }
        if !ensure { return None; }
        self.channelbags.push(Channelbag::new(slot_handle));
        Some(self.channelbags.len() - 1)
    }
    pub fn channelbag_new(&mut self, slot_handle: i32, reports: &mut ReportList) -> Option<usize> {
        if self.channelbag_for_slot(slot_handle).is_some() {
            reports.errors.push("Channelbag already exists for this slot".into());
            return None;
        }
        self.channelbags.push(Channelbag::new(slot_handle));
        Some(self.channelbags.len() - 1)
    }
    pub fn channelbag_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.channelbags.len() {
            reports.errors.push("Channelbag not found in strip".into());
            return;
        }
        self.channelbags.remove(index);
    }
    pub fn key_insert(&mut self, slot_handle: i32, data_path: &str, array_index: i32,
                      value: f32, time: f32) -> bool {
        let Some(bag) = self.channelbag(slot_handle, true) else { return false };
        let bag = &mut self.channelbags[bag];
        let fc = bag.fcurve_ensure(data_path, array_index, "");
        bag.fcurves[fc].key_insert(time, value);
        true
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub name: String,
    pub strips: Vec<Strip>,
}
impl Layer {
    pub fn strip_new(&mut self, strip_type: i32, reports: &mut ReportList) -> Option<usize> {
        if !self.strips.is_empty() {
            reports.errors.push("Layer already has a strip".into());
            return None;
        }
        self.strips.push(Strip { strip_type, channelbags: Vec::new() });
        Some(0)
    }
    pub fn strip_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.strips.len() {
            reports.errors.push("Strip not found in layer".into());
            return;
        }
        self.strips.remove(index);
    }
    pub fn path(&self, action_name: &str) -> String {
        format!("bpy.data.actions[\"{action_name}\"].layers[\"{}\"]", self.name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub identifier: String,
    pub idtype: i32,
    pub handle: i32,
    pub slot_flags: i32,
}
impl Slot {
    /// Display name is the identifier without its two-character ID prefix.
    pub fn name_display(&self) -> &str {
        if self.identifier.len() > 2 { &self.identifier[2..] } else { &self.identifier }
    }
    pub fn active(&self) -> bool { self.slot_flags & SLOT_FLAG_ACTIVE != 0 }
    pub fn select(&self) -> bool { self.slot_flags & SLOT_FLAG_SELECTED != 0 }
    pub fn show_expanded(&self) -> bool { self.slot_flags & SLOT_FLAG_EXPANDED != 0 }
}

/// Two-character prefix for an ID type code (MAKE_ID2 inverse).
pub fn id_type_prefix(idtype: i32) -> String {
    if idtype == 0 { return "XX".to_string(); }
    let first = (idtype & 0xff) as u8 as char;
    let second = ((idtype >> 8) & 0xff) as u8 as char;
    format!("{first}{second}")
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineMarker {
    pub name: String,
    pub frame: i32,
    pub selected: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportList { pub errors: Vec<String> }

#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub name: String,
    pub flag: i32,
    pub frame_start: f32,
    pub frame_end: f32,
    pub slots: Vec<Slot>,
    pub layers: Vec<Layer>,
    pub markers: Vec<TimelineMarker>,
    pub active_marker: i32,
    pub legacy_fcurves: Vec<FCurve>,
    next_handle: i32,
}
impl Action {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), flag: 0, frame_start: 0.0, frame_end: 0.0,
               slots: Vec::new(), layers: Vec::new(), markers: Vec::new(),
               active_marker: 0, legacy_fcurves: Vec::new(), next_handle: 1 }
    }
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty() && self.slots.is_empty() && self.legacy_fcurves.is_empty()
    }
    pub fn is_action_legacy(&self) -> bool { self.layers.is_empty() && self.slots.is_empty() }
    pub fn is_action_layered(&self) -> bool { true }

    // Slots
    pub fn slot_new(&mut self, id_type: i32, name: &str) -> usize {
        let identifier = format!("{}{}", id_type_prefix(id_type), name);
        let unique = unique_name(
            &self.slots.iter().map(|s| s.identifier.as_str()).collect::<Vec<_>>(), &identifier);
        let handle = self.next_handle;
        self.next_handle += 1;
        self.slots.push(Slot { identifier: unique, idtype: id_type, handle, slot_flags: 0 });
        self.slots.len() - 1
    }
    pub fn slot_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.slots.len() {
            reports.errors.push("Slot not found in Action".into());
            return;
        }
        let removed = self.slots.remove(index);
        for layer in &mut self.layers {
            for strip in &mut layer.strips {
                strip.channelbags.retain(|c| c.slot_handle != removed.handle);
            }
        }
    }
    pub fn active_slot(&self) -> Option<usize> {
        self.slots.iter().position(|s| s.active())
    }
    pub fn set_active_slot(&mut self, index: Option<usize>) {
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if Some(i) == index { slot.slot_flags |= SLOT_FLAG_ACTIVE; }
            else { slot.slot_flags &= !SLOT_FLAG_ACTIVE; }
        }
    }
    pub fn slot_duplicate(&mut self, index: usize) -> Option<usize> {
        let source = self.slots.get(index)?.clone();
        let new_index = self.slot_new(source.idtype, source.name_display());
        let new_handle = self.slots[new_index].handle;
        // Copy channelbags for the source slot in every strip.
        for layer in &mut self.layers {
            for strip in &mut layer.strips {
                if let Some(bag) = strip.channelbags.iter()
                    .find(|c| c.slot_handle == source.handle).cloned()
                {
                    let mut copy = bag;
                    copy.slot_handle = new_handle;
                    strip.channelbags.push(copy);
                }
            }
        }
        Some(new_index)
    }
    pub fn slot_set_name_display(&mut self, index: usize, name: &str) {
        if index >= self.slots.len() { return; }
        let prefix = id_type_prefix(self.slots[index].idtype);
        let candidate = format!("{prefix}{name}");
        let others: Vec<&str> = self.slots.iter().enumerate()
            .filter(|(i, _)| *i != index).map(|(_, s)| s.identifier.as_str()).collect();
        self.slots[index].identifier = unique_name(&others, &candidate);
    }
    pub fn slot_set_identifier(&mut self, index: usize, identifier: &str) {
        if index >= self.slots.len() { return; }
        let others: Vec<&str> = self.slots.iter().enumerate()
            .filter(|(i, _)| *i != index).map(|(_, s)| s.identifier.as_str()).collect();
        self.slots[index].identifier = unique_name(&others, identifier);
    }
    pub fn slot_set_target_id_type(&mut self, index: usize, id_type: i32) {
        if index >= self.slots.len() { return; }
        self.slots[index].idtype = id_type;
        let display = self.slots[index].name_display().to_string();
        self.slot_set_name_display(index, &display);
    }
    pub fn slot_path(&self, index: usize) -> Option<String> {
        self.slots.get(index).map(|s| format!("slots[\"{}\"]", s.identifier))
    }

    // Layers
    pub fn layer_new(&mut self, name: &str, reports: &mut ReportList) -> Option<usize> {
        if !self.layers.is_empty() {
            reports.errors.push("Action already has a layer".into());
            return None;
        }
        let unique = unique_name(
            &self.layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), name);
        self.layers.push(Layer { name: unique, strips: Vec::new() });
        Some(self.layers.len() - 1)
    }
    pub fn layer_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.layers.len() {
            reports.errors.push("Layer not found in Action".into());
            return;
        }
        self.layers.remove(index);
    }

    // Frame range
    pub fn use_frame_range(&self) -> bool { self.flag & ACT_FRAME_RANGE != 0 }
    pub fn set_use_frame_range(&mut self, value: bool) {
        if value {
            // Enabling seeds the manual range from the curve range.
            let (start, end) = self.curve_frame_range();
            self.frame_start = start;
            self.frame_end = end;
            self.flag |= ACT_FRAME_RANGE;
        } else {
            self.flag &= !ACT_FRAME_RANGE;
        }
    }
    pub fn use_cyclic(&self) -> bool { self.flag & ACT_CYCLIC != 0 }
    pub fn set_frame_start(&mut self, value: f32) {
        self.frame_start = value.clamp(MINAFRAMEF, MAXFRAMEF);
        if self.frame_end < self.frame_start { self.frame_end = self.frame_start; }
    }
    pub fn set_frame_end(&mut self, value: f32) {
        self.frame_end = value.clamp(MINAFRAMEF, MAXFRAMEF);
        if self.frame_start > self.frame_end { self.frame_start = self.frame_end; }
    }
    pub fn curve_frame_range(&self) -> (f32, f32) {
        let mut range: Option<(f32, f32)> = None;
        let mut visit = |fc: &FCurve| {
            if let Some((a, b)) = fc.frame_range() {
                range = Some(match range {
                    None => (a, b),
                    Some((x, y)) => (x.min(a), y.max(b)),
                });
            }
        };
        for fc in &self.legacy_fcurves { visit(fc); }
        for layer in &self.layers {
            for strip in &layer.strips {
                for bag in &strip.channelbags {
                    for fc in &bag.fcurves { visit(fc); }
                }
            }
        }
        range.unwrap_or((0.0, 0.0))
    }
    pub fn frame_range(&self) -> (f32, f32) {
        if self.use_frame_range() { (self.frame_start, self.frame_end) }
        else { self.curve_frame_range() }
    }
    pub fn set_frame_range(&mut self, range: (f32, f32)) {
        self.flag |= ACT_FRAME_RANGE;
        self.set_frame_start(range.0);
        self.set_frame_end(range.1);
    }

    pub fn deselect_keys(&mut self) {
        for fc in &mut self.legacy_fcurves {
            for key in &mut fc.keys { key.selected = false; }
        }
        for layer in &mut self.layers {
            for strip in &mut layer.strips {
                for bag in &mut strip.channelbags {
                    for fc in &mut bag.fcurves {
                        for key in &mut fc.keys { key.selected = false; }
                    }
                }
            }
        }
    }

    // Pose markers
    pub fn pose_marker_new(&mut self, name: &str) -> usize {
        self.markers.push(TimelineMarker { name: name.into(), frame: 0, selected: false });
        self.markers.len() - 1
    }
    pub fn pose_marker_remove(&mut self, index: usize, reports: &mut ReportList) {
        if index >= self.markers.len() {
            reports.errors.push("Marker not found in Action".into());
            return;
        }
        self.markers.remove(index);
    }
    pub fn active_pose_marker_index(&self) -> i32 {
        if self.markers.is_empty() { -1 }
        else { self.active_marker.clamp(0, self.markers.len() as i32 - 1) }
    }
    pub fn set_active_pose_marker_index(&mut self, value: i32) {
        self.active_marker = if self.markers.is_empty() { 0 }
            else { value.clamp(0, self.markers.len() as i32 - 1) };
    }
    pub fn active_pose_marker_index_range(&self) -> (i32, i32) {
        (0, (self.markers.len() as i32 - 1).max(0))
    }

    /// Ensure layer/strip/slot/channelbag/F-Curve for a data-block,
    /// creating the layered structure on demand.
    pub fn fcurve_ensure_for_datablock(
        &mut self, datablock_name: &str, datablock_id_type: i32,
        data_path: &str, index: i32, group_name: &str,
    ) -> (usize, usize) {
        let mut reports = ReportList::default();
        if self.layers.is_empty() { self.layer_new("Layer", &mut reports); }
        if self.layers[0].strips.is_empty() { self.layers[0].strip_new(0, &mut reports); }
        let slot_index = self.slots.iter()
            .position(|s| s.idtype == datablock_id_type
                          && s.name_display() == datablock_name)
            .unwrap_or_else(|| self.slot_new(datablock_id_type, datablock_name));
        let handle = self.slots[slot_index].handle;
        let bag_index = self.layers[0].strips[0].channelbag(handle, true).unwrap();
        let bag = &mut self.layers[0].strips[0].channelbags[bag_index];
        let fc_index = bag.fcurve_ensure(data_path, index, group_name);
        (bag_index, fc_index)
    }
}

/// Poll for assigning an Action to a data-block: always allowed.
pub fn rna_action_id_poll() -> bool { true }

pub fn unique_name(existing: &[&str], name: &str) -> String {
    if !existing.contains(&name) { return name.to_string(); }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.contains(&candidate.as_str()) { return candidate; }
    }
    name.to_string()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub base: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub props: &'static [PropDef],
}
pub const SLOT_PROPS: &[PropDef] = &[
    prop("identifier", "string", "identifier", "Slot Identifier", "Used when connecting an Action to a data-block, to find the correct slot handle"),
    prop("target_id_type", "enum", "idtype", "Target ID Type", "Type of data-block that this slot is intended to animate"),
    PropDef { editable: false, ..prop("target_id_type_icon", "int", "", "", "") },
    prop("name_display", "string", "", "Slot Display Name", "Name of the slot, for display in the user interface"),
    PropDef { editable: false, ..prop("handle", "int", "handle", "Slot Handle", "Number specific to this Slot, unique within the Action") },
    PropDef { editable: false, animatable: false, ..flag_prop("active", "slot_flags", SLOT_FLAG_ACTIVE, false, "Active", "Whether this is the active slot, can be set by assigning to action.slots.active") },
    PropDef { animatable: false, ..flag_prop("select", "slot_flags", SLOT_FLAG_SELECTED, false, "Select", "Selection state of the slot") },
    PropDef { animatable: false, ..flag_prop("show_expanded", "slot_flags", SLOT_FLAG_EXPANDED, false, "Show Expanded", "Expanded state of the slot") },
];
pub const LAYER_PROPS: &[PropDef] = &[
    prop("name", "string", "name", "Name", ""),
    prop("strips", "collection<ActionStrip>", "", "Strips", "The list of strips that are on this animation layer"),
];
pub const STRIP_PROPS: &[PropDef] = &[
    PropDef { editable: false, ..prop("type", "enum", "strip_type", "Type", "") },
];
pub const KEYFRAME_STRIP_PROPS: &[PropDef] = &[
    prop("channelbags", "collection<ActionChannelbag>", "", "Channelbags", "For each action slot, a list of animation channels"),
];
pub const CHANNELBAG_PROPS: &[PropDef] = &[
    PropDef { editable: false, ..prop("slot_handle", "int", "slot_handle", "Slot Handle", "") },
    PropDef { editable: false, ..prop("slot", "pointer<ActionSlot>", "", "Slot", "The Slot that the Channelbag's animation data is for") },
    prop("fcurves", "collection<FCurve>", "", "F-Curves", "The individual F-Curves that animate the slot"),
    prop("groups", "collection<ActionGroup>", "", "F-Curve Groups", "Groupings of F-Curves for display purposes"),
];
pub const ACTION_PROPS: &[PropDef] = &[
    PropDef { editable: false, ..prop("is_empty", "bool", "", "Is Empty", "False when there is any Layer, Slot, or legacy F-Curve") },
    PropDef { editable: false, ..prop("is_action_legacy", "bool", "", "Is Legacy Action", "Return whether this is a legacy Action") },
    PropDef { editable: false, ..prop("is_action_layered", "bool", "", "Is Layered Action", "Return whether this is a layered Action") },
    prop("slots", "collection<ActionSlot>", "", "Slots", "The list of slots in this Action"),
    prop("layers", "collection<ActionLayer>", "", "Layers", "The list of layers that make up this Action"),
    prop("pose_markers", "collection<TimelineMarker>", "markers", "Pose Markers", "Timeline markers for poses"),
    PropDef { animatable: false, ..flag_prop("use_frame_range", "flag", ACT_FRAME_RANGE, false, "Manual Frame Range", "Manually specify the intended playback frame range for the action") },
    PropDef { animatable: false, ..flag_prop("use_cyclic", "flag", ACT_CYCLIC, false, "Cyclic Animation", "The action is intended to be used as a cycle looping over its manually set playback frame range") },
    PropDef { subtype: "TIME", animatable: false, range: Some((MINAFRAMEF as f64, MAXFRAMEF as f64)),
              ..prop("frame_start", "float", "frame_start", "Start Frame", "The start frame of the manually set intended playback range") },
    PropDef { subtype: "TIME", animatable: false, range: Some((MINAFRAMEF as f64, MAXFRAMEF as f64)),
              ..prop("frame_end", "float", "frame_end", "End Frame", "The end frame of the manually set intended playback range") },
    prop("frame_range", "float_array[2]", "", "Frame Range", "The intended playback frame range of this action"),
    PropDef { editable: false, ..prop("curve_frame_range", "float_array[2]", "", "Curve Frame Range", "The combined frame range of all F-Curves within this action") },
];
pub const STRUCTS: &[StructDef] = &[
    StructDef { identifier: "Action", base: "ID", sdna: "bAction", label: "Action",
        description: "A collection of F-Curves for animation", props: ACTION_PROPS },
    StructDef { identifier: "ActionGroup", base: "", sdna: "bActionGroup", label: "Action Group",
        description: "Groups of F-Curves", props: ACTION_GROUP_PROPS },
    StructDef { identifier: "DopeSheet", base: "", sdna: "bDopeSheet", label: "Dope Sheet",
        description: "Settings for filtering the channels shown in animation editors", props: DOPESHEET_PROPS },
    StructDef { identifier: "ActionSlot", base: "", sdna: "ActionSlot", label: "Action slot",
        description: "Identifier for a set of channels in this Action", props: SLOT_PROPS },
    StructDef { identifier: "ActionSlots", base: "", sdna: "bAction", label: "Action Slots",
        description: "Collection of action slots",
        props: &[prop("active", "pointer<ActionSlot>", "", "Active Slot", "Active slot for this action")] },
    StructDef { identifier: "ActionLayer", base: "", sdna: "ActionLayer", label: "Action Layer",
        description: "", props: LAYER_PROPS },
    StructDef { identifier: "ActionLayers", base: "", sdna: "bAction", label: "Action Layers",
        description: "Collection of animation layers", props: &[] },
    StructDef { identifier: "ActionStrip", base: "", sdna: "ActionStrip", label: "Action Strip",
        description: "", props: STRIP_PROPS },
    StructDef { identifier: "ActionKeyframeStrip", base: "ActionStrip", sdna: "ActionStrip",
        label: "Keyframe Animation Strip", description: "Strip with a set of F-Curves for each action slot",
        props: KEYFRAME_STRIP_PROPS },
    StructDef { identifier: "ActionStrips", base: "", sdna: "ActionLayer", label: "Action Strips",
        description: "Collection of animation strips", props: &[] },
    StructDef { identifier: "ActionChannelbag", base: "", sdna: "ActionChannelbag",
        label: "Animation Channel Bag", description: "Collection of animation channels, typically associated with an action slot",
        props: CHANNELBAG_PROPS },
    StructDef { identifier: "ActionChannelbags", base: "", sdna: "ActionStrip",
        label: "Animation Channels for Slots", description: "For each action slot, a list of animation channels that are meant for that slot", props: &[] },
    StructDef { identifier: "ActionChannelbagFCurves", base: "", sdna: "ActionChannelbag",
        label: "F-Curves", description: "Collection of F-Curves for a specific action slot, on a specific strip", props: &[] },
    StructDef { identifier: "ActionChannelbagGroups", base: "", sdna: "ActionChannelbag",
        label: "F-Curve Groups", description: "Collection of f-curve groups", props: &[] },
    StructDef { identifier: "ActionPoseMarkers", base: "", sdna: "bAction",
        label: "Action Pose Markers", description: "Collection of timeline markers",
        props: &[
            prop("active", "pointer<TimelineMarker>", "", "Active Pose Marker", "Active pose marker for this action"),
            PropDef { subtype: "UNSIGNED", ..prop("active_index", "int", "active_marker", "Active Pose Marker Index", "Index of active pose marker") },
        ] },
];

/// Collection/API functions: (struct, function, description).
pub const FUNCTIONS: &[(&str, &str, &str)] = &[
    ("ActionSlots", "new", "Add a slot to the Action"),
    ("ActionSlots", "remove", "Remove the slot from the Action, including all animation that is associated with that slot"),
    ("ActionLayers", "new", "Add a layer to the Animation. Currently an Animation can only have at most one layer."),
    ("ActionLayers", "remove", "Remove the layer from the animation"),
    ("ActionSlot", "users", "Return the data-blocks that are animated by this slot of this action"),
    ("ActionSlot", "duplicate", "Duplicate this slot, including all the animation data associated with it"),
    ("ActionStrips", "new", "Add a new strip to the layer. Currently a layer can only have one strip, with infinite boundaries."),
    ("ActionStrips", "remove", "Remove the strip from the animation layer"),
    ("ActionChannelbags", "new", "Add a new channelbag to the strip, to contain animation channels for a specific slot"),
    ("ActionChannelbags", "remove", "Remove the channelbag from the strip"),
    ("ActionKeyframeStrip", "channelbag", "Find the ActionChannelbag for a specific Slot"),
    ("ActionKeyframeStrip", "key_insert", "Insert a keyframe"),
    ("ActionChannelbagFCurves", "new", "Add an F-Curve to the channelbag"),
    ("ActionChannelbagFCurves", "new_from_fcurve", "Copy an F-Curve into the channelbag. The original F-Curve is unchanged"),
    ("ActionChannelbagFCurves", "ensure", "Returns the F-Curve if it already exists, and creates it if necessary"),
    ("ActionChannelbagFCurves", "find", "Find an F-Curve. Note that this function performs a linear scan of all F-Curves in the channelbag."),
    ("ActionChannelbagFCurves", "remove", "Remove F-Curve"),
    ("ActionChannelbagFCurves", "clear", "Remove all F-Curves from this channelbag"),
    ("ActionChannelbagGroups", "new", "Create a new action group and add it to the action"),
    ("ActionChannelbagGroups", "remove", "Remove action group"),
    ("ActionPoseMarkers", "new", "Add a pose marker to the action"),
    ("ActionPoseMarkers", "remove", "Remove a timeline marker"),
    ("Action", "deselect_keys", "Deselects all keys of the Action. The selection status of F-Curves is unchanged."),
    ("Action", "fcurve_ensure_for_datablock", "Ensure that an F-Curve exists, with the given data path and array index, for the given data-block"),
    ("Action", "flip_with_pose", "Flip the action around the X axis using a pose"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defs() {
        assert_eq!(STRUCTS.len(), 15);
        // 42, not 43: upstream rna_def_dopesheet (rna_action.cc) defines
        // exactly the 42 identifiers in DOPESHEET_PROPS (source +
        // filter_collection/filter_fcurve_name/filter_text + 38 bools).
        assert_eq!(DOPESHEET_PROPS.len(), 42);
        assert_eq!(ENUM_LAYER_MIX_MODE_DISABLED[4].value, 4);
        assert_eq!(id_type_prefix(ID_OB), "OB");
        assert_eq!(id_type_prefix(0), "XX");
    }
    #[test]
    fn dopesheet_negative_flags() {
        let mut ds = DopeSheet::default();
        assert_eq!(ds.get_bool("show_transforms"), Some(true));
        assert!(ds.set_bool("show_transforms", false));
        assert_eq!(ds.get_bool("show_transforms"), Some(false));
        assert!(ds.filterflag & ADS_FILTER_NOOBJ != 0);
        assert!(ds.set_bool("show_only_selected", true));
        assert_eq!(ds.get_bool("show_only_selected"), Some(true));
        assert_eq!(ds.get_bool("nope"), None);
    }
    #[test]
    fn layered_flow() {
        let mut act = Action::new("Walk");
        assert!(act.is_empty() && act.is_action_legacy() && act.is_action_layered());
        let (bag, fc) = act.fcurve_ensure_for_datablock("Cube", ID_OB, "location", 0, "Loc");
        assert_eq!(act.slots[0].identifier, "OBCube");
        assert_eq!(act.slots[0].name_display(), "Cube");
        let strip = &mut act.layers[0].strips[0];
        let handle = act.slots[0].handle;
        assert!(strip.key_insert(handle, "location", 0, 1.5, 10.0));
        assert!(strip.key_insert(handle, "location", 0, 2.5, 20.0));
        assert_eq!(strip.channelbags[bag].fcurves[fc].keys.len(), 2);
        assert_eq!(act.curve_frame_range(), (10.0, 20.0));
        assert!(!act.is_empty());
        act.set_use_frame_range(true);
        assert_eq!(act.frame_range(), (10.0, 20.0));
        act.set_frame_start(30.0);
        assert_eq!(act.frame_range(), (30.0, 30.0));
        act.deselect_keys();
        assert!(!act.layers[0].strips[0].channelbags[bag].fcurves[fc].keys[0].selected);
    }
    #[test]
    fn slots_layers_markers() {
        let mut act = Action::new("A");
        let mut rep = ReportList::default();
        let s0 = act.slot_new(ID_OB, "Cube");
        let s1 = act.slot_new(ID_OB, "Cube");
        assert_eq!(act.slots[s1].identifier, "OBCube.001");
        act.set_active_slot(Some(s1));
        assert_eq!(act.active_slot(), Some(s1));
        act.slot_set_name_display(s1, "Sphere");
        assert_eq!(act.slots[s1].identifier, "OBSphere");
        let dup = act.slot_duplicate(s0).unwrap();
        assert_ne!(act.slots[dup].handle, act.slots[s0].handle);
        act.layer_new("Layer", &mut rep);
        assert!(act.layer_new("Second", &mut rep).is_none());
        assert_eq!(rep.errors.len(), 1);
        act.pose_marker_new("Marker");
        act.pose_marker_new("Marker");
        act.set_active_pose_marker_index(9);
        assert_eq!(act.active_pose_marker_index(), 1);
        assert_eq!(act.active_pose_marker_index_range(), (0, 1));
        act.slot_remove(s0, &mut rep);
        // 2, not 3: s0 + s1 + duplicate = 3 slots, and upstream
        // rna_Action_slots_remove actually removes the slot.
        assert_eq!(act.slots.len(), 2);
    }
    #[test]
    fn channelbag_groups() {
        let mut bag = Channelbag::new(1);
        let fc = bag.fcurve_ensure("location", 0, "Loc");
        assert_eq!(bag.fcurve_ensure("location", 0, "Other"), fc);
        assert_eq!(bag.groups.len(), 1);
        assert_eq!(bag.group_channels("Loc"), vec![fc]);
        let copy = bag.fcurve_new_from_fcurve(&bag.fcurves[fc].clone(), Some("rotation_euler"));
        assert_eq!(bag.fcurves[copy].data_path, "rotation_euler");
        let mut rep = ReportList::default();
        bag.group_remove(0, &mut rep);
        assert_eq!(bag.fcurves[fc].group_name, None);
        bag.fcurve_clear();
        assert!(bag.fcurves.is_empty());
    }
}
