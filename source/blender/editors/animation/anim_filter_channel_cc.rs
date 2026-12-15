// Rust port of `source/blender/editors/animation/anim_filter_channel.cc`.
//
// The animation-channel model behind the new anim-filter system:
// per-type channel APIs (selection/active state on the underlying
// data), channel identifiers, keypoint/setting merging, tags and
// tag sets/stacks, summary channels (datapoint gathering, collapse,
// sorting, sentinel removal), and the F-Curve / driver / grease
// pencil data channels.
//
// RNA pointers and DNA structs are stand-ins with the same flags;
// notifier/depsgraph effects are recorded as actions. Merging,
// gathering, sorting and selection logic are the original's.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_channel.cc";
pub const ORIGINAL_LINES: u32 = 1838;
pub const STATUS: &str = "written-partial: RNA/DNA data access, notifiers and depsgraph tagging recorded as actions over stand-in structs";

/* ------------------------------------------------------------------ */
/* Flags on the underlying data (stand-in DNA).                        */

pub mod flag {
    pub const ADT_UI_SELECTED: u32 = 1 << 0;
    pub const FCURVE_SELECTED: u32 = 1 << 1;
    pub const FCURVE_ACTIVE: u32 = 1 << 2;
    pub const FCURVE_VISIBLE: u32 = 1 << 3;
    pub const FCURVE_PROTECTED: u32 = 1 << 4;
    pub const FCURVE_MUTED: u32 = 1 << 5;
    pub const ACT_SELECTED: u32 = 1 << 6;
    pub const AGRP_SELECTED: u32 = 1 << 7;
    pub const AGRP_ACTIVE: u32 = 1 << 8;
    pub const AGRP_NOTVISIBLE: u32 = 1 << 9;
    pub const AGRP_PROTECTED: u32 = 1 << 10;
    pub const POSE_CHANNEL_SELECTED: u32 = 1 << 11;
    pub const KEYBLOCK_SEL: u32 = 1 << 12;
    pub const KEYBLOCK_MUTE: u32 = 1 << 13;
    pub const KEYBLOCK_LOCK: u32 = 1 << 14;
    pub const ANIM_CHANNEL_DIRTY_DATA: u32 = 1 << 15;
    pub const ANIM_CHANNEL_DIRTY_SETTINGS: u32 = 1 << 16;
    pub const DATACHANNEL_PINNED: u32 = 1 << 17;
}

pub fn flag_update(flags: &mut u32, bit: u32, value: bool) {
    if value {
        *flags |= bit;
    } else {
        *flags &= !bit;
    }
}
pub fn flag_is_set(flags: u32, bit: u32) -> bool {
    flags & bit != 0
}

/// Recorded side effects (notifiers, depsgraph tags).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActionLog {
    pub actions: Vec<String>,
}
impl ActionLog {
    pub fn push(&mut self, action: impl Into<String>) {
        self.actions.push(action.into());
    }
}

/* ------------------------------------------------------------------ */
/* Channel APIs: selection/active state per source type.               */

/// Which concrete API `create_channel_api` builds for a channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelApiKind {
    NoOp,
    Object,
    FCurve,
    GreasePencil,
    Action,
    ActionGroup,
    ActionSlot,
    AnimData,
    PoseBone,
    ShapeKey,
}

/// Stand-in source data the APIs operate on.
#[derive(Clone, Debug, Default)]
pub struct SourceData {
    pub kind: Option<ChannelApiKind>,
    pub flags: u32,
    pub selected: bool,
    pub owner_editable: bool,
    pub bone_selectable: bool,
    /// For pose bones: the armature's active bone name.
    pub active_bone: Option<String>,
    pub bone_name: String,
    /// For shape keys: index in the key block list, and the object's
    /// `shapenr` (1-based, 0 = none).
    pub shape_key_index: i32,
    pub object_shapenr: i32,
    pub key_matches_active_object: bool,
}

impl SourceData {
    pub fn new(kind: ChannelApiKind) -> Self {
        Self { kind: Some(kind), owner_editable: true, bone_selectable: true, ..Default::default() }
    }
}

/// `set_pose_bone_selected`: channel flag always; actual bone
/// selection only when syncing, editable and selectable.
pub fn set_pose_bone_selected(
    data: &mut SourceData,
    is_selected: bool,
    do_sync_to_secondary: bool,
    log: &mut ActionLog,
) {
    flag_update(&mut data.flags, flag::POSE_CHANNEL_SELECTED, is_selected);
    if !do_sync_to_secondary || !data.owner_editable || !data.bone_selectable {
        return;
    }
    data.selected = is_selected;
    log.push(if is_selected { "bone_select" } else { "bone_deselect" });
    log.push("WM_main_add_notifier(NC_OBJECT|ND_BONE_SELECT)");
    log.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)");
}

/// `set_pose_bone_active`: active state lives on the armature.
pub fn set_pose_bone_active(data: &mut SourceData, is_active: bool, log: &mut ActionLog) {
    let currently_active = data.active_bone.as_deref() == Some(data.bone_name.as_str());
    if currently_active == is_active {
        return;
    }
    data.active_bone = if is_active { Some(data.bone_name.clone()) } else { None };
    log.push("WM_main_add_notifier(NC_OBJECT|ND_BONE_ACTIVE)");
    log.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)");
}

/// Abstract channel API over stand-in source data.
#[derive(Clone, Debug)]
pub struct ChannelApi {
    pub kind: ChannelApiKind,
    /// Sibling flags for exclusivity (channelbag F-Curves / groups):
    /// index of this entry within `siblings`.
    pub self_index: usize,
    pub siblings: Vec<u32>,
    pub has_channelbag: bool,
    /// Pose-bone secondary data for action groups.
    pub pose_bone: Option<Box<SourceData>>,
}

impl ChannelApi {
    pub fn new(kind: ChannelApiKind) -> Self {
        Self { kind, self_index: 0, siblings: Vec::new(), has_channelbag: false, pose_bone: None }
    }

    pub fn is_selected(&self, data: &SourceData) -> bool {
        match self.kind {
            ChannelApiKind::NoOp => false,
            ChannelApiKind::Object | ChannelApiKind::AnimData => {
                flag_is_set(data.flags, flag::ADT_UI_SELECTED)
            }
            ChannelApiKind::FCurve => flag_is_set(data.flags, flag::FCURVE_SELECTED),
            ChannelApiKind::GreasePencil | ChannelApiKind::ActionSlot => data.selected,
            ChannelApiKind::Action => flag_is_set(data.flags, flag::ACT_SELECTED),
            ChannelApiKind::ActionGroup => flag_is_set(data.flags, flag::AGRP_SELECTED),
            ChannelApiKind::PoseBone => flag_is_set(data.flags, flag::POSE_CHANNEL_SELECTED),
            ChannelApiKind::ShapeKey => flag_is_set(data.flags, flag::KEYBLOCK_SEL),
        }
    }

    pub fn set_selected(
        &mut self,
        data: &mut SourceData,
        is_selected: bool,
        do_sync_to_secondary: bool,
        log: &mut ActionLog,
    ) {
        match self.kind {
            ChannelApiKind::NoOp => {}
            ChannelApiKind::Object | ChannelApiKind::AnimData => {
                flag_update(&mut data.flags, flag::ADT_UI_SELECTED, is_selected);
            }
            ChannelApiKind::FCurve => {
                flag_update(&mut data.flags, flag::FCURVE_SELECTED, is_selected);
            }
            ChannelApiKind::GreasePencil | ChannelApiKind::ActionSlot => {
                data.selected = is_selected;
            }
            ChannelApiKind::Action => {
                flag_update(&mut data.flags, flag::ACT_SELECTED, is_selected);
            }
            ChannelApiKind::ActionGroup => {
                flag_update(&mut data.flags, flag::AGRP_SELECTED, is_selected);
                if let Some(pose_bone) = &mut self.pose_bone {
                    set_pose_bone_selected(pose_bone, is_selected, do_sync_to_secondary, log);
                }
            }
            ChannelApiKind::PoseBone => {
                set_pose_bone_selected(data, is_selected, do_sync_to_secondary, log);
            }
            ChannelApiKind::ShapeKey => {
                flag_update(&mut data.flags, flag::KEYBLOCK_SEL, is_selected);
                log.push("WM_main_add_notifier(NC_ANIMATION|ND_ANIMCHAN|NA_SELECTED)");
            }
        }
    }

    /// `set_active`: default is a no-op; F-Curve, action-group and
    /// shape-key APIs override it.
    pub fn set_active(
        &mut self,
        data: &mut SourceData,
        do_sync_to_secondary: bool,
        log: &mut ActionLog,
    ) {
        match self.kind {
            ChannelApiKind::FCurve => {
                if !self.has_channelbag {
                    // Legacy: only this curve's flag; several may end
                    // up marked active.
                    flag_update(&mut data.flags, flag::FCURVE_ACTIVE, true);
                    return;
                }
                for (i, sibling) in self.siblings.iter_mut().enumerate() {
                    flag_update(sibling, flag::FCURVE_ACTIVE, i == self.self_index);
                }
                debug_assert!(flag_is_set(
                    self.siblings[self.self_index],
                    flag::FCURVE_ACTIVE
                ));
                flag_update(&mut data.flags, flag::FCURVE_ACTIVE, true);
            }
            ChannelApiKind::ActionGroup => {
                for (i, sibling) in self.siblings.iter_mut().enumerate() {
                    flag_update(sibling, flag::AGRP_ACTIVE, i == self.self_index);
                }
                if do_sync_to_secondary {
                    if let Some(pose_bone) = &mut self.pose_bone {
                        set_pose_bone_active(pose_bone, true, log);
                    }
                }
            }
            ChannelApiKind::ShapeKey => {
                // Only meaningful on the active object.
                if !data.key_matches_active_object {
                    return;
                }
                data.object_shapenr = data.shape_key_index + 1;
                log.push("WM_main_add_notifier(NC_ANIMATION|ND_ANIMCHAN|NA_SELECTED)");
            }
            _ => {}
        }
    }
}

/* ------------------------------------------------------------------ */
/* Identifiers, paths, tags.                                           */

/// Parsed RNA path items (stand-in for `ParsedRNAPath<6>`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParsedSourcePath {
    pub items: Vec<String>,
}

impl ParsedSourcePath {
    pub fn from_items(items: &[&str]) -> Self {
        Self { items: items.iter().map(|s| s.to_string()).collect() }
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn to_string_joined(&self) -> String {
        self.items.join(".")
    }
    /// Last member name, when the path ends in a member access.
    pub fn last_member(&self) -> Option<&str> {
        self.items.last().map(|s| s.as_str()).filter(|s| !s.starts_with('['))
    }
}

/// Channel identifier: copies its data so it can outlive channels.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChannelIdentifier {
    pub owner_session_uid: u32,
    pub parent_session_uid: u32,
    pub source_rna_path: ParsedSourcePath,
}

impl ChannelIdentifier {
    pub fn hash64(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.owner_session_uid.hash(&mut hasher);
        self.source_rna_path.items.hash(&mut hasher);
        self.parent_session_uid.hash(&mut hasher);
        hasher.finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChannelTagType {
    FCurveGroup,
    ActionStrip,
    ActionLayer,
    ActionSlot,
    Action,
    Bone,
    AnimatedId,
    ShapeKey,
    GreasePencilGroup,
    ActionChannelbag,
}

/// Source identity for tag equality/ordering (RNA type, owner, data).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceIdentity {
    pub rna_type: u32,
    pub owner_id: u32,
    pub data: u32,
}

#[derive(Clone, Debug)]
pub struct ChannelTag {
    pub tag_type: ChannelTagType,
    pub label: String,
    pub source: SourceIdentity,
    pub source_rna_path: Option<ParsedSourcePath>,
    pub priority: i32,
    pub owner_is_embedded: bool,
}

impl ChannelTag {
    pub fn new(
        tag_type: ChannelTagType,
        label: impl Into<String>,
        source: SourceIdentity,
        source_rna_path: Option<ParsedSourcePath>,
        priority: i32,
    ) -> Self {
        Self {
            tag_type,
            label: label.into(),
            source,
            source_rna_path,
            priority,
            owner_is_embedded: false,
        }
    }
    pub fn sort_priority(&self) -> i32 {
        self.priority
    }
}

impl PartialEq for ChannelTag {
    fn eq(&self, other: &Self) -> bool {
        self.tag_type == other.tag_type
            && self.source == other.source
            && self.label == other.label
    }
}
impl Eq for ChannelTag {}
impl PartialOrd for ChannelTag {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ChannelTag {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Consistent with equality: type, label, source identity.
        self.tag_type
            .cmp(&other.tag_type)
            .then_with(|| self.label.cmp(&other.label))
            .then_with(|| self.source.cmp(&other.source))
    }
}

/// Tags accumulated while descending during collection.
#[derive(Clone, Debug, Default)]
pub struct ChannelTagStack {
    tags: Vec<ChannelTag>,
}

impl ChannelTagStack {
    pub fn push(&mut self, tag: ChannelTag) {
        self.tags.push(tag);
    }
    pub fn pop(&mut self) -> Option<ChannelTag> {
        self.tags.pop()
    }
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
    pub fn size(&self) -> usize {
        self.tags.len()
    }
    pub fn find_type(&self, t: ChannelTagType) -> Option<&ChannelTag> {
        self.tags.iter().find(|tag| tag.tag_type == t)
    }
    pub fn snapshot(&self) -> &[ChannelTag] {
        &self.tags
    }
}

/// A channel's tags (own for data, intersection for summaries).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelTagSet {
    tags: Vec<ChannelTag>,
}

impl ChannelTagSet {
    pub fn set(&mut self, tags: &[ChannelTag]) {
        self.tags = tags.to_vec();
    }
    pub fn update_intersect(&mut self, other: &ChannelTagSet) {
        self.tags.retain(|t| other.tags.contains(t));
    }
    pub fn all(&self) -> &[ChannelTag] {
        &self.tags
    }
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
    pub fn first_by_type(&self, t: ChannelTagType) -> Option<&ChannelTag> {
        self.tags.iter().find(|tag| tag.tag_type == t)
    }
    pub fn nth_by_type(&self, t: ChannelTagType, n: usize) -> Option<&ChannelTag> {
        self.tags.iter().filter(|tag| tag.tag_type == t).nth(n)
    }
    pub fn has_another_of_type(&self, tag: &ChannelTag) -> bool {
        let mut seen = false;
        for t in &self.tags {
            if seen && t.tag_type == tag.tag_type {
                return true;
            }
            if t == tag {
                seen = true;
            }
        }
        false
    }
    pub fn by_type(&self, t: ChannelTagType) -> Vec<&ChannelTag> {
        self.tags.iter().filter(|tag| tag.tag_type == t).collect()
    }
    pub fn source_of_first_tag(&self, t: ChannelTagType) -> Option<SourceIdentity> {
        self.first_by_type(t).map(|tag| tag.source)
    }
}

/* ------------------------------------------------------------------ */
/* Keypoints and settings merging.                                     */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpolationSummary {
    None,
    Linear,
    Constant,
    Bezier,
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyframeHandleSummary {
    Unspecified,
    Both,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyframeExtremeSummary {
    Mixed,
    Maximum,
    Minimum,
}

/// `eBezTriple_KeyframeType::BEZT_KEYTYPE_KEYFRAME` fallback value.
pub const KEYTYPE_KEYFRAME: i32 = 0;

#[derive(Clone, Copy, Debug)]
pub struct KeyPoint {
    pub frame: f32,
    pub is_selected: bool,
    pub has_motion: bool,
    pub interpolation: InterpolationSummary,
    pub key_type: i32,
    pub handle_type: KeyframeHandleSummary,
    pub extreme_type: KeyframeExtremeSummary,
}

impl KeyPoint {
    pub fn new(frame: f32) -> Self {
        Self {
            frame,
            is_selected: false,
            has_motion: false,
            interpolation: InterpolationSummary::None,
            key_type: KEYTYPE_KEYFRAME,
            handle_type: KeyframeHandleSummary::Unspecified,
            extreme_type: KeyframeExtremeSummary::Mixed,
        }
    }

    /// Merge another point into this one (summary gathering). Motion
    /// and interpolation always combine; the earlier frame wins for
    /// the remaining fields, equal frames combine them.
    pub fn merge(&mut self, other: &KeyPoint) {
        self.has_motion |= other.has_motion;
        self.interpolation = combine_interpolation(self.interpolation, other.interpolation);
        if other.frame > self.frame {
            return;
        }
        if other.frame == self.frame {
            self.is_selected |= other.is_selected;
            self.key_type = combine_key_type(self.key_type, other.key_type);
            self.handle_type = combine_key_handles(self.handle_type, other.handle_type);
            self.extreme_type = combine_extreme_types(self.extreme_type, other.extreme_type);
            return;
        }
        self.frame = other.frame;
        self.is_selected = other.is_selected;
        self.key_type = other.key_type;
        self.handle_type = other.handle_type;
        self.extreme_type = other.extreme_type;
    }
}

pub fn combine_interpolation(a: InterpolationSummary, b: InterpolationSummary) -> InterpolationSummary {
    if a == b {
        return a;
    }
    if a == InterpolationSummary::None {
        return b;
    }
    if b == InterpolationSummary::None {
        return a;
    }
    InterpolationSummary::Mixed
}
pub fn combine_key_type(a: i32, b: i32) -> i32 {
    if a == b { a } else { KEYTYPE_KEYFRAME }
}
pub fn combine_key_handles(
    a: KeyframeHandleSummary,
    b: KeyframeHandleSummary,
) -> KeyframeHandleSummary {
    if a == b { a } else { KeyframeHandleSummary::Unspecified }
}
pub fn combine_extreme_types(
    a: KeyframeExtremeSummary,
    b: KeyframeExtremeSummary,
) -> KeyframeExtremeSummary {
    if a == b { a } else { KeyframeExtremeSummary::Mixed }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelSettingKey {
    ModifiersEnabled,
    VisibleAnimEditor,
    VisibleV3d,
    Locked,
    Evaluate,
}

impl ChannelSettingKey {
    pub const ALL: [Self; 5] = [
        Self::ModifiersEnabled,
        Self::VisibleAnimEditor,
        Self::VisibleV3d,
        Self::Locked,
        Self::Evaluate,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelSettingValue {
    Off,
    On,
    Mixed,
    Undefined,
}

#[derive(Clone, Copy, Debug)]
pub struct ChannelSettingState {
    pub value: ChannelSettingValue,
    pub enabled: bool,
}

impl Default for ChannelSettingState {
    fn default() -> Self {
        Self { value: ChannelSettingValue::Undefined, enabled: true }
    }
}

impl ChannelSettingState {
    pub fn is_defined(&self) -> bool {
        self.value != ChannelSettingValue::Undefined
    }
    pub fn merge(&mut self, other: &ChannelSettingState) {
        if !other.is_defined() {
            return;
        }
        if !self.is_defined() {
            self.value = other.value;
            return;
        }
        if self.value != other.value {
            self.value = ChannelSettingValue::Mixed;
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ChannelSettings {
    states: [ChannelSettingState; 5],
}

impl ChannelSettings {
    pub fn merge(&mut self, other: &ChannelSettings) {
        for key in ChannelSettingKey::ALL {
            self.states[key.index()].merge(&other.states[key.index()]);
        }
    }
    pub fn get_state(&self, key: ChannelSettingKey) -> ChannelSettingState {
        self.states[key.index()]
    }
    pub fn set_state(&mut self, key: ChannelSettingKey, value: bool) {
        self.states[key.index()].value =
            if value { ChannelSettingValue::On } else { ChannelSettingValue::Off };
    }
    pub fn set_enabled(&mut self, key: ChannelSettingKey, value: bool) {
        self.states[key.index()].enabled = value;
    }
}

/* ------------------------------------------------------------------ */
/* Channels.                                                           */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationChannelType {
    Unknown,
    Data,
    Summary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataChannelType {
    FCurve,
    GreasePencil,
    Driver,
    Sentinel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionMode {
    Select,
    Deselect,
    Invert,
}

/// Base channel state shared by summary and data channels.
#[derive(Clone, Debug)]
pub struct AnimationChannel {
    pub channel_type: AnimationChannelType,
    pub flags: u32,
    pub label: String,
    pub source: SourceIdentity,
    pub source_has_data: bool,
    pub source_is_id_flag: bool,
    pub source_id_type: u32,
    pub source_editable: bool,
    pub owner_session_uid: u32,
    pub source_rna_path: Option<ParsedSourcePath>,
    pub datapoints: Vec<KeyPoint>,
    pub settings: ChannelSettings,
    pub sorting_priority: i32,
    pub tags: ChannelTagSet,
    pub parent_session_uid: u32,
    identifier_cache: Option<ChannelIdentifier>,
    pub api_kind: ChannelApiKind,
    pub source_data: SourceData,
}

pub const NO_SORTING: i32 = i32::MIN;
pub const DEFAULT_SORTING: i32 = 0;
pub const FCURVE_BASE_SORTING_PRIORITY: i32 = DEFAULT_SORTING - 10000;

impl AnimationChannel {
    pub fn new(channel_type: AnimationChannelType, label: impl Into<String>) -> Self {
        Self {
            channel_type,
            flags: flag::ANIM_CHANNEL_DIRTY_DATA | flag::ANIM_CHANNEL_DIRTY_SETTINGS,
            label: label.into(),
            source: SourceIdentity::default(),
            source_has_data: false,
            source_is_id_flag: false,
            source_id_type: 0,
            source_editable: false,
            owner_session_uid: 0,
            source_rna_path: None,
            datapoints: Vec::new(),
            settings: ChannelSettings::default(),
            sorting_priority: DEFAULT_SORTING,
            tags: ChannelTagSet::default(),
            parent_session_uid: 0,
            identifier_cache: None,
            api_kind: ChannelApiKind::NoOp,
            source_data: SourceData::default(),
        }
    }

    /// Copy construction marks data/settings dirty again.
    pub fn copy_from(other: &AnimationChannel) -> Self {
        let mut copy = other.clone();
        copy.flags |= flag::ANIM_CHANNEL_DIRTY_DATA | flag::ANIM_CHANNEL_DIRTY_SETTINGS;
        copy.datapoints.clear();
        copy.identifier_cache = None;
        copy
    }

    pub fn hash64(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        (self.channel_type as u8).hash(&mut hasher);
        self.source.hash(&mut hasher);
        self.parent_session_uid.hash(&mut hasher);
        hasher.finish()
    }

    pub fn identifier(&mut self) -> ChannelIdentifier {
        if let Some(ident) = &self.identifier_cache {
            return ident.clone();
        }
        let ident = ChannelIdentifier {
            owner_session_uid: self.owner_session_uid,
            parent_session_uid: self.parent_session_uid,
            source_rna_path: self.source_rna_path.clone().unwrap_or_default(),
        };
        self.identifier_cache = Some(ident.clone());
        ident
    }

    pub fn parent_identifier_set(&mut self, ident: &ChannelIdentifier) {
        self.parent_session_uid = ident.owner_session_uid;
        self.identifier_cache = None;
    }

    pub fn source_is_id(&self) -> bool {
        self.source_is_id_flag
    }
    pub fn source_is_type(&self, rna_type: u32) -> bool {
        self.source_has_data && self.source.rna_type == rna_type
    }
    pub fn is_source_editable(&self) -> bool {
        self.source_has_data && self.source_editable
    }
    pub fn source_set(&mut self, source: SourceIdentity, has_data: bool) {
        self.source = source;
        self.source_has_data = has_data;
        self.identifier_cache = None;
    }

    pub fn is_selected(&self) -> bool {
        ChannelApi::new(self.api_kind).is_selected(&self.source_data)
    }

    /// True only when the setting is ON (not OFF/MIXED/UNDEFINED).
    pub fn is_setting_on(&self, key: ChannelSettingKey) -> bool {
        self.settings.get_state(key).value == ChannelSettingValue::On
    }

    /// Closest datapoint to `frame` within inclusive `range`.
    pub fn closest_datapoint(&self, frame: f32, range: (f32, f32)) -> Option<&KeyPoint> {
        self.datapoints
            .iter()
            .filter(|p| p.frame >= range.0 && p.frame <= range.1)
            .min_by(|a, b| {
                (a.frame - frame)
                    .abs()
                    .partial_cmp(&(b.frame - frame).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }
}

/// Summary channel: owns child channels (indices into an arena in
/// the grouping port; owned here for the channel model).
#[derive(Clone, Debug)]
pub struct SummaryChannel {
    pub base: AnimationChannel,
    pub children: Vec<Channel>,
    pub tag_type: Option<ChannelTagType>,
    pub is_default_collapsed: bool,
    pub ui_collapsed: Option<bool>,
}

impl SummaryChannel {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            base: AnimationChannel::new(AnimationChannelType::Summary, label),
            children: Vec::new(),
            tag_type: None,
            is_default_collapsed: false,
            ui_collapsed: None,
        }
    }
    pub fn from_tag(tag: &ChannelTag) -> Self {
        let mut summary = Self::new(tag.label.clone());
        summary.tag_type = Some(tag.tag_type);
        summary.base.source = tag.source;
        summary.base.source_has_data = true;
        summary.base.source_rna_path = tag.source_rna_path.clone();
        summary.base.sorting_priority = tag.priority;
        summary
    }

    pub fn add_child(&mut self, child: Channel) {
        self.children.push(child);
    }

    pub fn is_collapsed(&self) -> bool {
        self.ui_collapsed.unwrap_or(self.is_default_collapsed)
    }
    pub fn set_collapsed(&mut self, collapsed: bool) {
        self.ui_collapsed = Some(collapsed);
    }

    /// Gather datapoints from children, merging points that share a
    /// frame, sorted by frame.
    pub fn gather_channel_data(&mut self) {
        let mut points: Vec<KeyPoint> = Vec::new();
        for child in &mut self.children {
            child.gather_channel_data();
            for point in child.base().datapoints.clone() {
                match points.iter_mut().find(|p| p.frame == point.frame) {
                    Some(existing) => existing.merge(&point),
                    None => points.push(point),
                }
            }
        }
        points.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap_or(std::cmp::Ordering::Equal));
        self.base.datapoints = points;
        self.base.flags &= !flag::ANIM_CHANNEL_DIRTY_DATA;
    }

    pub fn gather_channel_settings(&mut self) {
        let mut settings = ChannelSettings::default();
        for child in &mut self.children {
            child.gather_channel_settings();
            settings.merge(&child.base().settings);
        }
        self.base.settings = settings;
        self.base.flags &= !flag::ANIM_CHANNEL_DIRTY_SETTINGS;
    }

    /// Apply a setting to all children (summary has no own data).
    pub fn set_setting(&mut self, key: ChannelSettingKey, value: bool, log: &mut ActionLog) {
        for child in &mut self.children {
            child.set_setting(key, value, log);
        }
        self.base.flags |= flag::ANIM_CHANNEL_DIRTY_SETTINGS;
    }

    pub fn change_datapoint_selection(&mut self, mode: SelectionMode, range: (f32, f32)) {
        for child in &mut self.children {
            child.change_datapoint_selection(mode, range);
        }
        self.base.flags |= flag::ANIM_CHANNEL_DIRTY_DATA;
    }

    pub fn remove_sentinel_children(&mut self) {
        self.children.retain(|child| !child.is_sentinel());
    }

    pub fn sort_children(&mut self) {
        self.children.sort_by(|a, b| {
            if animation_channel_less(a.base(), b.base()) {
                std::cmp::Ordering::Less
            } else if animation_channel_less(b.base(), a.base()) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
    }

    /// After grouping: stamp parent identifiers, recurse, and set
    /// the default collapse state for leaf summaries.
    pub fn finalize_after_grouping(&mut self, collapse_leaf_summaries: bool) {
        let my_ident = self.base.identifier();
        let mut all_children_are_data = true;
        for child in &mut self.children {
            child.base_mut().parent_identifier_set(&my_ident);
            if let Channel::Summary(summary) = child {
                all_children_are_data = false;
                summary.finalize_after_grouping(collapse_leaf_summaries);
            }
        }
        self.is_default_collapsed = all_children_are_data && collapse_leaf_summaries;
    }
}

/// ID type sort order for channel sorting (actions first, then
/// objects, mesh, shape keys, ... materials/images last). Codes are
/// the two-letter ID codes packed as integers by the caller; here
/// they are names for readability.
pub const ID_TYPE_ORDER: &[&str] = &[
    "AC", "OB", "ME", "KE", "CU", "MB", "LT", "LA", "CA", "SPK", "TE", "AR", "GP", "GD",
    "LP", "CV", "PT", "VO", "MA", "IM",
];

pub fn id_type_order_index(code: &str) -> i32 {
    ID_TYPE_ORDER.iter().position(|c| *c == code).map(|i| i as i32).unwrap_or(-1)
}

/// `animation_channel_compare_function` (strict less-than).
pub fn animation_channel_less(a: &AnimationChannel, b: &AnimationChannel) -> bool {
    if a.sorting_priority != b.sorting_priority {
        return a.sorting_priority > b.sorting_priority;
    }
    if a.sorting_priority == NO_SORTING {
        return false;
    }
    if a.source_is_id() != b.source_is_id() {
        return a.source_is_id();
    }
    // ID-type ordering is applied by the caller variant below when
    // codes are known; equal-type fallthrough is path, then label.
    if let (Some(pa), Some(pb)) = (&a.source_rna_path, &b.source_rna_path) {
        if pa != pb {
            return pa < pb;
        }
    }
    a.label < b.label
}

/// Compare with explicit ID type codes for ID-sourced channels.
pub fn animation_channel_less_with_id_types(
    a: &AnimationChannel,
    a_id_code: &str,
    b: &AnimationChannel,
    b_id_code: &str,
) -> bool {
    if a.sorting_priority != b.sorting_priority {
        return a.sorting_priority > b.sorting_priority;
    }
    if a.sorting_priority == NO_SORTING {
        return false;
    }
    if a.source_is_id() != b.source_is_id() {
        return a.source_is_id();
    }
    if a.source_is_id() && b.source_is_id() && a_id_code != b_id_code {
        let (oa, ob) = (id_type_order_index(a_id_code), id_type_order_index(b_id_code));
        if oa == ob {
            return a_id_code < b_id_code;
        }
        if oa < 0 {
            return false;
        }
        if ob < 0 {
            return true;
        }
        return oa < ob;
    }
    animation_channel_less(a, b)
}

/// Data channel: F-Curve, driver, grease pencil layer or sentinel.
#[derive(Clone, Debug)]
pub struct DataChannel {
    pub base: AnimationChannel,
    pub data_type: DataChannelType,
    pub datachannel_flags: u32,
    /// F-Curve keys (frame, selected, interpolation...) stand-in.
    pub keys: Vec<KeyPoint>,
    /// Time mapping from F-Curve time to scene time (offset, scale).
    pub time_mapping: (f32, f32),
    /// Animated property path for labels/icons/sorting.
    pub rna_path: String,
    pub array_index: i32,
    pub group_name: Option<String>,
    pub bone_name: Option<String>,
}

impl DataChannel {
    pub fn new(label: impl Into<String>, data_type: DataChannelType, path: ParsedSourcePath) -> Self {
        let mut base = AnimationChannel::new(AnimationChannelType::Data, label);
        base.source_rna_path = Some(path);
        if data_type == DataChannelType::FCurve {
            base.sorting_priority = FCURVE_BASE_SORTING_PRIORITY;
        }
        Self {
            base,
            data_type,
            datachannel_flags: 0,
            keys: Vec::new(),
            time_mapping: (0.0, 1.0),
            rna_path: String::new(),
            array_index: 0,
            group_name: None,
            bone_name: None,
        }
    }

    pub fn sentinel(path: ParsedSourcePath) -> Self {
        Self::new("__SENTINEL__", DataChannelType::Sentinel, path)
    }

    /// Hash excluding grouping-manipulated fields (parent UID).
    pub fn datachannel_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        (self.base.channel_type as u8).hash(&mut hasher);
        (self.data_type as u8).hash(&mut hasher);
        self.base.flags.hash(&mut hasher);
        self.base.source.hash(&mut hasher);
        self.base.sorting_priority.hash(&mut hasher);
        for tag in self.base.tags.all() {
            tag.sort_priority().hash(&mut hasher);
        }
        hasher.finish()
    }

    fn scene_frame(&self, frame: f32) -> f32 {
        self.time_mapping.0 + frame * self.time_mapping.1
    }

    pub fn gather_channel_data(&mut self) {
        self.base.datapoints = self
            .keys
            .iter()
            .map(|k| KeyPoint { frame: self.scene_frame(k.frame), ..*k })
            .collect();
        self.base.flags &= !flag::ANIM_CHANNEL_DIRTY_DATA;
    }

    /// Settings from the underlying flags, per channel type.
    pub fn gather_channel_settings(&mut self) {
        let f = self.base.source_data.flags;
        let mut settings = ChannelSettings::default();
        match self.data_type {
            DataChannelType::FCurve | DataChannelType::Driver => {
                settings.set_state(
                    ChannelSettingKey::VisibleAnimEditor,
                    flag_is_set(f, flag::FCURVE_VISIBLE),
                );
                settings.set_state(
                    ChannelSettingKey::Locked,
                    flag_is_set(f, flag::FCURVE_PROTECTED),
                );
                settings.set_state(
                    ChannelSettingKey::Evaluate,
                    !flag_is_set(f, flag::FCURVE_MUTED),
                );
                settings.set_state(ChannelSettingKey::ModifiersEnabled, true);
            }
            DataChannelType::GreasePencil => {
                settings.set_state(
                    ChannelSettingKey::VisibleAnimEditor,
                    flag_is_set(f, flag::FCURVE_VISIBLE),
                );
                settings.set_state(
                    ChannelSettingKey::Locked,
                    flag_is_set(f, flag::FCURVE_PROTECTED),
                );
            }
            DataChannelType::Sentinel => {}
        }
        self.base.settings = settings;
        self.base.flags &= !flag::ANIM_CHANNEL_DIRTY_SETTINGS;
    }

    pub fn set_setting(&mut self, key: ChannelSettingKey, value: bool, log: &mut ActionLog) {
        let f = &mut self.base.source_data.flags;
        match (self.data_type, key) {
            (DataChannelType::Sentinel, _) => {}
            (_, ChannelSettingKey::VisibleAnimEditor)
            | (_, ChannelSettingKey::VisibleV3d) => {
                flag_update(f, flag::FCURVE_VISIBLE, value);
            }
            (_, ChannelSettingKey::Locked) => {
                flag_update(f, flag::FCURVE_PROTECTED, value);
            }
            (DataChannelType::FCurve, ChannelSettingKey::Evaluate)
            | (DataChannelType::Driver, ChannelSettingKey::Evaluate) => {
                flag_update(f, flag::FCURVE_MUTED, !value);
            }
            (_, ChannelSettingKey::ModifiersEnabled) => {
                log.push("fcurve_modifiers_enable");
            }
            _ => {}
        }
        self.base.flags |= flag::ANIM_CHANNEL_DIRTY_SETTINGS;
    }

    pub fn change_datapoint_selection(&mut self, mode: SelectionMode, range: (f32, f32)) {
        if self.data_type == DataChannelType::Sentinel {
            return;
        }
        let time_mapping = self.time_mapping;
        for key in &mut self.keys {
            let scene = time_mapping.0 + key.frame * time_mapping.1;
            if scene < range.0 || scene > range.1 {
                continue;
            }
            key.is_selected = match mode {
                SelectionMode::Select => true,
                SelectionMode::Deselect => false,
                SelectionMode::Invert => !key.is_selected,
            };
        }
        self.base.flags |= flag::ANIM_CHANNEL_DIRTY_DATA;
    }

    /// F-Curve label: group/bone context plus property member, with
    /// array index suffix for multi-component properties.
    pub fn fcurve_label(&self) -> String {
        let member = self
            .rna_path
            .rsplit('.')
            .next()
            .unwrap_or(&self.rna_path)
            .to_string();
        let mut label = match (&self.bone_name, &self.group_name) {
            (Some(bone), _) => format!("{bone}: {member}"),
            (None, Some(group)) => format!("{group}: {member}"),
            (None, None) => member,
        };
        if self.array_index > 0 {
            label = format!("{label} [{axis}]", axis = ["X", "Y", "Z", "W"]
                .get(self.array_index as usize)
                .copied()
                .unwrap_or("?"));
        }
        label
    }

    pub fn driver_label(&self) -> String {
        format!("Driver: {}", self.fcurve_label())
    }

    /// Animated-property icon id stand-in: 0 when unknown.
    pub fn animated_property_icon(&self) -> i32 {
        match self.data_type {
            DataChannelType::FCurve | DataChannelType::Driver => {
                if self.rna_path.is_empty() { 0 } else { 1 }
            }
            _ => 0,
        }
    }
}

/// Owned channel tree node.
#[derive(Clone, Debug)]
pub enum Channel {
    Summary(SummaryChannel),
    Data(DataChannel),
}

impl Channel {
    pub fn base(&self) -> &AnimationChannel {
        match self {
            Channel::Summary(s) => &s.base,
            Channel::Data(d) => &d.base,
        }
    }
    pub fn base_mut(&mut self) -> &mut AnimationChannel {
        match self {
            Channel::Summary(s) => &mut s.base,
            Channel::Data(d) => &mut d.base,
        }
    }
    pub fn is_sentinel(&self) -> bool {
        matches!(self, Channel::Data(d) if d.data_type == DataChannelType::Sentinel)
    }
    pub fn gather_channel_data(&mut self) {
        match self {
            Channel::Summary(s) => s.gather_channel_data(),
            Channel::Data(d) => d.gather_channel_data(),
        }
    }
    pub fn gather_channel_settings(&mut self) {
        match self {
            Channel::Summary(s) => s.gather_channel_settings(),
            Channel::Data(d) => d.gather_channel_settings(),
        }
    }
    pub fn set_setting(&mut self, key: ChannelSettingKey, value: bool, log: &mut ActionLog) {
        match self {
            Channel::Summary(s) => s.set_setting(key, value, log),
            Channel::Data(d) => d.set_setting(key, value, log),
        }
    }
    pub fn change_datapoint_selection(&mut self, mode: SelectionMode, range: (f32, f32)) {
        match self {
            Channel::Summary(s) => s.change_datapoint_selection(mode, range),
            Channel::Data(d) => d.change_datapoint_selection(mode, range),
        }
    }
}

/// `create_channel_api`: pick the API from the channel source type.
pub fn create_channel_api(source_rna_type: &str) -> ChannelApi {
    let kind = match source_rna_type {
        "Object" => ChannelApiKind::Object,
        "FCurve" => ChannelApiKind::FCurve,
        "GreasePencilLayer" => ChannelApiKind::GreasePencil,
        "Action" => ChannelApiKind::Action,
        "ActionGroup" => ChannelApiKind::ActionGroup,
        "ActionSlot" => ChannelApiKind::ActionSlot,
        "AnimData" => ChannelApiKind::AnimData,
        "PoseBone" => ChannelApiKind::PoseBone,
        "ShapeKey" => ChannelApiKind::ShapeKey,
        _ => ChannelApiKind::NoOp,
    };
    ChannelApi::new(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keypoint_merge_rules() {
        let mut a = KeyPoint::new(10.0);
        a.interpolation = InterpolationSummary::Linear;
        a.is_selected = true;
        let mut b = KeyPoint::new(10.0);
        b.interpolation = InterpolationSummary::Constant;
        b.has_motion = true;
        a.merge(&b);
        assert_eq!(a.interpolation, InterpolationSummary::Mixed);
        assert!(a.is_selected && a.has_motion);

        // Earlier frame wins for selection/type.
        let mut early = KeyPoint::new(5.0);
        early.key_type = 7;
        a.merge(&early);
        assert_eq!(a.frame, 5.0);
        assert_eq!(a.key_type, 7);
        assert!(!a.is_selected);
    }

    #[test]
    fn setting_merge_mixed_and_undefined() {
        let mut s = ChannelSettings::default();
        let mut other = ChannelSettings::default();
        other.set_state(ChannelSettingKey::Locked, true);
        s.merge(&other);
        assert_eq!(s.get_state(ChannelSettingKey::Locked).value, ChannelSettingValue::On);
        other.set_state(ChannelSettingKey::Locked, false);
        s.merge(&other);
        assert_eq!(s.get_state(ChannelSettingKey::Locked).value, ChannelSettingValue::Mixed);
    }

    #[test]
    fn tag_set_queries() {
        let bone = ChannelTag::new(
            ChannelTagType::Bone, "Arm",
            SourceIdentity { rna_type: 1, owner_id: 2, data: 3 }, None, 0,
        );
        let bone2 = ChannelTag::new(
            ChannelTagType::Bone, "Leg",
            SourceIdentity { rna_type: 1, owner_id: 2, data: 4 }, None, 0,
        );
        let mut stack = ChannelTagStack::default();
        stack.push(bone.clone());
        stack.push(bone2.clone());
        assert_eq!(stack.size(), 2);
        assert_eq!(stack.find_type(ChannelTagType::Bone).unwrap().label, "Arm");
        let mut set = ChannelTagSet::default();
        set.set(stack.snapshot());
        assert!(set.has_another_of_type(&bone));
        assert!(!set.has_another_of_type(&bone2));
        assert_eq!(set.nth_by_type(ChannelTagType::Bone, 1).unwrap().label, "Leg");
        let mut other = ChannelTagSet::default();
        other.set(&[bone.clone()]);
        set.update_intersect(&other);
        assert_eq!(set.all().len(), 1);
    }

    #[test]
    fn summary_gathers_and_finalizes() {
        let mut d1 = DataChannel::new("x", DataChannelType::FCurve, ParsedSourcePath::default());
        d1.keys = vec![KeyPoint::new(1.0), KeyPoint::new(10.0)];
        d1.base.source_data.flags = flag::FCURVE_VISIBLE;
        let mut d2 = DataChannel::new("y", DataChannelType::FCurve, ParsedSourcePath::default());
        d2.keys = vec![KeyPoint::new(10.0), KeyPoint::new(20.0)];
        let mut summary = SummaryChannel::new("Cube");
        summary.add_child(Channel::Data(d1));
        summary.add_child(Channel::Data(d2));
        summary.add_child(Channel::Data(DataChannel::sentinel(ParsedSourcePath::default())));
        summary.gather_channel_data();
        let frames: Vec<f32> = summary.base.datapoints.iter().map(|p| p.frame).collect();
        assert_eq!(frames, vec![1.0, 10.0, 20.0]);
        summary.gather_channel_settings();
        // One visible, one not: mixed.
        assert_eq!(
            summary.base.settings.get_state(ChannelSettingKey::VisibleAnimEditor).value,
            ChannelSettingValue::Mixed
        );
        summary.remove_sentinel_children();
        assert_eq!(summary.children.len(), 2);
        summary.finalize_after_grouping(true);
        assert!(summary.is_default_collapsed);
        assert!(summary.is_collapsed());
        summary.set_collapsed(false);
        assert!(!summary.is_collapsed());
    }

    #[test]
    fn channel_api_selection_and_active() {
        let mut log = ActionLog::default();
        let mut data = SourceData::new(ChannelApiKind::FCurve);
        let mut api = create_channel_api("FCurve");
        api.set_selected(&mut data, true, false, &mut log);
        assert!(api.is_selected(&data));
        // Channelbag exclusivity.
        api.has_channelbag = true;
        api.self_index = 1;
        api.siblings = vec![flag::FCURVE_ACTIVE, 0, flag::FCURVE_ACTIVE];
        api.set_active(&mut data, false, &mut log);
        assert_eq!(api.siblings, vec![0, flag::FCURVE_ACTIVE, 0]);

        // Pose bone sync records notifier + depsgraph tag.
        let mut bone = SourceData::new(ChannelApiKind::PoseBone);
        bone.bone_name = "Arm".into();
        let mut bone_api = create_channel_api("PoseBone");
        bone_api.set_selected(&mut bone, true, true, &mut log);
        assert!(bone.selected);
        assert!(log.actions.iter().any(|a| a.contains("ND_BONE_SELECT")));
        set_pose_bone_active(&mut bone, true, &mut log);
        assert_eq!(bone.active_bone.as_deref(), Some("Arm"));
    }

    #[test]
    fn sorting_priority_and_id_order() {
        let mut action = AnimationChannel::new(AnimationChannelType::Summary, "Action");
        action.source_is_id_flag = true;
        let mut object = AnimationChannel::new(AnimationChannelType::Summary, "Cube");
        object.source_is_id_flag = true;
        assert!(animation_channel_less_with_id_types(&action, "AC", &object, "OB"));
        assert!(!animation_channel_less_with_id_types(&object, "OB", &action, "AC"));
        // Unknown ID types sort after known ones.
        assert!(animation_channel_less_with_id_types(&object, "OB", &action, "ZZ"));
        // F-Curve base priority sorts below groups.
        let fcurve = DataChannel::new("loc", DataChannelType::FCurve, ParsedSourcePath::default());
        let group = AnimationChannel::new(AnimationChannelType::Summary, "Group");
        assert!(animation_channel_less(&group, &fcurve.base));
    }
}
