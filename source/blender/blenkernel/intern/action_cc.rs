// Rust port of upstream Blender file
// `source/blender/blenkernel/intern/action.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// Two halves: the Action datablock (init/copy/free/foreach-id, layered
// layers/strips/slots/channelbags, legacy group/curve lists, .blend
// write/read including the legacy-listbase conversion for old readers,
// asset metadata) and the Pose API that shares the file (channel
// find/ensure/active/mirrored, copy, IK-chain and constraint-flag scans,
// bone groups, rest pose, result copy, action evaluation into a work
// pose, UID uniqueness, pose .blend I/O and liblink rebuild rules).
// Omissions: DNA/Main/RNA/depsgraph are local values and counters;
// constraints are reduced to the fields the flag/IK scans read; preview
// images and IDProperties are presence flags / string maps; the actual
// .blend byte format is a snapshot struct; `what_does_obaction` evaluates
// F-Curves linearly into pose-channel fields instead of through RNA.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/action.cc";
pub const ORIGINAL_LINES: u32 = 2040;
pub const STATUS: &str = "written-partial";

pub const AGRP_MUTED: i32 = 1 << 4;
pub const AGRP_TEMP: i32 = 1 << 30;

pub const POSE_TRANSFORM_AT_CUSTOM_TX: i32 = 1 << 4;
pub const POSE_SELECTED: i32 = 1 << 6;
pub const POSE_RECALC: i32 = 1 << 0;
pub const POSE_CONSTRAINTS_TIMEDEPEND: i32 = 1 << 3;
pub const POSE_CONSTRAINTS_NEED_UPDATE_FLAGS: i32 = 1 << 7;

pub const IKSOLVER_STANDARD: i32 = 0;
pub const IKSOLVER_ITASC: i32 = 1;

/// `OB_LOCK_ROT4D`: lock quaternion components by default.
pub const OB_LOCK_ROT4D: i32 = (1 << 3) | (1 << 4) | (1 << 5) | (1 << 6);

pub const PCHAN_HAS_CONST: i32 = 1 << 0;
pub const PCHAN_HAS_IK: i32 = 1 << 1;
pub const PCHAN_HAS_NO_TARGET: i32 = 1 << 2;
pub const PCHAN_INFLUENCED_BY_IK: i32 = 1 << 3;
pub const PCHAN_HAS_SPLINEIK: i32 = 1 << 4;

pub const ARM_NO_CUSTOM: i32 = 1 << 11;
pub const BONE_CONNECTED: i32 = 1 << 4;
pub const BONE_INDEX_UNKNOWN: i32 = -1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WireColor {
    pub solid: [u8; 4],
    pub select: [u8; 4],
    pub active: [u8; 4],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoneColor {
    /// 0 = default, >0 = theme palette index, <0 = custom.
    pub palette_index: i32,
    pub custom: WireColor,
    pub custom_flag: i32,
}

impl BoneColor {
    pub fn effective_color<'a>(&'a self, theme: &'a [WireColor]) -> Option<&'a WireColor> {
        if self.palette_index > 0 {
            theme.get((self.palette_index - 1) as usize)
        } else if self.palette_index < 0 {
            Some(&self.custom)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActionGroup {
    pub name: String,
    pub flag: i32,
    /// Palette index mirroring `customCol`.
    pub custom_col: i32,
    pub cs: WireColor,
}

/// `action_group_colors_sync`: theme colors overwrite the group's stored
/// colors for palette groups; custom groups get placeholder colors once.
pub fn action_group_colors_sync(grp: &mut ActionGroup, theme: &[WireColor]) {
    if grp.custom_col == 0 {
        return;
    }
    if grp.custom_col > 0 {
        if let Some(col_set) = theme.get((grp.custom_col - 1) as usize) {
            grp.cs = *col_set;
        }
    } else if grp.cs.solid[0] == 0 {
        grp.cs.solid = [0xff, 0x00, 0x00, 255];
        grp.cs.select = [0x81, 0xe6, 0x14, 255];
        grp.cs.active = [0x18, 0xb6, 0xe0, 255];
    }
}

/// `action_group_colors_set`.
pub fn action_group_colors_set(grp: &mut ActionGroup, color: &BoneColor, theme: &[WireColor]) {
    grp.custom_col = color.palette_index;
    if let Some(effective) = color.effective_color(theme) {
        grp.cs = *effective;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub group_index: Option<usize>,
    /// (frame, value) keys, sorted.
    pub keys: Vec<(f32, f32)>,
}

impl FCurve {
    pub fn new(rna_path: impl Into<String>, array_index: i32) -> Self {
        Self { rna_path: rna_path.into(), array_index, group_index: None, keys: Vec::new() }
    }

    pub fn evaluate(&self, frame: f32) -> f32 {
        let Some(&(first_frame, first_value)) = self.keys.first() else { return 0.0 };
        if frame <= first_frame {
            return first_value;
        }
        for pair in self.keys.windows(2) {
            let ((fa, va), (fb, vb)) = (pair[0], pair[1]);
            if frame <= fb {
                return if fb == fa { vb } else { va + (vb - va) * (frame - fa) / (fb - fa) };
            }
        }
        self.keys.last().map_or(0.0, |&(_, value)| value)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Channelbag {
    pub fcurves: Vec<FCurve>,
    pub groups: Vec<ActionGroup>,
}

impl Channelbag {
    pub fn channel_group_find(&self, name: &str) -> Option<&ActionGroup> {
        self.groups.iter().find(|group| group.name == name)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripKeyframeData {
    pub channelbag: Channelbag,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strip {
    pub name: String,
    /// Index into the action's strip-keyframe-data array.
    pub keyframe_data_index: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layer {
    pub name: String,
    pub strips: Vec<Strip>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub handle: i32,
    pub identifier: String,
    /// ID names of slot users/owners (runtime caches upstream).
    pub runtime_users: Vec<String>,
    pub runtime_owners: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimeMarker {
    pub name: String,
    pub frame: i32,
    pub camera: Option<String>,
    pub prop: HashMap<String, String>,
}

/// The Action datablock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    pub name: String,
    pub groups: Vec<ActionGroup>,
    /// Legacy F-Curve list (pre-layered actions).
    pub curves: Vec<FCurve>,
    pub markers: Vec<TimeMarker>,
    pub layers: Vec<Layer>,
    pub layer_active_index: i32,
    pub strip_keyframe_data: Vec<StripKeyframeData>,
    pub slots: Vec<Slot>,
    pub last_slot_handle: i32,
    pub has_preview: bool,
    pub asset_metadata: Option<HashMap<String, String>>,
    pub embedded: bool,
}

impl Action {
    /// `action_init_data`: default-initialized action with this name.
    pub fn init(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }

    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
            && self.curves.is_empty()
            && self.markers.is_empty()
            && self.layers.is_empty()
            && self.strip_keyframe_data.is_empty()
            && self.slots.is_empty()
    }

    /// `action_copy_data`. Legacy curve group links are remapped by list
    /// position, exactly the upstream list-in-list fix-up. `no_preview`
    /// mirrors `LIB_ID_COPY_NO_PREVIEW`.
    pub fn copy_data(&self, no_preview: bool) -> Action {
        let mut copy = Action {
            name: self.name.clone(),
            groups: self.groups.clone(),
            curves: Vec::new(),
            markers: self.markers.clone(),
            layers: self.layers.clone(),
            layer_active_index: self.layer_active_index,
            strip_keyframe_data: self.strip_keyframe_data.clone(),
            slots: self.slots.clone(),
            last_slot_handle: self.last_slot_handle,
            has_preview: self.has_preview && !no_preview,
            asset_metadata: self.asset_metadata.clone(),
            embedded: self.embedded,
        };
        for fcurve in &self.curves {
            // Group link fix-up by parallel walk of both group lists.
            let mut fixed = fcurve.clone();
            if let Some(group_index) = fcurve.group_index {
                fixed.group_index = copy.groups.get(group_index).map(|_| group_index);
            }
            copy.curves.push(fixed);
        }
        copy
    }

    /// `action_free_data`: release everything, leaving an empty action.
    pub fn free_data(&mut self) {
        self.strip_keyframe_data.clear();
        self.layers.clear();
        self.slots.clear();
        self.curves.clear();
        self.groups.clear();
        self.markers.clear();
        self.has_preview = false;
        debug_assert!(self.is_empty());
    }

    /// `action_foreach_id`: slot users/owners (only when the slot-user cache
    /// is known clean) plus marker cameras. Returns referenced ID names and
    /// whether the cache must be invalidated because a callback renamed one.
    pub fn foreach_id<F: FnMut(&str) -> Option<String>>(
        &mut self,
        slot_user_cache_clean: bool,
        mut process: F,
    ) -> bool {
        let mut should_invalidate = false;
        if slot_user_cache_clean {
            for slot in &mut self.slots {
                for user in slot.runtime_users.iter_mut().chain(slot.runtime_owners.iter_mut()) {
                    if let Some(new_name) = process(user) {
                        if new_name != *user {
                            should_invalidate = true;
                        }
                        *user = new_name;
                    }
                }
            }
        }
        for marker in &mut self.markers {
            if let Some(camera) = &marker.camera {
                if let Some(new_name) = process(camera) {
                    marker.camera = Some(new_name);
                }
            }
        }
        should_invalidate
    }

    pub fn channelbag_for_slot(&self, slot_handle: i32) -> Option<&Channelbag> {
        // Single-strip keyframe actions: slot order matches data order in
        // this model; upstream resolves through the strip.
        let index = self.slots.iter().position(|slot| slot.handle == slot_handle)?;
        self.strip_keyframe_data.get(index).map(|data| &data.channelbag)
    }

    /// Legacy listbase views built for old .blend readers: all channelbag
    /// groups/curves flattened (`action_blend_write_make_legacy_*`).
    pub fn make_legacy_listbases(&self) -> (Vec<ActionGroup>, Vec<FCurve>) {
        let mut groups = Vec::new();
        let mut curves = Vec::new();
        for data in &self.strip_keyframe_data {
            groups.extend(data.channelbag.groups.iter().cloned());
            curves.extend(data.channelbag.fcurves.iter().cloned());
        }
        (groups, curves)
    }

    /// `action_asset_metadata_ensure`.
    pub fn asset_metadata_ensure(&mut self) -> &mut HashMap<String, String> {
        self.asset_metadata.get_or_insert_with(HashMap::new)
    }
}

/// `BKE_action_add`: a fresh action datablock in the database list.
pub fn action_add(actions: &mut Vec<Action>, name: &str) -> usize {
    actions.push(Action::init(name));
    actions.len() - 1
}

/// Snapshot of an action for .blend write/read, including the legacy
/// listbases an old reader would see.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionBlendData {
    pub action: Action,
    pub legacy_groups: Vec<ActionGroup>,
    pub legacy_curves: Vec<FCurve>,
}

pub fn action_blend_write(action: &Action) -> ActionBlendData {
    let (legacy_groups, legacy_curves) = action.make_legacy_listbases();
    ActionBlendData { action: action.clone(), legacy_groups, legacy_curves }
}

pub fn action_blend_read_data(data: ActionBlendData) -> Action {
    data.action
}

/* ------------------------------------------------------------------ */
/* Pose                                                                */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bone {
    pub name: String,
    pub flag: i32,
    pub parent: Option<String>,
    pub children: Vec<String>,
    /// Bone collections this bone belongs to (visibility checks).
    pub collections: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Armature {
    pub bones: Vec<Bone>,
    pub act_bone: Option<String>,
    pub flag: i32,
    pub visible_collections: HashSet<String>,
}

impl Armature {
    pub fn bone(&self, name: &str) -> Option<&Bone> {
        self.bones.iter().find(|bone| bone.name == name)
    }

    pub fn bone_indexed(&self, index: i32) -> Option<&Bone> {
        if index == BONE_INDEX_UNKNOWN {
            return None;
        }
        self.bones.get(index as usize)
    }

    pub fn bone_in_visible_collection(&self, bone: &Bone) -> bool {
        bone.collections.is_empty()
            || bone.collections.iter().any(|c| self.visible_collections.contains(c))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintType {
    Kinematic,
    FollowPath,
    SplineIk,
    Other,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Constraint {
    pub name: String,
    pub kind: ConstraintType,
    pub disabled: bool,
    /// IK: chain length (0 = to root, negative = recalc), auto-IK flag,
    /// tip flag, target object name and bone subtarget.
    pub ik_rootbone: i32,
    pub ik_auto: bool,
    pub ik_tip: bool,
    pub target_object: Option<String>,
    pub target_is_armature: bool,
    pub target_is_curve: bool,
    pub subtarget: String,
}

impl Default for ConstraintType {
    fn default() -> Self {
        ConstraintType::Other
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PoseChannel {
    pub name: String,
    pub bone_index: i32,
    pub parent: Option<String>,
    pub loc: [f32; 3],
    pub eul: [f32; 3],
    pub quat: [f32; 4],
    pub rot_axis: [f32; 3],
    pub rot_angle: f32,
    pub scale: [f32; 3],
    pub rotmode: i32,
    pub protectflag: i32,
    pub flag: i32,
    pub constflag: i32,
    pub agrp_index: i32,
    pub ikflag: i32,
    pub limitmin: [f32; 3],
    pub limitmax: [f32; 3],
    pub stiffness: [f32; 3],
    pub ikstretch: f32,
    pub ikrotweight: f32,
    pub iklinweight: f32,
    pub bbone_prev: Option<String>,
    pub bbone_next: Option<String>,
    pub constraints: Vec<Constraint>,
    pub custom_object: Option<String>,
    pub custom_tx: Option<String>,
    pub custom_scale_xyz: [f32; 3],
    pub custom_translation: [f32; 3],
    pub custom_rotation_euler: [f32; 3],
    pub custom_shape_wire_width: f32,
    pub color: BoneColor,
    pub drawflag: i32,
    pub pose_mat: [[f32; 4]; 4],
    pub chan_mat: [[f32; 4]; 4],
    pub pose_head: [f32; 3],
    pub pose_tail: [f32; 3],
    pub roll1: f32,
    pub roll2: f32,
    pub curve_in_x: f32,
    pub curve_in_z: f32,
    pub curve_out_x: f32,
    pub curve_out_z: f32,
    pub ease1: f32,
    pub ease2: f32,
    pub scale_in: [f32; 3],
    pub scale_out: [f32; 3],
    pub prop: Option<HashMap<String, String>>,
    pub system_properties: Option<HashMap<String, String>>,
    pub has_motion_path: bool,
    pub session_uid: u64,
    pub bbone_segments: i32,
}

pub const MAT4_IDENTITY: [[f32; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

static NEXT_SESSION_UID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// `BKE_pose_channel_session_uid_generate`.
pub fn session_uid_generate() -> u64 {
    NEXT_SESSION_UID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl PoseChannel {
    /// Defaults from `BKE_pose_channel_ensure`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            bone_index: BONE_INDEX_UNKNOWN,
            parent: None,
            loc: [0.0; 3],
            eul: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            rot_axis: [0.0, 1.0, 0.0],
            rot_angle: 0.0,
            scale: [1.0; 3],
            rotmode: 0,
            protectflag: OB_LOCK_ROT4D,
            flag: 0,
            constflag: 0,
            agrp_index: 0,
            ikflag: 0,
            limitmin: [-std::f32::consts::PI; 3],
            limitmax: [std::f32::consts::PI; 3],
            stiffness: [0.0; 3],
            ikstretch: 0.0,
            ikrotweight: 0.0,
            iklinweight: 0.0,
            bbone_prev: None,
            bbone_next: None,
            constraints: Vec::new(),
            custom_object: None,
            custom_tx: None,
            custom_scale_xyz: [1.0; 3],
            custom_translation: [0.0; 3],
            custom_rotation_euler: [0.0; 3],
            custom_shape_wire_width: 1.0,
            color: BoneColor::default(),
            drawflag: 0,
            pose_mat: MAT4_IDENTITY,
            chan_mat: MAT4_IDENTITY,
            pose_head: [0.0; 3],
            pose_tail: [0.0; 3],
            roll1: 0.0,
            roll2: 0.0,
            curve_in_x: 0.0,
            curve_in_z: 0.0,
            curve_out_x: 0.0,
            curve_out_z: 0.0,
            ease1: 0.0,
            ease2: 0.0,
            scale_in: [1.0; 3],
            scale_out: [1.0; 3],
            prop: None,
            system_properties: None,
            has_motion_path: false,
            session_uid: session_uid_generate(),
            bbone_segments: 0,
        }
    }

    /// `bPoseChannel::bone_get(armature)`.
    pub fn bone_get<'a>(&self, armature: &'a Armature) -> Option<&'a Bone> {
        armature.bone_indexed(self.bone_index)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose {
    pub chanbase: Vec<PoseChannel>,
    pub agroups: Vec<ActionGroup>,
    pub active_group: i32,
    pub iksolver: i32,
    pub has_ikparam: bool,
    pub flag: i32,
    pub stride_offset: [f32; 3],
    pub cyclic_offset: [f32; 3],
    /// Name -> index cache (`runtime->chanhash`); empty means unbuilt.
    pub chanhash: HashMap<String, usize>,
}

impl Pose {
    /// `BKE_pose_channel_find_name`.
    pub fn channel_find_name(&self, name: &str) -> Option<&PoseChannel> {
        if name.is_empty() {
            return None;
        }
        if !self.chanhash.is_empty() {
            return self.chanhash.get(name).and_then(|&index| self.chanbase.get(index));
        }
        self.chanbase.iter().find(|pchan| pchan.name == name)
    }

    pub fn channel_find_name_mut(&mut self, name: &str) -> Option<&mut PoseChannel> {
        if name.is_empty() {
            return None;
        }
        let index = if !self.chanhash.is_empty() {
            self.chanhash.get(name).copied()?
        } else {
            self.chanbase.iter().position(|pchan| pchan.name == name)?
        };
        self.chanbase.get_mut(index)
    }

    /// `BKE_pose_channel_ensure`: find or append with defaults.
    pub fn channel_ensure(&mut self, name: &str) -> &mut PoseChannel {
        debug_assert!(!name.is_empty());
        if let Some(index) = self.chanbase.iter().position(|pchan| pchan.name == name) {
            return &mut self.chanbase[index];
        }
        self.chanbase.push(PoseChannel::new(name));
        let index = self.chanbase.len() - 1;
        if !self.chanhash.is_empty() {
            self.chanhash.insert(name.to_owned(), index);
        }
        &mut self.chanbase[index]
    }

    /// `BKE_pose_channels_hash_ensure` / `_free`.
    pub fn channels_hash_ensure(&mut self) {
        if self.chanhash.is_empty() {
            self.chanhash = self
                .chanbase
                .iter()
                .enumerate()
                .map(|(index, pchan)| (pchan.name.clone(), index))
                .collect();
        }
    }

    pub fn channels_hash_free(&mut self) {
        self.chanhash.clear();
    }

    /// `BKE_pose_channels_is_valid` (debug check upstream).
    pub fn channels_is_valid(&self) -> bool {
        if self.chanhash.is_empty() {
            return true;
        }
        self.chanbase.iter().enumerate().all(|(index, pchan)| {
            self.chanhash.get(&pchan.name) == Some(&index)
        })
    }

    /// `BKE_pose_channel_get_mirrored`.
    pub fn channel_get_mirrored(&self, name: &str) -> Option<&PoseChannel> {
        let flipped = flip_side_name(name);
        if flipped != name {
            self.channel_find_name(&flipped)
        } else {
            None
        }
    }

    /// `BKE_pose_ikparam_get_name`.
    pub fn ikparam_get_name(&self) -> Option<&'static str> {
        match self.iksolver {
            IKSOLVER_STANDARD => None,
            IKSOLVER_ITASC => Some("bItasc"),
            _ => None,
        }
    }

    /// `BKE_pose_ikparam_init`.
    pub fn ikparam_init(&mut self) {
        if self.iksolver == IKSOLVER_ITASC {
            self.has_ikparam = true;
        }
    }

    /// `BKE_pose_copy_data_ex`. Internal links (custom_tx, bbone prev/next)
    /// are kept only when the named channel exists in the copy; constraints,
    /// motion paths and groups copy only with `copy_constraints`; session
    /// UIDs regenerate unless `no_main`.
    pub fn copy_data(&self, copy_constraints: bool, no_main: bool) -> Pose {
        let names: HashSet<&str> = self.chanbase.iter().map(|p| p.name.as_str()).collect();
        let mut out = Pose {
            chanbase: self.chanbase.clone(),
            agroups: if copy_constraints { self.agroups.clone() } else { Vec::new() },
            active_group: self.active_group,
            iksolver: self.iksolver,
            has_ikparam: self.has_ikparam,
            flag: self.flag,
            stride_offset: self.stride_offset,
            cyclic_offset: self.cyclic_offset,
            chanhash: HashMap::new(),
        };
        if out.chanbase.len() > 1 {
            out.channels_hash_ensure();
        }
        for pchan in &mut out.chanbase {
            if !no_main {
                pchan.session_uid = session_uid_generate();
            }
            for link in [&mut pchan.custom_tx, &mut pchan.bbone_prev, &mut pchan.bbone_next] {
                if let Some(name) = link {
                    if !names.contains(name.as_str()) {
                        *link = None;
                    }
                }
            }
            if !copy_constraints {
                pchan.constraints.clear();
                pchan.has_motion_path = false;
            }
            pchan.bbone_segments = 0;
        }
        out
    }

    /// `BKE_pose_channels_remove`: drop channels the filter accepts, clear
    /// links to them, and disable constraints targeting removed bones of
    /// this same object (`self_name`).
    pub fn channels_remove<F: Fn(&str) -> bool>(&mut self, self_name: &str, filter: F) {
        let removed: HashSet<String> = self
            .chanbase
            .iter()
            .filter(|pchan| filter(&pchan.name))
            .map(|pchan| pchan.name.clone())
            .collect();
        for pchan in &mut self.chanbase {
            if removed.contains(&pchan.name) {
                continue;
            }
            for con in &mut pchan.constraints {
                if con.target_object.as_deref() == Some(self_name)
                    && !con.subtarget.is_empty()
                    && filter(&con.subtarget)
                {
                    con.disabled = true;
                    con.subtarget.clear();
                }
            }
            for link in [&mut pchan.bbone_prev, &mut pchan.bbone_next, &mut pchan.custom_tx] {
                if let Some(name) = link {
                    if filter(name) {
                        *link = None;
                    }
                }
            }
        }
        self.chanbase.retain(|pchan| !removed.contains(&pchan.name));
        if !self.chanhash.is_empty() {
            self.chanhash.clear();
            self.channels_hash_ensure();
        }
    }

    /// `BKE_pose_free_data_ex` (IK solver state and runtime dropped).
    pub fn free_data(&mut self) {
        self.chanbase.clear();
        self.agroups.clear();
        self.has_ikparam = false;
        self.chanhash.clear();
    }

    /// `BKE_pose_add_group`: unique name (`.001` suffixing), becomes active.
    pub fn add_group(&mut self, name: Option<&str>) -> usize {
        let base = name.unwrap_or("Group");
        let mut unique = base.to_owned();
        let mut counter = 1;
        while self.agroups.iter().any(|group| group.name == unique) {
            unique = format!("{base}.{counter:03}");
            counter += 1;
        }
        self.agroups.push(ActionGroup { name: unique, ..Default::default() });
        self.active_group = self.agroups.len() as i32;
        self.agroups.len() - 1
    }

    /// `BKE_pose_remove_group` (1-based index; `index < 1` finds by name).
    pub fn remove_group(&mut self, name: &str, index: i32) {
        let idx = if index < 1 {
            match self.agroups.iter().position(|group| group.name == name) {
                Some(position) => position as i32 + 1,
                None => return,
            }
        } else {
            index
        };
        debug_assert!(idx > 0);
        for pchan in &mut self.chanbase {
            if pchan.agrp_index == idx {
                pchan.agrp_index = 0;
            } else if pchan.agrp_index > idx {
                pchan.agrp_index -= 1;
            }
        }
        if (idx as usize) <= self.agroups.len() {
            self.agroups.remove(idx as usize - 1);
        }
        if self.active_group >= idx {
            let has_groups = !self.agroups.is_empty();
            self.active_group -= 1;
            if self.active_group == 0 && has_groups {
                self.active_group = 1;
            } else if self.active_group < 0 || !has_groups {
                self.active_group = 0;
            }
        }
    }

    /// `BKE_pose_remove_group_index`.
    pub fn remove_group_index(&mut self, index: i32) {
        if index >= 1 {
            if let Some(group) = self.agroups.get(index as usize - 1) {
                let name = group.name.clone();
                self.remove_group(&name, index);
            }
        }
    }

    /// `BKE_pose_rest`.
    pub fn rest(&mut self, selected_bones_only: bool, armature: Option<&Armature>) {
        self.stride_offset = [0.0; 3];
        self.cyclic_offset = [0.0; 3];
        for pchan in &mut self.chanbase {
            if selected_bones_only {
                let has_bone = armature.is_some_and(|arm| pchan.bone_get(arm).is_some());
                if has_bone && pchan.flag & POSE_SELECTED == 0 {
                    continue;
                }
            }
            pchan.loc = [0.0; 3];
            pchan.eul = [0.0; 3];
            pchan.quat = [1.0, 0.0, 0.0, 0.0];
            pchan.rot_axis = [0.0, 1.0, 0.0];
            pchan.rot_angle = 0.0;
            pchan.scale = [1.0; 3];
            pchan.roll1 = 0.0;
            pchan.roll2 = 0.0;
            pchan.curve_in_x = 0.0;
            pchan.curve_in_z = 0.0;
            pchan.curve_out_x = 0.0;
            pchan.curve_out_z = 0.0;
            pchan.ease1 = 0.0;
            pchan.ease2 = 0.0;
            pchan.scale_in = [1.0; 3];
            pchan.scale_out = [1.0; 3];
        }
    }

    /// `BKE_pose_tag_recalc` (depsgraph relations tag is the caller's).
    pub fn tag_recalc(&mut self) {
        self.flag |= POSE_RECALC;
    }

    /// `BKE_pose_tag_update_constraint_flags`.
    pub fn tag_update_constraint_flags(&mut self) {
        self.flag |= POSE_CONSTRAINTS_NEED_UPDATE_FLAGS;
    }

    /// `BKE_pose_check_uids_unique_and_report`: problem lines upstream
    /// prints, returned instead.
    pub fn check_uids_unique(&self) -> Vec<String> {
        let mut used = HashSet::new();
        let mut problems = Vec::new();
        for pchan in &self.chanbase {
            if pchan.session_uid == 0 {
                problems.push(format!("Pose channel {} does not have UID generated.", pchan.name));
                continue;
            }
            if !used.insert(pchan.session_uid) {
                problems.push(format!("Pose channel {} has duplicate UID generated.", pchan.name));
            }
        }
        problems
    }
}

/// L/R name flipping (same rules as `BLI_string_flip_side_name`).
pub fn flip_side_name(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() < 3 {
        return name.to_owned();
    }
    let is_sep = |c: char| matches!(c, '.' | ' ' | '-' | '_');
    let (body, number) = if chars[chars.len() - 1].is_ascii_digit() {
        match name.rfind('.') {
            Some(dot) if name[dot + 1..].chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                (&name[..dot], &name[dot..])
            }
            _ => (name, ""),
        }
    } else {
        (name, "")
    };
    let body_chars: Vec<char> = body.chars().collect();
    let len = body_chars.len();
    let swap = |c: char| match c {
        'l' => Some('r'),
        'r' => Some('l'),
        'L' => Some('R'),
        'R' => Some('L'),
        _ => None,
    };
    if len > 1 && is_sep(body_chars[len - 2]) {
        if let Some(replacement) = swap(body_chars[len - 1]) {
            let stem: String = body_chars[..len - 1].iter().collect();
            return format!("{stem}{replacement}{number}");
        }
    }
    if len > 1 && is_sep(body_chars[1]) {
        if let Some(replacement) = swap(body_chars[0]) {
            let rest: String = body_chars[1..].iter().collect();
            return format!("{replacement}{rest}{number}");
        }
    }
    if len > 5 {
        let lower = body.to_ascii_lowercase();
        for (word, lower_swap, title_swap, upper_swap) in
            [("right", "left", "Left", "LEFT"), ("left", "right", "Right", "RIGHT")]
        {
            let start = if lower.starts_with(word) {
                Some(0)
            } else if lower.ends_with(word) {
                Some(body.len() - word.len())
            } else {
                None
            };
            if let Some(start) = start {
                let original = &body[start..start + word.len()];
                let mut it = original.chars();
                let first = it.next().unwrap_or(' ');
                let second = it.next().unwrap_or(' ');
                let replacement = if first.is_ascii_lowercase() {
                    lower_swap
                } else if second.is_ascii_uppercase() {
                    upper_swap
                } else {
                    title_swap
                };
                return format!("{}{}{}{}", &body[..start], replacement, &body[start + word.len()..], number);
            }
        }
    }
    format!("{body}{number}")
}

/// `BKE_pose_is_bonecoll_visible`.
pub fn pose_is_bonecoll_visible(arm: &Armature, pchan: &PoseChannel) -> bool {
    pchan.bone_get(arm).is_some_and(|bone| arm.bone_in_visible_collection(bone))
}

/// `BKE_pose_channel_active`.
pub fn pose_channel_active<'a>(
    pose: &'a Pose,
    arm: &Armature,
    check_bonecoll: bool,
) -> Option<&'a PoseChannel> {
    let act_bone = arm.act_bone.as_deref()?;
    pose.chanbase.iter().find(|pchan| {
        pchan.bone_get(arm).is_some_and(|bone| bone.name == act_bone)
            && (!check_bonecoll || pose_is_bonecoll_visible(arm, pchan))
    })
}

/// `BKE_pose_channel_active_or_first_selected`.
pub fn pose_channel_active_or_first_selected<'a>(
    pose: &'a Pose,
    arm: &Armature,
    is_selected: &dyn Fn(&PoseChannel, &Bone) -> bool,
) -> Option<&'a PoseChannel> {
    if let Some(pchan) = pose_channel_active(pose, arm, true) {
        if let Some(bone) = pchan.bone_get(arm) {
            if is_selected(pchan, bone) {
                return Some(pchan);
            }
        }
    }
    pose.chanbase.iter().find(|pchan| {
        pchan.bone_get(arm).is_some_and(|bone| is_selected(pchan, bone))
    })
}

/// `BKE_pose_channel_in_IK_chain`: real (non-auto) IK on this channel or a
/// descendant, respecting each constraint's chain length.
pub fn pose_channel_in_ik_chain(pose: &Pose, arm: &Armature, pchan_name: &str) -> bool {
    fn recurse(pose: &Pose, arm: &Armature, name: &str, level: i32, depth: usize) -> bool {
        if depth > 512 {
            return false;
        }
        let Some(pchan) = pose.channel_find_name(name) else { return false };
        for con in &pchan.constraints {
            if con.kind == ConstraintType::Kinematic
                && (con.ik_rootbone == 0 || con.ik_rootbone > level)
                && !con.ik_auto
            {
                return true;
            }
        }
        if let Some(bone) = pchan.bone_get(arm) {
            // Upstream walks `bone->childbase`; this model also records
            // the inverse `parent` link, so union both (deduped) rather
            // than trusting only one side of the redundant pair.
            let mut children: Vec<&str> = bone.children.iter().map(String::as_str).collect();
            for other in &arm.bones {
                if other.parent.as_deref() == Some(name) && !children.contains(&other.name.as_str())
                {
                    children.push(other.name.as_str());
                }
            }
            for child in children {
                if pose.channel_find_name(child).is_some()
                    && recurse(pose, arm, child, level + 1, depth + 1)
                {
                    return true;
                }
            }
        }
        false
    }
    recurse(pose, arm, pchan_name, 0, 0)
}

fn transform_follows_custom_tx(arm: &Armature, pchan: &PoseChannel) -> bool {
    arm.flag & ARM_NO_CUSTOM == 0
        && pchan.custom_object.is_some()
        && pchan.custom_tx.is_some()
        && pchan.flag & POSE_TRANSFORM_AT_CUSTOM_TX != 0
}

/// `BKE_pose_channel_transform_orientation`: 3x3 of own or custom-tx pose mat.
pub fn pose_channel_transform_orientation(
    arm: &Armature,
    pose: &Pose,
    pchan: &PoseChannel,
) -> [[f32; 3]; 3] {
    let source = if transform_follows_custom_tx(arm, pchan) {
        pchan
            .custom_tx
            .as_deref()
            .and_then(|name| pose.channel_find_name(name))
            .unwrap_or(pchan)
    } else {
        pchan
    };
    std::array::from_fn(|col| std::array::from_fn(|row| source.pose_mat[col][row]))
}

/// `BKE_pose_channel_transform_location`.
pub fn pose_channel_transform_location(
    arm: &Armature,
    pose: &Pose,
    pchan: &PoseChannel,
) -> [f32; 3] {
    let source = if transform_follows_custom_tx(arm, pchan) {
        pchan
            .custom_tx
            .as_deref()
            .and_then(|name| pose.channel_find_name(name))
            .unwrap_or(pchan)
    } else {
        pchan
    };
    [source.pose_mat[3][0], source.pose_mat[3][1], source.pose_mat[3][2]]
}

/// `BKE_pose_channel_free_ex`: clear custom object, motion path,
/// constraints, properties and b-bone cache.
pub fn pose_channel_free(pchan: &mut PoseChannel) {
    pchan.custom_object = None;
    pchan.has_motion_path = false;
    pchan.constraints.clear();
    pchan.prop = None;
    pchan.system_properties = None;
    pchan.bbone_segments = 0;
}

/// `BKE_pose_channel_runtime_reset_on_copy`: keep only the session UID of
/// the runtime state (here: b-bone cache).
pub fn pose_channel_runtime_reset_on_copy(pchan: &mut PoseChannel) {
    pchan.bbone_segments = 0;
}

/// `BKE_pose_channel_copy_data`: settings (not transform values) from
/// another channel.
pub fn pose_channel_copy_data(dst: &mut PoseChannel, src: &PoseChannel) {
    dst.protectflag = src.protectflag;
    dst.rotmode = src.rotmode;
    dst.agrp_index = src.agrp_index;
    dst.ikflag = src.ikflag;
    dst.limitmin = src.limitmin;
    dst.limitmax = src.limitmax;
    dst.stiffness = src.stiffness;
    dst.ikstretch = src.ikstretch;
    dst.ikrotweight = src.ikrotweight;
    dst.iklinweight = src.iklinweight;
    dst.bbone_next.clone_from(&src.bbone_next);
    dst.bbone_prev.clone_from(&src.bbone_prev);
    dst.constraints.clone_from(&src.constraints);
    dst.prop.clone_from(&src.prop);
    dst.system_properties.clone_from(&src.system_properties);
    dst.custom_object.clone_from(&src.custom_object);
    dst.custom_scale_xyz = src.custom_scale_xyz;
    dst.custom_translation = src.custom_translation;
    dst.custom_rotation_euler = src.custom_rotation_euler;
    dst.custom_shape_wire_width = src.custom_shape_wire_width;
    dst.color.clone_from(&src.color);
    dst.drawflag = src.drawflag;
}

/// `BKE_pose_update_constraint_flags`.
pub fn pose_update_constraint_flags(pose: &mut Pose, arm: &Armature) {
    pose.flag &= !POSE_CONSTRAINTS_TIMEDEPEND;
    // Parent lookup by name for IK chain marking.
    let parents: HashMap<String, Option<String>> = pose
        .chanbase
        .iter()
        .map(|pchan| (pchan.name.clone(), pchan.parent.clone()))
        .collect();
    let mut influenced: HashSet<String> = HashSet::new();
    let mut time_dependent = false;

    for pchan in &pose.chanbase {
        for con in &pchan.constraints {
            match con.kind {
                ConstraintType::Kinematic => {
                    let chain_tip = if con.ik_tip {
                        Some(pchan.name.clone())
                    } else {
                        pchan.parent.clone()
                    };
                    let mut rootbone = con.ik_rootbone;
                    if rootbone < 0 {
                        // Recalc: count connected ancestors from the tip.
                        rootbone = 0;
                        let mut bone = chain_tip
                            .as_deref()
                            .and_then(|name| pose.channel_find_name(name))
                            .and_then(|tip| tip.bone_get(arm));
                        while let Some(current) = bone {
                            rootbone += 1;
                            if current.flag & BONE_CONNECTED == 0 {
                                break;
                            }
                            bone = current.parent.as_deref().and_then(|name| arm.bone(name));
                        }
                    }
                    let mut chain_bone = chain_tip;
                    let mut index = 0;
                    while let Some(name) = chain_bone {
                        if rootbone != 0 && index >= rootbone {
                            break;
                        }
                        influenced.insert(name.clone());
                        chain_bone = parents.get(&name).cloned().flatten();
                        index += 1;
                    }
                }
                ConstraintType::FollowPath => {
                    if con.target_object.is_some() && con.target_is_curve {
                        time_dependent = true;
                    }
                }
                _ => {}
            }
        }
    }

    for pchan in &mut pose.chanbase {
        pchan.constflag = 0;
        for con in &pchan.constraints {
            pchan.constflag |= PCHAN_HAS_CONST;
            match con.kind {
                ConstraintType::Kinematic => {
                    pchan.constflag |= PCHAN_HAS_IK;
                    if con.target_object.is_none()
                        || (con.target_is_armature && con.subtarget.is_empty())
                    {
                        pchan.constflag |= PCHAN_HAS_NO_TARGET;
                    }
                }
                ConstraintType::SplineIk => pchan.constflag |= PCHAN_HAS_SPLINEIK,
                _ => {}
            }
        }
        if influenced.contains(&pchan.name) {
            pchan.constflag |= PCHAN_INFLUENCED_BY_IK;
        }
    }
    if time_dependent {
        pose.flag |= POSE_CONSTRAINTS_TIMEDEPEND;
    }
    pose.flag &= !POSE_CONSTRAINTS_NEED_UPDATE_FLAGS;
}

/// `BKE_pose_copy_pchan_result`.
pub fn pose_copy_pchan_result(dst: &mut PoseChannel, src: &PoseChannel) {
    dst.pose_mat = src.pose_mat;
    dst.chan_mat = src.chan_mat;
    dst.loc = src.loc;
    dst.quat = src.quat;
    dst.eul = src.eul;
    dst.scale = src.scale;
    dst.pose_head = src.pose_head;
    dst.pose_tail = src.pose_tail;
    dst.roll1 = src.roll1;
    dst.roll2 = src.roll2;
    dst.curve_in_x = src.curve_in_x;
    dst.curve_in_z = src.curve_in_z;
    dst.curve_out_x = src.curve_out_x;
    dst.curve_out_z = src.curve_out_z;
    dst.ease1 = src.ease1;
    dst.ease2 = src.ease2;
    dst.scale_in = src.scale_in;
    dst.scale_out = src.scale_out;
    dst.rotmode = src.rotmode;
    dst.flag = src.flag;
    dst.protectflag = src.protectflag;
}

/// `BKE_pose_copy_result`: by channel name; false for missing/same pose
/// (identity check is the caller's `same` flag in this value model).
pub fn pose_copy_result(to: &mut Pose, from: &Pose) -> bool {
    for pchan_from in &from.chanbase {
        if let Some(pchan_to) = to.channel_find_name_mut(&pchan_from.name) {
            let src = pchan_from.clone();
            pose_copy_pchan_result(pchan_to, &src);
        }
    }
    true
}

/// `what_does_obaction`: evaluate an action (optionally one channel group)
/// at `eval_time` into a work pose. Curves address
/// `pose.bones["Name"].<field>`; unknown paths are skipped, as unresolved
/// RNA paths are upstream.
pub fn what_does_obaction(
    pose: &mut Pose,
    action: &Action,
    slot_handle: i32,
    group_name: Option<&str>,
    eval_time: f32,
) {
    let curves: Vec<FCurve> = match group_name {
        Some(name) if !name.is_empty() => {
            let Some(bag) = action.channelbag_for_slot(slot_handle) else { return };
            let Some(group) = bag.channel_group_find(name) else { return };
            if group.flag & AGRP_MUTED != 0 {
                return;
            }
            let group_index = bag.groups.iter().position(|g| g.name == name);
            bag.fcurves
                .iter()
                .filter(|fcu| fcu.group_index == group_index)
                .cloned()
                .collect()
        }
        _ => action
            .channelbag_for_slot(slot_handle)
            .map(|bag| bag.fcurves.clone())
            .unwrap_or_else(|| action.curves.clone()),
    };
    if pose.chanbase.len() > 1 {
        pose.channels_hash_ensure();
    }
    for fcu in &curves {
        let Some((bone_name, field)) = parse_pose_bone_path(&fcu.rna_path) else { continue };
        let value = fcu.evaluate(eval_time);
        let Some(pchan) = pose.channel_find_name_mut(&bone_name) else { continue };
        let index = fcu.array_index;
        match (field, index) {
            ("location", 0..=2) => pchan.loc[index as usize] = value,
            ("rotation_euler", 0..=2) => pchan.eul[index as usize] = value,
            ("rotation_quaternion", 0..=3) => pchan.quat[index as usize] = value,
            ("rotation_axis_angle", 0..=2) => pchan.rot_axis[index as usize] = value,
            ("rotation_axis_angle", 3) => pchan.rot_angle = value,
            ("scale", 0..=2) => pchan.scale[index as usize] = value,
            _ => {}
        }
    }
}

fn parse_pose_bone_path(path: &str) -> Option<(String, &str)> {
    let rest = path.strip_prefix("pose.bones[\"")?;
    let mut name = String::new();
    let mut chars = rest.chars();
    loop {
        match chars.next()? {
            '\\' => name.push(chars.next()?),
            '"' => break,
            c => name.push(c),
        }
    }
    let field = chars.as_str().strip_prefix("].")?;
    Some((name, field))
}

/// Pose .blend snapshot (`BKE_pose_blend_write` / `_read_data`): channels
/// and groups, runtime reset, fresh session UIDs, rotmode clamped.
#[derive(Clone, Debug, PartialEq)]
pub struct PoseBlendData {
    pub pose: Pose,
    pub ikparam_struct_name: Option<String>,
}

pub fn pose_blend_write(pose: &Pose) -> PoseBlendData {
    PoseBlendData { pose: pose.clone(), ikparam_struct_name: pose.ikparam_get_name().map(str::to_owned) }
}

pub fn pose_blend_read_data(data: PoseBlendData) -> Pose {
    let mut pose = data.pose;
    pose.chanhash.clear();
    for pchan in &mut pose.chanbase {
        pchan.session_uid = session_uid_generate();
        pchan.bbone_segments = 0;
        pchan.rotmode = pchan.rotmode.clamp(-1, 6);
    }
    pose.has_ikparam = data.ikparam_struct_name.as_deref() == Some("bItasc");
    pose
}

/// `BKE_pose_blend_read_after_liblink` decision: rebuild when not undo and
/// libraries differ, or any channel lost its name; armature custom shapes
/// are cleared either way. Returns whether a rebuild/tag is needed.
pub fn pose_blend_read_after_liblink(
    pose: &mut Pose,
    object_lib: Option<&str>,
    armature_lib: Option<&str>,
    is_undo: bool,
    custom_is_armature: &dyn Fn(&str) -> bool,
) -> bool {
    let mut rebuild = !is_undo && object_lib != armature_lib;
    for pchan in &mut pose.chanbase {
        if let Some(custom) = &pchan.custom_object {
            if custom_is_armature(custom) {
                pchan.custom_object = None;
            }
        }
        if pchan.name.is_empty() {
            rebuild = true;
        }
    }
    if rebuild {
        pose.tag_recalc();
    }
    rebuild
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_colors_sync_and_set() {
        let theme = vec![WireColor { solid: [1, 2, 3, 255], select: [4, 5, 6, 255], active: [7, 8, 9, 255] }];
        let mut grp = ActionGroup { custom_col: 1, ..Default::default() };
        action_group_colors_sync(&mut grp, &theme);
        assert_eq!(grp.cs.solid, [1, 2, 3, 255]);
        let mut custom = ActionGroup { custom_col: -1, ..Default::default() };
        action_group_colors_sync(&mut custom, &theme);
        assert_eq!(custom.cs.solid, [0xff, 0x00, 0x00, 255]);
        let color = BoneColor { palette_index: 1, ..Default::default() };
        let mut set = ActionGroup::default();
        action_group_colors_set(&mut set, &color, &theme);
        assert_eq!(set.custom_col, 1);
        assert_eq!(set.cs.active, [7, 8, 9, 255]);
    }

    #[test]
    fn pose_channel_ensure_defaults_and_groups() {
        let mut pose = Pose::default();
        let pchan = pose.channel_ensure("Arm.L");
        assert_eq!(pchan.scale, [1.0; 3]);
        assert_eq!(pchan.quat, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(pchan.protectflag, OB_LOCK_ROT4D);
        assert_eq!(pchan.limitmax[0], std::f32::consts::PI);
        pose.channel_ensure("Arm.R");
        assert_eq!(pose.chanbase.len(), 2);
        assert!(pose.channel_get_mirrored("Arm.L").is_some());
        assert!(pose.channel_find_name("").is_none());

        pose.add_group(Some("Group"));
        pose.add_group(Some("Group"));
        assert_eq!(pose.agroups[1].name, "Group.001");
        assert_eq!(pose.active_group, 2);
        pose.chanbase[0].agrp_index = 1;
        pose.chanbase[1].agrp_index = 2;
        pose.remove_group_index(1);
        assert_eq!(pose.chanbase[0].agrp_index, 0);
        assert_eq!(pose.chanbase[1].agrp_index, 1);
        assert_eq!(pose.active_group, 1);
    }

    #[test]
    fn rest_and_copy_result_and_uids() {
        let mut pose = Pose::default();
        pose.channel_ensure("A").loc = [1.0, 2.0, 3.0];
        pose.channel_ensure("B").flag |= POSE_SELECTED;
        pose.chanbase[1].loc = [4.0, 0.0, 0.0];
        let mut selected_rest = pose.clone();
        selected_rest.rest(true, None);
        // Without an armature the selected-only skip does not apply upstream
        // (it requires a bone), so both reset.
        assert_eq!(selected_rest.chanbase[0].loc, [0.0; 3]);

        let mut target = Pose::default();
        target.channel_ensure("A");
        assert!(pose_copy_result(&mut target, &pose));
        assert_eq!(target.chanbase[0].loc, [1.0, 2.0, 3.0]);
        assert!(pose.check_uids_unique().is_empty());
        pose.chanbase[1].session_uid = pose.chanbase[0].session_uid;
        assert_eq!(pose.check_uids_unique().len(), 1);
    }

    #[test]
    fn constraint_flags_ik_chain() {
        let mut arm = Armature::default();
        arm.bones.push(Bone { name: "Root".to_owned(), flag: BONE_CONNECTED, ..Default::default() });
        arm.bones.push(Bone {
            name: "Tip".to_owned(),
            parent: Some("Root".to_owned()),
            ..Default::default()
        });
        let mut pose = Pose::default();
        let root = pose.channel_ensure("Root");
        root.bone_index = 0;
        let tip = pose.channel_ensure("Tip");
        tip.bone_index = 1;
        tip.parent = Some("Root".to_owned());
        tip.constraints.push(Constraint {
            kind: ConstraintType::Kinematic,
            ik_rootbone: 2,
            target_object: Some("OBTarget".to_owned()),
            ..Default::default()
        });
        pose_update_constraint_flags(&mut pose, &arm);
        assert_ne!(pose.chanbase[1].constflag & PCHAN_HAS_IK, 0);
        assert_ne!(pose.chanbase[0].constflag & PCHAN_INFLUENCED_BY_IK, 0);
        assert!(pose_channel_in_ik_chain(&pose, &arm, "Root"));
    }

    #[test]
    fn what_does_obaction_evaluates_into_pose() {
        let mut action = Action::init("AC");
        action.slots.push(Slot { handle: 1, identifier: "OB".to_owned(), ..Default::default() });
        let mut curve = FCurve::new("pose.bones[\"Arm.L\"].location", 0);
        curve.keys = vec![(1.0, 0.0), (11.0, 10.0)];
        action.strip_keyframe_data.push(StripKeyframeData {
            channelbag: Channelbag { fcurves: vec![curve], groups: Vec::new() },
        });
        let mut pose = Pose::default();
        pose.channel_ensure("Arm.L");
        what_does_obaction(&mut pose, &action, 1, None, 6.0);
        assert_eq!(pose.chanbase[0].loc[0], 5.0);
    }
}
