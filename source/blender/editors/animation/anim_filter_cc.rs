//! Rust port of `source/blender/editors/animation/anim_filter.cc`.
//!
//! The legacy animation filtering system: resolving the animation
//! context from the active editor space, then building the filtered
//! `bAnimListElem` channel list for action/shape-key/grease-pencil/
//! mask/cache-file/dope-sheet/graph/NLA/timeline modes — F-Curve
//! visibility/selection/name/error filtering, action slots and
//! groups, NLA tracks/strips, shape keys, grease pencil layers,
//! masks, and the dope-sheet object/scene traversal — plus the new
//! `ChannelArena` ownership/hash/active-channel machinery and space
//! synchronisation helpers at the end of the file.
//!
//! DNA/RNA/context access is stand-in data; filter predicates,
//! traversal order, summary handling and list cleanup are the
//! original logic. UI/depsgraph effects are recorded as actions.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_filter.cc";
pub const ORIGINAL_LINES: u32 = 4416;
pub const STATUS: &str = "written-partial: DNA/RNA/context traversal over stand-in scene data; per-ID-type dope-sheet sub-traversals unified into one typed tree walk";

/* ------------------------------------------------------------------ */
/* Filter flags.                                                       */

/// `eAnimFilter_Flags`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimFilterFlags(pub u32);

impl AnimFilterFlags {
    pub const DATA_VISIBLE: Self = Self(1 << 0);
    pub const LIST_VISIBLE: Self = Self(1 << 1);
    pub const CURVE_VISIBLE: Self = Self(1 << 2);
    pub const LIST_CHANNELS: Self = Self(1 << 3);
    pub const ACTIVE: Self = Self(1 << 4);
    pub const ACTGROUPED: Self = Self(1 << 5);
    pub const SEL: Self = Self(1 << 6);
    pub const UNSEL: Self = Self(1 << 7);
    pub const FOREDIT: Self = Self(1 << 8);
    pub const SELEDIT: Self = Self(1 << 9);
    pub const ANIMDATA: Self = Self(1 << 10);
    pub const NODUPLIS: Self = Self(1 << 11);
    pub const FCURVESONLY: Self = Self(1 << 12);
    pub const TMP_PEEK: Self = Self(1 << 30);
    pub const TMP_IGNORE_ONLYSEL: Self = Self(1u32 << 31);
    pub const NONE: Self = Self(0);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
    pub fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl std::ops::BitOr for AnimFilterFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
impl std::ops::BitOrAssign for AnimFilterFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Dope-sheet filter flags (`eDopeSheet_FilterFlag`, subset used).
pub mod ads_filter {
    pub const ONLYSEL: u32 = 1 << 0;
    pub const INCL_HIDDEN: u32 = 1 << 1;
    pub const ONLYDRIVERS: u32 = 1 << 2;
    pub const ONLYNLA: u32 = 1 << 3;
    pub const NLA_NOACT: u32 = 1 << 4;
    pub const SELEDIT: u32 = 1 << 5;
    pub const SUMMARY: u32 = 1 << 6;
    pub const ONLY_ERRORS: u32 = 1 << 7;
    pub const NOARM: u32 = 1 << 8;
    pub const NOCAM: u32 = 1 << 9;
    pub const NOCUR: u32 = 1 << 10;
    pub const NOLAM: u32 = 1 << 11;
    pub const NOLAT: u32 = 1 << 12;
    pub const NOMBA: u32 = 1 << 13;
    pub const NOMESH: u32 = 1 << 14;
    pub const NONTREE: u32 = 1 << 15;
    pub const NOTEX: u32 = 1 << 16;
    pub const NOMAT: u32 = 1 << 17;
    pub const NOWOR: u32 = 1 << 18;
    pub const NOSCE: u32 = 1 << 19;
    pub const NOOBJ: u32 = 1 << 20;
    pub const NOSHAPEKEYS: u32 = 1 << 21;
    pub const NOGPENCIL: u32 = 1 << 22;
}

pub mod ads_filter2 {
    pub const DRIVER_FALLBACK_AS_ERROR: u32 = 1 << 0;
    pub const NOHAIR: u32 = 1 << 1;
    pub const NOLIGHTPROBE: u32 = 1 << 2;
    pub const NOPOINTCLOUD: u32 = 1 << 3;
    pub const NOVOLUME: u32 = 1 << 4;
}

pub mod ads_flag {
    pub const FUZZY_NAMES: u32 = 1 << 0;
    pub const INVERT_FILTER: u32 = 1 << 1;
    pub const SUMMARY_COLLAPSED: u32 = 1 << 2;
}

/// `eAnimCont_Types`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimContType {
    None,
    Action,
    ShapeKey,
    Gpencil,
    Mask,
    CacheFile,
    Dopesheet,
    FCurves,
    Drivers,
    Nla,
    Timeline,
    Channel,
}

/// `ANIM_animdata_can_have_greasepencil`.
pub fn animdata_can_have_greasepencil(kind: AnimContType) -> bool {
    matches!(
        kind,
        AnimContType::Dopesheet
            | AnimContType::Timeline
            | AnimContType::Gpencil
            | AnimContType::FCurves
    )
}

/* ------------------------------------------------------------------ */
/* Stand-in animation data.                                            */

pub mod fcurve_flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const ACTIVE: u32 = 1 << 1;
    pub const VISIBLE: u32 = 1 << 2;
    pub const PROTECTED: u32 = 1 << 3;
    pub const MUTED: u32 = 1 << 4;
}

#[derive(Clone, Debug, Default)]
pub struct DriverData {
    pub invalid: bool,
    pub targets_invalid: bool,
    pub fallback_used: bool,
}

#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub id: u32,
    pub rna_path: String,
    pub array_index: i32,
    pub flag: u32,
    pub group: Option<String>,
    pub group_flag: u32,
    pub driver: Option<DriverData>,
    /// RNA path resolves against the owner.
    pub path_resolves: bool,
    pub name: String,
}

impl FCurve {
    pub fn new(id: u32, rna_path: &str) -> Self {
        Self {
            id,
            rna_path: rna_path.into(),
            flag: fcurve_flag::VISIBLE,
            path_resolves: true,
            name: rna_path.into(),
            ..Default::default()
        }
    }
    pub fn selected(&self) -> bool {
        self.flag & fcurve_flag::SELECTED != 0
    }
    pub fn editable(&self) -> bool {
        self.flag & fcurve_flag::PROTECTED == 0
    }
}

pub mod agrp_flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const ACTIVE: u32 = 1 << 1;
    pub const NOTVISIBLE: u32 = 1 << 2;
    pub const PROTECTED: u32 = 1 << 3;
    pub const EXPANDED: u32 = 1 << 4;
    pub const CURVES_ALWAYS_VISIBLE: u32 = 1 << 5;
}

#[derive(Clone, Debug, Default)]
pub struct ActionGroup {
    pub name: String,
    pub flag: u32,
    pub fcurves: Vec<FCurve>,
}

#[derive(Clone, Debug, Default)]
pub struct ActionSlot {
    pub handle: i32,
    pub identifier: String,
    pub flag: u32,
    pub expanded: bool,
    pub groups: Vec<ActionGroup>,
    pub ungrouped: Vec<FCurve>,
}

#[derive(Clone, Debug, Default)]
pub struct Action {
    pub id: u32,
    pub name: String,
    pub slots: Vec<ActionSlot>,
    pub markers: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct NlaStrip {
    pub name: String,
    pub action: Option<Action>,
    pub slot_handle: i32,
}

#[derive(Clone, Debug, Default)]
pub struct NlaTrack {
    pub name: String,
    pub flag: u32,
    pub strips: Vec<NlaStrip>,
}

pub mod nla_flag {
    pub const TRACK_SELECTED: u32 = 1 << 0;
    pub const TRACK_ACTIVE: u32 = 1 << 1;
    pub const TRACK_EXPANDED: u32 = 1 << 2;
}

/// `AnimData` stand-in.
#[derive(Clone, Debug, Default)]
pub struct AnimData {
    pub action: Option<Action>,
    pub slot_handle: i32,
    pub drivers: Vec<FCurve>,
    pub nla_tracks: Vec<NlaTrack>,
    pub flag: u32,
    pub ui_selected: bool,
    pub expanded: bool,
}

impl AnimData {
    pub fn has_action(&self) -> bool {
        self.action.is_some()
    }
    pub fn has_drivers(&self) -> bool {
        !self.drivers.is_empty()
    }
    pub fn has_nla(&self) -> bool {
        !self.nla_tracks.is_empty()
    }
}

/// Generic animated ID node for the dope-sheet traversal. `children`
/// unifies object data / materials / textures / node trees /
/// modifiers / particles / worlds / movie clips sub-traversals.
#[derive(Clone, Debug, Default)]
pub struct IdNode {
    pub id: u32,
    pub id_type: &'static str,
    pub name: String,
    pub adt: Option<AnimData>,
    pub selected: bool,
    pub visible: bool,
    pub expanded: bool,
    pub children: Vec<IdNode>,
    /// Pose bone states by name: (visible, selected).
    pub bones: Vec<(String, bool, bool)>,
    pub shape_keys: Vec<ShapeKeyBlock>,
    pub gp_layers: Vec<GpLayer>,
    pub mask_layers: Vec<MaskLayer>,
}

#[derive(Clone, Debug, Default)]
pub struct ShapeKeyBlock {
    pub name: String,
    pub flag: u32,
    pub is_reference: bool,
}

#[derive(Clone, Debug)]
pub enum GpLayer {
    Layer { name: String, selected: bool, expanded: bool },
    Group { name: String, expanded: bool, children: Vec<GpLayer> },
}

#[derive(Clone, Debug, Default)]
pub struct MaskLayer {
    pub name: String,
    pub selected: bool,
    pub expanded: bool,
}

/* ------------------------------------------------------------------ */
/* bAnimListElem.                                                      */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimListElemType {
    None,
    Summary,
    Scene,
    Object,
    AnimData,
    Action,
    ActionSlot,
    Group,
    FCurve,
    NlaTrack,
    NlaStrip,
    ShapeKey,
    GpLayer,
    MaskLayer,
    DsCacheFile,
    DsMaterial,
    DsTexture,
    DsNodeTree,
    DsWorld,
    DsMovieClip,
    DsObjectData,
}

/// One filtered channel entry.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimListElem {
    pub elem_type: AnimListElemType,
    /// Identity of the underlying data (for duplicate removal).
    pub data_id: u32,
    pub owner_id: u32,
    pub fcurve_owner_id: u32,
    pub slot_handle: i32,
    pub flag: u32,
    pub name: String,
    pub indent: i32,
}

impl AnimListElem {
    fn new(elem_type: AnimListElemType, data_id: u32, owner_id: u32, name: &str) -> Self {
        Self {
            elem_type,
            data_id,
            owner_id,
            fcurve_owner_id: owner_id,
            slot_handle: 0,
            flag: 0,
            name: name.into(),
            indent: 0,
        }
    }
}

/* ------------------------------------------------------------------ */
/* Context.                                                            */

#[derive(Clone, Debug, Default)]
pub struct DopeSheet {
    pub filterflag: u32,
    pub filterflag2: u32,
    pub flag: u32,
    pub searchstr: String,
    pub source_id: u32,
}

/// Animation context (`bAnimContext` stand-in).
#[derive(Clone, Debug, Default)]
pub struct AnimContext {
    pub scene_id: u32,
    pub scene_keys_no_selonly: bool,
    pub active_object: Option<IdNode>,
    pub space_type: String,
    pub dopesheet_mode: String,
    pub grapheditor_mode: String,
    pub ads: DopeSheet,
    pub filters_flag: u32,
    pub filters_flag2: u32,
    pub datatype: AnimContType,
    pub has_data: bool,
    pub markers: Vec<String>,
    pub active_action: Option<Action>,
    pub active_action_user_id: u32,
    pub user_anim_only_show_selected_curve_keys: bool,
    pub actions: Vec<&'static str>,
}

impl Default for AnimContType {
    fn default() -> Self {
        AnimContType::None
    }
}

/// Space stand-in for context resolution.
#[derive(Clone, Debug, Default)]
pub struct SpaceInfo {
    pub space_type: String,
    pub mode: String,
    pub ads: DopeSheet,
    pub pose_markers_show: bool,
    pub has_ads: bool,
}

/// `ANIM_active_action_from_area`: only action/shape-key modes of
/// the action editor have an active action (from the active object,
/// or its shape keys).
pub fn active_action_from_area(
    space: Option<&SpaceInfo>,
    active_object: Option<&IdNode>,
) -> Option<(Action, u32)> {
    let space = space?;
    if space.space_type != "SPACE_ACTION" {
        return None;
    }
    let object = active_object?;
    match space.mode.as_str() {
        "SACTCONT_ACTION" => {
            let adt = object.adt.as_ref()?;
            adt.action.clone().map(|a| (a, object.id))
        }
        "SACTCONT_SHAPEKEY" => {
            // Shape-key action lives on the Key ID; modelled as the
            // object's action with the key as user when present.
            if object.shape_keys.is_empty() {
                return None;
            }
            let adt = object.adt.as_ref()?;
            adt.action.clone().map(|a| (a, object.id))
        }
        _ => None,
    }
}

/// `ANIM_marker_list_from_context`: scene markers, or action pose
/// markers in the action editor when shown.
pub fn marker_list_from_context(
    scene_markers: &[String],
    space: Option<&SpaceInfo>,
    active_action: Option<&Action>,
) -> Vec<String> {
    if let (Some(space), Some(action)) = (space, active_action) {
        if space.space_type == "SPACE_ACTION" && space.pose_markers_show {
            return action.markers.clone();
        }
    }
    scene_markers.to_vec()
}

fn actedit_get_context(ac: &mut AnimContext, space: &SpaceInfo) -> bool {
    ac.ads = space.ads.clone();
    ac.dopesheet_mode = space.mode.clone();
    ac.filters_flag = ac.ads.filterflag;
    ac.filters_flag2 = ac.ads.filterflag2;
    ac.filters_flag &= !(ads_filter::ONLYDRIVERS | ads_filter::SELEDIT);
    if let Some((action, user)) = active_action_from_area(Some(space), ac.active_object.as_ref())
    {
        ac.active_action = Some(action);
        ac.active_action_user_id = user;
    }
    let pose_markers = space.pose_markers_show;
    match space.mode.as_str() {
        "SACTCONT_ACTION" => {
            ac.datatype = AnimContType::Action;
            ac.has_data = ac.active_action.is_some();
            if pose_markers {
                if let Some(action) = &ac.active_action {
                    ac.markers = action.markers.clone();
                }
            }
            true
        }
        "SACTCONT_SHAPEKEY" => {
            ac.datatype = AnimContType::ShapeKey;
            ac.has_data = ac
                .active_object
                .as_ref()
                .map(|o| !o.shape_keys.is_empty())
                .unwrap_or(false);
            if pose_markers {
                if let Some(action) = &ac.active_action {
                    ac.markers = action.markers.clone();
                }
            }
            true
        }
        "SACTCONT_GPENCIL" => {
            ac.ads.source_id = ac.scene_id;
            ac.datatype = AnimContType::Gpencil;
            ac.has_data = true;
            true
        }
        "SACTCONT_CACHEFILE" => {
            ac.ads.source_id = ac.scene_id;
            ac.datatype = AnimContType::CacheFile;
            ac.has_data = true;
            true
        }
        "SACTCONT_MASK" => {
            ac.ads.source_id = ac.scene_id;
            ac.datatype = AnimContType::Mask;
            ac.has_data = true;
            true
        }
        "SACTCONT_DOPESHEET" => {
            ac.ads.source_id = ac.scene_id;
            ac.datatype = AnimContType::Dopesheet;
            ac.has_data = true;
            true
        }
        "SACTCONT_TIMELINE" => {
            ac.ads.source_id = ac.scene_id;
            ac.datatype = AnimContType::Timeline;
            ac.has_data = true;
            let only_selected = if ac.scene_keys_no_selonly {
                0
            } else {
                ads_filter::ONLYSEL
            };
            let only_errors = ac.ads.filterflag & ads_filter::ONLY_ERRORS;
            ac.filters_flag = only_selected | only_errors;
            ac.filters_flag2 = 0;
            true
        }
        _ => {
            ac.datatype = AnimContType::None;
            ac.has_data = false;
            false
        }
    }
}

fn graphedit_get_context(ac: &mut AnimContext, space: &SpaceInfo) -> bool {
    if !space.has_ads {
        return false;
    }
    ac.ads = space.ads.clone();
    ac.ads.source_id = ac.scene_id;
    ac.grapheditor_mode = space.mode.clone();
    ac.filters_flag = ac.ads.filterflag;
    ac.filters_flag2 = ac.ads.filterflag2;
    if ac.user_anim_only_show_selected_curve_keys {
        ac.filters_flag |= ads_filter::SELEDIT;
    } else {
        ac.filters_flag &= !ads_filter::SELEDIT;
    }
    match space.mode.as_str() {
        "SIPO_MODE_ANIMATION" => {
            ac.filters_flag &= !ads_filter::ONLYDRIVERS;
            ac.datatype = AnimContType::FCurves;
            ac.has_data = true;
            true
        }
        "SIPO_MODE_DRIVERS" => {
            ac.filters_flag |= ads_filter::ONLYDRIVERS;
            ac.datatype = AnimContType::Drivers;
            ac.has_data = true;
            true
        }
        _ => {
            ac.datatype = AnimContType::None;
            ac.has_data = false;
            false
        }
    }
}

fn nlaedit_get_context(ac: &mut AnimContext, space: &SpaceInfo) -> bool {
    if !space.has_ads {
        return false;
    }
    ac.ads = space.ads.clone();
    ac.ads.source_id = ac.scene_id;
    ac.filters_flag = ac.ads.filterflag | ads_filter::ONLYNLA;
    ac.filters_flag2 = ac.ads.filterflag2;
    ac.datatype = AnimContType::Nla;
    ac.has_data = true;
    true
}

/// `ANIM_animdata_context_getdata`.
pub fn animdata_context_getdata(ac: &mut AnimContext, space: Option<&SpaceInfo>) -> bool {
    let Some(space) = space else { return false };
    ac.space_type = space.space_type.clone();
    let ok = match space.space_type.as_str() {
        "SPACE_ACTION" => actedit_get_context(ac, space),
        "SPACE_GRAPH" => graphedit_get_context(ac, space),
        "SPACE_NLA" => nlaedit_get_context(ac, space),
        _ => false,
    };
    ok && ac.has_data
}

/// `ANIM_animdata_get_context` (scene/view-layer sync recorded).
pub fn animdata_get_context(
    ac: &mut AnimContext,
    scene_id: u32,
    scene_markers: &[String],
    space: Option<&SpaceInfo>,
) -> bool {
    ac.scene_id = scene_id;
    ac.markers = scene_markers.to_vec();
    ac.actions.push("BKE_view_layer_synced_ensure");
    animdata_context_getdata(ac, space)
}

/* ------------------------------------------------------------------ */
/* Name / error / selection filtering of F-Curves.                     */

/// `name_matches_dopesheet_filter`: fuzzy mode splits the search
/// string into words and matches any word case-insensitively;
/// otherwise a single case-insensitive substring. Invert flips.
pub fn name_matches_dopesheet_filter(ads: &DopeSheet, name: &str) -> bool {
    let invert = ads.flag & ads_flag::INVERT_FILTER != 0;
    if ads.searchstr.is_empty() {
        return !invert;
    }
    let name_lower = name.to_lowercase();
    let found = if ads.flag & ads_flag::FUZZY_NAMES != 0 {
        ads.searchstr
            .split_whitespace()
            .any(|word| name_lower.contains(&word.to_lowercase()))
    } else {
        name_lower.contains(&ads.searchstr.to_lowercase())
    };
    found != invert
}

/// `skip_fcurve_with_name`.
pub fn skip_fcurve_with_name(ac: &AnimContext, fcu: &FCurve) -> bool {
    if ac.ads.searchstr.is_empty() {
        return false;
    }
    !name_matches_dopesheet_filter(&ac.ads, &fcu.name)
}

pub fn ale_name_matches_dopesheet_filter(ads: &DopeSheet, ale: &AnimListElem) -> bool {
    if ads.searchstr.is_empty() {
        return true;
    }
    name_matches_dopesheet_filter(ads, &ale.name)
}

/// `fcurve_has_errors`: invalid driver/targets, fallback-as-error,
/// or an RNA path that no longer resolves.
pub fn fcurve_has_errors(ac: &AnimContext, fcu: &FCurve) -> bool {
    if let Some(driver) = &fcu.driver {
        if driver.invalid || driver.targets_invalid {
            return true;
        }
        if driver.fallback_used
            && ac.filters_flag2 & ads_filter2::DRIVER_FALLBACK_AS_ERROR != 0
        {
            return true;
        }
    }
    !fcu.path_resolves
}

/// `skip_fcurve_selected_data`: hidden/unselected pose bones,
/// sequencer strips and nodes referenced by the F-Curve path.
/// Returns true when the curve must be skipped.
pub fn skip_fcurve_selected_data(
    ac: &AnimContext,
    owner: &IdNode,
    fcu: &FCurve,
    filter_mode: AnimFilterFlags,
) -> bool {
    if fcu.group_flag & agrp_flag::CURVES_ALWAYS_VISIBLE != 0 {
        return false;
    }
    let skip_hidden = filter_mode.contains(AnimFilterFlags::DATA_VISIBLE)
        && ac.filters_flag & ads_filter::INCL_HIDDEN == 0;
    if let Some(bone_name) = quoted_after(&fcu.rna_path, "pose.bones[\"") {
        if let Some((_, visible, selected)) =
            owner.bones.iter().find(|(n, _, _)| *n == bone_name)
        {
            if skip_hidden && !visible {
                return true;
            }
            if ac.filters_flag & ads_filter::ONLYSEL != 0
                && !filter_mode.contains(AnimFilterFlags::TMP_IGNORE_ONLYSEL)
                && !selected
            {
                return true;
            }
        }
    }
    false
}

fn quoted_after(path: &str, prefix: &str) -> Option<String> {
    let start = path.find(prefix)? + prefix.len();
    let end = path[start..].find('"')? + start;
    Some(path[start..end].to_string())
}

/// Core F-Curve acceptance predicate shared by the span walkers:
/// active/visible/selected/editable/name/error rules.
pub fn fcurve_accepted(
    ac: &AnimContext,
    owner: &IdNode,
    fcu: &FCurve,
    filter_mode: AnimFilterFlags,
) -> bool {
    if filter_mode.contains(AnimFilterFlags::ACTIVE)
        && fcu.flag & fcurve_flag::ACTIVE == 0
    {
        return false;
    }
    if filter_mode.contains(AnimFilterFlags::CURVE_VISIBLE)
        && fcu.flag & fcurve_flag::VISIBLE == 0
        && fcu.group_flag & agrp_flag::CURVES_ALWAYS_VISIBLE == 0
    {
        return false;
    }
    if filter_mode.intersects(AnimFilterFlags::SEL | AnimFilterFlags::UNSEL) {
        let want_sel = filter_mode.contains(AnimFilterFlags::SEL);
        let want_unsel = filter_mode.contains(AnimFilterFlags::UNSEL);
        if fcu.selected() && !want_sel {
            return false;
        }
        if !fcu.selected() && !want_unsel {
            return false;
        }
    }
    if filter_mode.contains(AnimFilterFlags::FOREDIT) && !fcu.editable() {
        return false;
    }
    if skip_fcurve_selected_data(ac, owner, fcu, filter_mode) {
        return false;
    }
    if skip_fcurve_with_name(ac, fcu) {
        return false;
    }
    if ac.filters_flag & ads_filter::ONLY_ERRORS != 0 && !fcurve_has_errors(ac, fcu) {
        return false;
    }
    true
}

/// Whether span (group/slot) selection matters for this filter mode.
pub fn fcurve_span_selection_matters(filter_mode: AnimFilterFlags) -> bool {
    filter_mode.intersects(AnimFilterFlags::SEL | AnimFilterFlags::UNSEL)
}
pub fn fcurve_span_must_be_selected(filter_mode: AnimFilterFlags) -> bool {
    filter_mode.contains(AnimFilterFlags::SEL)
        && !filter_mode.contains(AnimFilterFlags::UNSEL)
}

/// Filter a span of F-Curves into the list. Returns items added.
/// With `LIST_CHANNELS`, a group header precedes its curves when
/// the group is expanded or listing is not visibility-limited.
pub fn animfilter_fcurves(
    ac: &AnimContext,
    owner: &IdNode,
    fcurves: &[FCurve],
    slot_handle: i32,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    for fcu in fcurves {
        if !fcurve_accepted(ac, owner, fcu, filter_mode) {
            continue;
        }
        let mut ale = AnimListElem::new(AnimListElemType::FCurve, fcu.id, owner.id, &fcu.name);
        ale.slot_handle = slot_handle;
        ale.flag = fcu.flag;
        out.push(ale);
        items += 1;
    }
    items
}

/// `animfilter_act_group`.
pub fn animfilter_act_group(
    ac: &AnimContext,
    owner: &IdNode,
    group: &ActionGroup,
    slot_handle: i32,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    if filter_mode.contains(AnimFilterFlags::FOREDIT)
        && group.flag & agrp_flag::PROTECTED != 0
    {
        return 0;
    }
    if filter_mode.contains(AnimFilterFlags::CURVE_VISIBLE)
        && group.flag & agrp_flag::NOTVISIBLE != 0
    {
        return 0;
    }
    let mut items = 0;
    let list_group = filter_mode.contains(AnimFilterFlags::LIST_CHANNELS)
        && !filter_mode.contains(AnimFilterFlags::FCURVESONLY);
    let expanded = group.flag & agrp_flag::EXPANDED != 0;
    if list_group {
        let mut ale = AnimListElem::new(
            AnimListElemType::Group,
            hash_name(&group.name),
            owner.id,
            &group.name,
        );
        ale.slot_handle = slot_handle;
        ale.flag = group.flag;
        out.push(ale);
        items += 1;
    }
    if expanded || !filter_mode.contains(AnimFilterFlags::LIST_VISIBLE) {
        items += animfilter_fcurves(ac, owner, &group.fcurves, slot_handle, filter_mode, out);
    }
    items
}

fn hash_name(name: &str) -> u32 {
    let mut hash: u32 = 2166136261;
    for byte in name.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash
}

/// `ANIM_animfilter_action_slot`.
pub fn animfilter_action_slot(
    ac: &AnimContext,
    owner: &IdNode,
    action: &Action,
    slot: &ActionSlot,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    let list_slot = filter_mode.contains(AnimFilterFlags::LIST_CHANNELS)
        && !filter_mode.contains(AnimFilterFlags::FCURVESONLY);
    if list_slot {
        let mut ale = AnimListElem::new(
            AnimListElemType::ActionSlot,
            hash_name(&slot.identifier),
            owner.id,
            &slot.identifier,
        );
        ale.fcurve_owner_id = action.id;
        ale.slot_handle = slot.handle;
        ale.flag = slot.flag;
        out.push(ale);
        items += 1;
    }
    if slot.expanded || !filter_mode.contains(AnimFilterFlags::LIST_VISIBLE) {
        for group in &slot.groups {
            items += animfilter_act_group(ac, owner, group, slot.handle, filter_mode, out);
        }
        items += animfilter_fcurves(ac, owner, &slot.ungrouped, slot.handle, filter_mode, out);
    }
    items
}

/// `animfilter_action`: the slot assigned to the owner, or all
/// slots when no specific handle is given.
pub fn animfilter_action(
    ac: &AnimContext,
    owner: &IdNode,
    action: &Action,
    slot_handle: i32,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    for slot in &action.slots {
        if slot_handle != 0 && slot.handle != slot_handle {
            continue;
        }
        items += animfilter_action_slot(ac, owner, action, slot, filter_mode, out);
    }
    items
}

/// `animfilter_nla` + controls: tracks (selected/active/expanded
/// rules) and their strips' actions.
pub fn animfilter_nla(
    ac: &AnimContext,
    owner: &IdNode,
    adt: &AnimData,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    for track in &adt.nla_tracks {
        if filter_mode.contains(AnimFilterFlags::ACTIVE)
            && track.flag & nla_flag::TRACK_ACTIVE == 0
        {
            continue;
        }
        if filter_mode.contains(AnimFilterFlags::LIST_CHANNELS)
            && !filter_mode.contains(AnimFilterFlags::FCURVESONLY)
        {
            let mut ale = AnimListElem::new(
                AnimListElemType::NlaTrack,
                hash_name(&track.name),
                owner.id,
                &track.name,
            );
            ale.flag = track.flag;
            out.push(ale);
            items += 1;
        }
        let expanded = track.flag & nla_flag::TRACK_EXPANDED != 0;
        if expanded || !filter_mode.contains(AnimFilterFlags::LIST_VISIBLE) {
            for strip in &track.strips {
                if filter_mode.contains(AnimFilterFlags::LIST_CHANNELS)
                    && !filter_mode.contains(AnimFilterFlags::FCURVESONLY)
                {
                    out.push(AnimListElem::new(
                        AnimListElemType::NlaStrip,
                        hash_name(&strip.name),
                        owner.id,
                        &strip.name,
                    ));
                    items += 1;
                }
                if let Some(action) = &strip.action {
                    items += animfilter_action(
                        ac, owner, action, strip.slot_handle, filter_mode, out,
                    );
                }
            }
        }
    }
    items
}

/// `animfilter_block_data`: everything in one AnimData block,
/// honouring only-drivers / only-NLA / NLA-no-action filters.
pub fn animfilter_block_data(
    ac: &AnimContext,
    owner: &IdNode,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let Some(adt) = &owner.adt else { return 0 };
    let mut items = 0;
    if filter_mode.contains(AnimFilterFlags::ANIMDATA) {
        out.push(AnimListElem::new(
            AnimListElemType::AnimData,
            owner.id,
            owner.id,
            &owner.name,
        ));
        return 1;
    }
    let only_drivers = ac.filters_flag & ads_filter::ONLYDRIVERS != 0;
    let only_nla = ac.filters_flag & ads_filter::ONLYNLA != 0;
    if only_drivers {
        if adt.has_drivers() {
            items += animfilter_fcurves(ac, owner, &adt.drivers, 0, filter_mode, out);
        }
        return items;
    }
    if only_nla {
        if adt.has_nla() {
            items += animfilter_nla(ac, owner, adt, filter_mode, out);
        }
        return items;
    }
    if adt.has_action()
        && !(ac.filters_flag & ads_filter::NLA_NOACT != 0 && adt.has_nla())
    {
        if let Some(action) = &adt.action {
            items += animfilter_action(ac, owner, action, adt.slot_handle, filter_mode, out);
        }
    }
    if adt.has_drivers() {
        items += animfilter_fcurves(ac, owner, &adt.drivers, 0, filter_mode, out);
    }
    if adt.has_nla() {
        items += animfilter_nla(ac, owner, adt, filter_mode, out);
    }
    items
}

/* Shape keys, grease pencil, mask, cache files. */

pub fn animdata_filter_shapekey(
    ac: &AnimContext,
    owner: &IdNode,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    if filter_mode.contains(AnimFilterFlags::LIST_CHANNELS)
        && !filter_mode.contains(AnimFilterFlags::FCURVESONLY)
    {
        for block in &owner.shape_keys {
            if block.is_reference {
                continue;
            }
            if filter_mode.contains(AnimFilterFlags::FOREDIT) && block.flag & 1 != 0 {
                continue; // locked
            }
            let mut ale = AnimListElem::new(
                AnimListElemType::ShapeKey,
                hash_name(&block.name),
                owner.id,
                &block.name,
            );
            ale.flag = block.flag;
            out.push(ale);
            items += 1;
        }
    }
    items += animfilter_block_data(ac, owner, filter_mode, out);
    items
}

fn filter_gp_layers(
    owner_id: u32,
    layers: &[GpLayer],
    filter_mode: AnimFilterFlags,
    indent: i32,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    for layer in layers {
        match layer {
            GpLayer::Layer { name, selected, .. } => {
                if filter_mode.contains(AnimFilterFlags::SEL) && !selected {
                    continue;
                }
                let mut ale = AnimListElem::new(
                    AnimListElemType::GpLayer,
                    hash_name(name),
                    owner_id,
                    name,
                );
                ale.indent = indent;
                out.push(ale);
                items += 1;
            }
            GpLayer::Group { name, expanded, children } => {
                if filter_mode.contains(AnimFilterFlags::LIST_CHANNELS) {
                    let mut ale = AnimListElem::new(
                        AnimListElemType::GpLayer,
                        hash_name(name),
                        owner_id,
                        name,
                    );
                    ale.indent = indent;
                    out.push(ale);
                    items += 1;
                }
                if *expanded || !filter_mode.contains(AnimFilterFlags::LIST_VISIBLE) {
                    items += filter_gp_layers(owner_id, children, filter_mode, indent + 1, out);
                }
            }
        }
    }
    items
}

pub fn animdata_filter_grease_pencil(
    ac: &AnimContext,
    owner: &IdNode,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = filter_gp_layers(owner.id, &owner.gp_layers, filter_mode, 0, out);
    items += animfilter_block_data(ac, owner, filter_mode, out);
    items
}

pub fn animdata_filter_mask(
    ac: &AnimContext,
    owner: &IdNode,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    for layer in &owner.mask_layers {
        if filter_mode.contains(AnimFilterFlags::SEL) && !layer.selected {
            continue;
        }
        out.push(AnimListElem::new(
            AnimListElemType::MaskLayer,
            hash_name(&layer.name),
            owner.id,
            &layer.name,
        ));
        items += 1;
    }
    items += animfilter_block_data(ac, owner, filter_mode, out);
    items
}

pub fn animdata_filter_ds_cachefile(
    ac: &AnimContext,
    cache_file: &IdNode,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    if filter_mode.contains(AnimFilterFlags::LIST_CHANNELS) {
        out.push(AnimListElem::new(
            AnimListElemType::DsCacheFile,
            cache_file.id,
            cache_file.id,
            &cache_file.name,
        ));
        items += 1;
    }
    items += animfilter_block_data(ac, cache_file, filter_mode, out);
    items
}

/* Dope-sheet traversal. */

/// ID-type exclusion from dope-sheet flags.
pub fn id_type_excluded(ac: &AnimContext, id_type: &str) -> bool {
    let flag = ac.filters_flag;
    match id_type {
        "AR" => flag & ads_filter::NOARM != 0,
        "CA" => flag & ads_filter::NOCAM != 0,
        "CV" | "CU" => flag & ads_filter::NOCUR != 0,
        "LA" => flag & ads_filter::NOLAM != 0,
        "LT" => flag & ads_filter::NOLAT != 0,
        "MB" => flag & ads_filter::NOMBA != 0,
        "ME" => flag & ads_filter::NOMESH != 0,
        "NT" => flag & ads_filter::NONTREE != 0,
        "TE" => flag & ads_filter::NOTEX != 0,
        "MA" => flag & ads_filter::NOMAT != 0,
        "WO" => flag & ads_filter::NOWOR != 0,
        "SCE" => flag & ads_filter::NOSCE != 0,
        "OB" => flag & ads_filter::NOOBJ != 0,
        "KE" => flag & ads_filter::NOSHAPEKEYS != 0,
        "GP" => flag & ads_filter::NOGPENCIL != 0,
        _ => false,
    }
}

fn elem_type_for_id(id_type: &str) -> AnimListElemType {
    match id_type {
        "OB" => AnimListElemType::Object,
        "SCE" => AnimListElemType::Scene,
        "MA" => AnimListElemType::DsMaterial,
        "TE" => AnimListElemType::DsTexture,
        "NT" => AnimListElemType::DsNodeTree,
        "WO" => AnimListElemType::DsWorld,
        "MC" => AnimListElemType::DsMovieClip,
        "CF" => AnimListElemType::DsCacheFile,
        _ => AnimListElemType::DsObjectData,
    }
}

/// `animdata_filter_base_is_ok`: selection/visibility gate for
/// dope-sheet bases.
pub fn animdata_filter_base_is_ok(
    ac: &AnimContext,
    object: &IdNode,
    filter_mode: AnimFilterFlags,
) -> bool {
    if ac.filters_flag & ads_filter::ONLYSEL != 0
        && !filter_mode.contains(AnimFilterFlags::TMP_IGNORE_ONLYSEL)
        && !object.selected
    {
        return false;
    }
    if filter_mode.contains(AnimFilterFlags::DATA_VISIBLE)
        && ac.filters_flag & ads_filter::INCL_HIDDEN == 0
        && !object.visible
    {
        return false;
    }
    true
}

/// Recursive dope-sheet node walk (object data, materials, textures,
/// node trees, modifiers, particles, worlds, clips unified).
pub fn animdata_filter_ds_node(
    ac: &AnimContext,
    node: &IdNode,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    if id_type_excluded(ac, node.id_type) {
        return 0;
    }
    let mut items = 0;
    let list_channels = filter_mode.contains(AnimFilterFlags::LIST_CHANNELS)
        && !filter_mode.contains(AnimFilterFlags::FCURVESONLY);
    if list_channels && node.adt.is_some() {
        out.push(AnimListElem::new(
            elem_type_for_id(node.id_type),
            node.id,
            node.id,
            &node.name,
        ));
        items += 1;
    }
    let expanded = node.expanded || !filter_mode.contains(AnimFilterFlags::LIST_VISIBLE);
    if expanded {
        items += animfilter_block_data(ac, node, filter_mode, out);
        if node.id_type == "GP" {
            items += filter_gp_layers(node.id, &node.gp_layers, filter_mode, 0, out);
        }
        for child in &node.children {
            items += animdata_filter_ds_node(ac, child, filter_mode, out);
        }
    }
    items
}

/// `animdata_filter_dopesheet_ob`.
pub fn animdata_filter_dopesheet_ob(
    ac: &AnimContext,
    object: &IdNode,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    if !animdata_filter_base_is_ok(ac, object, filter_mode) {
        return 0;
    }
    animdata_filter_ds_node(ac, object, filter_mode, out)
}

/// Bases sorted for the dope sheet (selected first, then name):
/// `ds_base_sorting_cmp` / `animdata_filter_ds_sorted_bases`.
pub fn animdata_filter_ds_sorted_bases<'a>(objects: &[&'a IdNode]) -> Vec<&'a IdNode> {
    let mut sorted: Vec<&IdNode> = objects.to_vec();
    sorted.sort_by(|a, b| {
        b.selected.cmp(&a.selected).then_with(|| a.name.cmp(&b.name))
    });
    sorted
}

/// Scene + objects + globals for the dope sheet.
#[derive(Clone, Debug, Default)]
pub struct DopesheetData {
    pub scene: Option<IdNode>,
    pub objects: Vec<IdNode>,
    pub globals: Vec<IdNode>,
}

pub fn animdata_filter_dopesheet(
    ac: &AnimContext,
    data: &DopesheetData,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    let mut items = 0;
    if let Some(scene) = &data.scene {
        items += animdata_filter_ds_node(ac, scene, filter_mode, out);
    }
    let object_refs: Vec<&IdNode> = data.objects.iter().collect();
    for object in animdata_filter_ds_sorted_bases(&object_refs) {
        items += animdata_filter_dopesheet_ob(ac, object, filter_mode, out);
    }
    for global in &data.globals {
        items += animdata_filter_ds_node(ac, global, filter_mode, out);
    }
    items
}

/// Summary channel handling. Returns false when the summary is
/// collapsed and nothing below it should be listed.
pub fn animdata_filter_dopesheet_summary(
    ac: &AnimContext,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
    items: &mut usize,
) -> bool {
    if ac.space_type != "SPACE_ACTION" {
        return true;
    }
    if !filter_mode.contains(AnimFilterFlags::LIST_CHANNELS) {
        return true;
    }
    let is_timeline = ac.dopesheet_mode == "SACTCONT_TIMELINE";
    if is_timeline || ac.filters_flag & ads_filter::SUMMARY != 0 {
        out.push(AnimListElem::new(AnimListElemType::Summary, 0, 0, "Summary"));
        *items += 1;
        if ac.ads.flag & ads_flag::SUMMARY_COLLAPSED != 0 {
            return false;
        }
    }
    true
}

/// `animdata_filter_animchan`: expand one channel.
pub fn animdata_filter_animchan(
    ac: &AnimContext,
    channel: &AnimListElem,
    data: &DopesheetData,
    filter_mode: AnimFilterFlags,
    out: &mut Vec<AnimListElem>,
) -> usize {
    match channel.elem_type {
        AnimListElemType::None => 0,
        AnimListElemType::Summary => animdata_filter_dopesheet(ac, data, filter_mode, out),
        AnimListElemType::Scene => match &data.scene {
            Some(scene) => animdata_filter_ds_node(ac, scene, filter_mode, out),
            None => 0,
        },
        AnimListElemType::Object => data
            .objects
            .iter()
            .find(|o| o.id == channel.data_id)
            .map(|o| animdata_filter_dopesheet_ob(ac, o, filter_mode, out))
            .unwrap_or(0),
        AnimListElemType::DsCacheFile => data
            .globals
            .iter()
            .find(|g| g.id == channel.data_id)
            .map(|g| animdata_filter_ds_cachefile(ac, g, filter_mode, out))
            .unwrap_or(0),
        AnimListElemType::AnimData => data
            .objects
            .iter()
            .chain(data.globals.iter())
            .find(|o| o.id == channel.owner_id)
            .map(|o| animfilter_block_data(ac, o, filter_mode, out))
            .unwrap_or(0),
        _ => 0,
    }
}

pub fn animdata_filter_remove_invalid(anim_data: &mut Vec<AnimListElem>) -> usize {
    anim_data.retain(|ale| ale.elem_type != AnimListElemType::None);
    anim_data.len()
}

pub fn animdata_filter_remove_duplis(anim_data: &mut Vec<AnimListElem>) -> usize {
    let mut seen: HashSet<u32> = HashSet::new();
    anim_data.retain(|ale| seen.insert(ale.data_id));
    seen.len()
}

/// Inputs for `ANIM_animdata_filter`.
#[derive(Clone, Debug, Default)]
pub struct FilterData {
    pub dopesheet: DopesheetData,
    pub owner: Option<IdNode>,
    pub channel: Option<AnimListElem>,
    pub cache_files: Vec<IdNode>,
    pub has_data: bool,
}

/// `ANIM_animdata_filter`: dispatch by datatype, then remove
/// invalid entries and (on request) duplicates.
pub fn animdata_filter(
    ac: &AnimContext,
    filter_mode: AnimFilterFlags,
    data: &FilterData,
    datatype: AnimContType,
    out: &mut Vec<AnimListElem>,
) -> usize {
    if !data.has_data {
        return 0;
    }
    let mut items = 0usize;
    match datatype {
        AnimContType::Action => {
            if filter_mode.contains(AnimFilterFlags::ANIMDATA) {
                if let Some(owner) = &data.owner {
                    if owner.adt.is_some() {
                        out.push(AnimListElem::new(
                            AnimListElemType::AnimData,
                            owner.id,
                            owner.id,
                            &owner.name,
                        ));
                        items += 1;
                    }
                }
            } else if animdata_filter_dopesheet_summary(ac, filter_mode, out, &mut items) {
                if let (Some(owner), Some(action)) = (&data.owner, &ac.active_action) {
                    let slot_handle = owner.adt.as_ref().map(|a| a.slot_handle).unwrap_or(0);
                    items += animfilter_action(ac, owner, action, slot_handle, filter_mode, out);
                }
            }
        }
        AnimContType::ShapeKey => {
            if filter_mode.contains(AnimFilterFlags::ANIMDATA) {
                if let Some(owner) = &data.owner {
                    if owner.adt.is_some() {
                        out.push(AnimListElem::new(
                            AnimListElemType::AnimData,
                            owner.id,
                            owner.id,
                            &owner.name,
                        ));
                        items += 1;
                    }
                }
            } else if animdata_filter_dopesheet_summary(ac, filter_mode, out, &mut items) {
                if let Some(owner) = &data.owner {
                    items = animdata_filter_shapekey(ac, owner, filter_mode, out);
                }
            }
        }
        AnimContType::Gpencil => {
            if animdata_filter_dopesheet_summary(ac, filter_mode, out, &mut items) {
                if let Some(owner) = &data.owner {
                    items = animdata_filter_grease_pencil(ac, owner, filter_mode, out);
                }
            }
        }
        AnimContType::Mask => {
            if animdata_filter_dopesheet_summary(ac, filter_mode, out, &mut items) {
                if let Some(owner) = &data.owner {
                    items = animdata_filter_mask(ac, owner, filter_mode, out);
                }
            }
        }
        AnimContType::CacheFile => {
            if animdata_filter_dopesheet_summary(ac, filter_mode, out, &mut items) {
                for cache_file in &data.cache_files {
                    items += animdata_filter_ds_cachefile(ac, cache_file, filter_mode, out);
                }
            }
        }
        AnimContType::Dopesheet | AnimContType::Timeline => {
            if animdata_filter_dopesheet_summary(ac, filter_mode, out, &mut items) {
                items += animdata_filter_dopesheet(ac, &data.dopesheet, filter_mode, out);
            }
        }
        AnimContType::FCurves | AnimContType::Drivers | AnimContType::Nla => {
            items = animdata_filter_dopesheet(ac, &data.dopesheet, filter_mode, out);
        }
        AnimContType::Channel => {
            if let Some(channel) = &data.channel {
                items = animdata_filter_animchan(ac, channel, &data.dopesheet, filter_mode, out);
            }
        }
        AnimContType::None => {
            // Invalid datatype argument; original prints an error.
            return 0;
        }
    }
    let _ = items;
    let mut count = animdata_filter_remove_invalid(out);
    if filter_mode.contains(AnimFilterFlags::NODUPLIS) {
        count = animdata_filter_remove_duplis(out);
    }
    count
}

/* ------------------------------------------------------------------ */
/* ChannelArena (ed::animfilter part of the file).                     */

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChannelIdentifier {
    pub owner_session_uid: u32,
    pub parent_session_uid: u32,
    pub source_rna_path: String,
}

#[derive(Clone, Debug)]
pub struct ArenaChannel {
    pub label: String,
    pub is_summary: bool,
    pub is_sentinel: bool,
    pub collapsed: bool,
    pub children: Vec<ArenaChannel>,
    pub identifier: ChannelIdentifier,
    pub flags: u32,
    pub hash_contrib: u64,
}

impl ArenaChannel {
    pub fn data(label: impl Into<String>, identifier: ChannelIdentifier) -> Self {
        Self {
            label: label.into(),
            is_summary: false,
            is_sentinel: false,
            collapsed: false,
            children: Vec::new(),
            identifier,
            flags: 0,
            hash_contrib: 0,
        }
    }
    pub fn summary(label: impl Into<String>, children: Vec<ArenaChannel>) -> Self {
        let mut ch = Self::data(label, ChannelIdentifier::default());
        ch.is_summary = true;
        ch.children = children;
        ch
    }
}

pub const ANIM_CHANNEL_DIRTY_DATA: u32 = 1 << 0;
pub const ANIM_CHANNEL_DIRTY_SETTINGS: u32 = 1 << 1;

/// Arena owning data/summary channels with filters, grouping
/// parameters, datachannel hash and active-channel tracking.
#[derive(Clone, Debug, Default)]
pub struct ChannelArena {
    pub data_channels: Vec<ArenaChannel>,
    pub summary_channels: Vec<ArenaChannel>,
    pub filters_key: String,
    pub grouping_key: String,
    pub datachannel_hash: (u64, u64),
    active_channel_ident: Option<ChannelIdentifier>,
    active_channel_cached: Option<Option<String>>,
}

impl ChannelArena {
    pub fn mark_channel_data_dirty(&mut self) {
        for channel in self.data_channels.iter_mut().chain(self.summary_channels.iter_mut()) {
            channel.flags |= ANIM_CHANNEL_DIRTY_DATA | ANIM_CHANNEL_DIRTY_SETTINGS;
        }
    }

    /// Compute the datachannel hash once (seed `0x4c616b7361`).
    pub fn compute_datachannel_hash(&mut self) {
        debug_assert_eq!(self.datachannel_hash, (0, 0), "hash computed only once");
        let mut low: u64 = 0x4c616b7361;
        let mut high: u64 = 0x9e3779b97f4a7c15;
        for channel in &self.data_channels {
            low = low.wrapping_mul(1099511628211) ^ channel.hash_contrib;
            high = high.wrapping_mul(14029467366897019727) ^ channel.hash_contrib.rotate_left(17);
            for byte in channel.label.bytes() {
                low = low.wrapping_mul(1099511628211) ^ byte as u64;
            }
        }
        if low == 0 && high == 0 {
            low = 1;
        }
        self.datachannel_hash = (low, high);
    }

    pub fn is_same_as(&self, other: &ChannelArena) -> bool {
        debug_assert_ne!(self.datachannel_hash, (0, 0));
        debug_assert_ne!(other.datachannel_hash, (0, 0));
        self.datachannel_hash == other.datachannel_hash
            && self.data_channels.len() == other.data_channels.len()
            && self.grouping_key == other.grouping_key
            && self.filters_key == other.filters_key
    }

    pub fn active_channel_identifier(&self) -> Option<ChannelIdentifier> {
        self.active_channel_ident.clone()
    }
    pub fn active_channel_identifier_set(&mut self, ident: Option<ChannelIdentifier>) {
        self.active_channel_ident = ident;
        self.active_channel_cached = None;
    }

    /// Summary channels first, then non-sentinel data channels.
    pub fn channel_for_identifier(&self, identifier: &ChannelIdentifier) -> Option<&ArenaChannel> {
        for channel in &self.summary_channels {
            if &channel.identifier == identifier {
                return Some(channel);
            }
        }
        for channel in &self.data_channels {
            if channel.is_sentinel {
                continue;
            }
            if &channel.identifier == identifier {
                return Some(channel);
            }
        }
        None
    }

    /// Active channel label, cached until the identifier changes.
    pub fn active_channel(&mut self) -> Option<String> {
        if let Some(cached) = &self.active_channel_cached {
            return cached.clone();
        }
        let label = self
            .active_channel_ident
            .clone()
            .and_then(|ident| self.channel_for_identifier(&ident).map(|c| c.label.clone()));
        self.active_channel_cached = Some(label.clone());
        label
    }

    pub fn num_channels(&self) -> usize {
        self.data_channels.len() + self.summary_channels.len()
    }
}

fn get_channel_by_index_recursive<'a>(
    channel: &'a ArenaChannel,
    current_index: &mut i32,
    search_index: i32,
) -> Option<&'a ArenaChannel> {
    if *current_index == search_index {
        return Some(channel);
    }
    *current_index += 1;
    if !channel.is_summary || channel.collapsed {
        return None;
    }
    for child in &channel.children {
        if let Some(found) = get_channel_by_index_recursive(child, current_index, search_index) {
            return Some(found);
        }
    }
    None
}

/// Expanded-row index lookup.
pub fn get_channel_by_index(
    root: Option<&ArenaChannel>,
    visit_root: bool,
    search_index: i32,
) -> Option<&ArenaChannel> {
    if search_index < 0 {
        return None;
    }
    let root = root?;
    let mut current_index = 0;
    if visit_root {
        get_channel_by_index_recursive(root, &mut current_index, search_index)
    } else {
        for child in &root.children {
            if let Some(found) =
                get_channel_by_index_recursive(child, &mut current_index, search_index)
            {
                return Some(found);
            }
        }
        None
    }
}

/// `sync_dopesheet`: copy filter/search state between spaces.
pub fn sync_dopesheet(from: &DopeSheet, to: &mut DopeSheet) {
    to.filterflag = from.filterflag;
    to.filterflag2 = from.filterflag2;
    to.flag = from.flag;
    to.searchstr = from.searchstr.clone();
}

/// Runtime sync state (channel states + active identifier).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuntimeSyncState {
    pub channel_states: Vec<(ChannelIdentifier, bool, i32)>,
    pub last_used: i32,
    pub active_channel_ident: Option<ChannelIdentifier>,
}

/// `sync_runtime`: UI state copies over; the arena never does.
pub fn sync_runtime(from: &RuntimeSyncState, to: &mut RuntimeSyncState) {
    to.channel_states = from.channel_states.clone();
    to.last_used = from.last_used;
    to.active_channel_ident = from.active_channel_ident.clone();
}

/// Region sizes by type, for `sync_region_sizes`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegionSize {
    pub region_type: String,
    pub size_x: i32,
    pub size_y: i32,
}

pub fn find_region_type<'a>(regions: &'a [RegionSize], region_type: &str) -> Option<&'a RegionSize> {
    regions.iter().find(|r| r.region_type == region_type)
}

/// Copy sizes for region types present in both lists.
pub fn sync_region_sizes(from: &[RegionSize], to: &mut [RegionSize]) {
    for region in to.iter_mut() {
        if let Some(source) = find_region_type(from, &region.region_type) {
            region.size_x = source.size_x;
            region.size_y = source.size_y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner_with_action() -> IdNode {
        let mut loc = FCurve::new(101, "location");
        loc.name = "Location".into();
        loc.flag |= fcurve_flag::SELECTED | fcurve_flag::ACTIVE;
        let mut rot = FCurve::new(102, "rotation_euler");
        rot.name = "Rotation".into();
        IdNode {
            id: 10,
            id_type: "OB",
            name: "Cube".into(),
            selected: true,
            visible: true,
            expanded: true,
            adt: Some(AnimData {
                slot_handle: 1,
                action: Some(Action {
                    id: 50,
                    name: "Walk".into(),
                    slots: vec![ActionSlot {
                        handle: 1,
                        identifier: "OBCube".into(),
                        expanded: true,
                        ungrouped: vec![loc, rot],
                        ..Default::default()
                    }],
                    markers: vec![],
                }),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn context_resolution_modes() {
        let mut ac = AnimContext::default();
        ac.active_object = Some(owner_with_action());
        let space = SpaceInfo {
            space_type: "SPACE_ACTION".into(),
            mode: "SACTCONT_ACTION".into(),
            has_ads: true,
            ..Default::default()
        };
        assert!(animdata_get_context(&mut ac, 1, &[], Some(&space)));
        assert_eq!(ac.datatype, AnimContType::Action);
        assert!(ac.active_action.is_some());

        let graph = SpaceInfo {
            space_type: "SPACE_GRAPH".into(),
            mode: "SIPO_MODE_DRIVERS".into(),
            has_ads: true,
            ads: DopeSheet { filterflag: ads_filter::SELEDIT, ..Default::default() },
            ..Default::default()
        };
        let mut ac = AnimContext::default();
        assert!(animdata_context_getdata(&mut ac, Some(&graph)));
        assert_eq!(ac.datatype, AnimContType::Drivers);
        assert!(ac.filters_flag & ads_filter::ONLYDRIVERS != 0);
        assert!(ac.filters_flag & ads_filter::SELEDIT == 0);

        let other = SpaceInfo { space_type: "SPACE_VIEW3D".into(), ..Default::default() };
        let mut ac = AnimContext::default();
        assert!(!animdata_context_getdata(&mut ac, Some(&other)));
    }

    #[test]
    fn name_filter_fuzzy_and_invert() {
        let mut ads = DopeSheet { searchstr: "loc rot".into(), ..Default::default() };
        assert!(!name_matches_dopesheet_filter(&ads, "Location"));
        ads.flag |= ads_flag::FUZZY_NAMES;
        assert!(name_matches_dopesheet_filter(&ads, "Location"));
        assert!(name_matches_dopesheet_filter(&ads, "Rotation"));
        assert!(!name_matches_dopesheet_filter(&ads, "Scale"));
        ads.flag |= ads_flag::INVERT_FILTER;
        assert!(name_matches_dopesheet_filter(&ads, "Scale"));
    }

    #[test]
    fn action_filter_listing_and_active_only() {
        let owner = owner_with_action();
        let mut ac = AnimContext::default();
        ac.space_type = "SPACE_ACTION".into();
        ac.active_action = owner.adt.as_ref().unwrap().action.clone();
        let data = FilterData {
            owner: Some(owner),
            has_data: true,
            ..Default::default()
        };
        let mut out = Vec::new();
        let count = animdata_filter(
            &ac,
            AnimFilterFlags::LIST_CHANNELS,
            &data,
            AnimContType::Action,
            &mut out,
        );
        assert_eq!(count, 3); // slot + 2 curves
        assert_eq!(out[0].elem_type, AnimListElemType::ActionSlot);
        assert_eq!(out[0].fcurve_owner_id, 50);

        let mut out = Vec::new();
        let count = animdata_filter(
            &ac,
            AnimFilterFlags::ACTIVE | AnimFilterFlags::FCURVESONLY,
            &data,
            AnimContType::Action,
            &mut out,
        );
        assert_eq!(count, 1);
        assert_eq!(out[0].name, "Location");
    }

    #[test]
    fn dopesheet_only_selected_and_duplis() {
        let mut cube = owner_with_action();
        let mut other = owner_with_action();
        other.id = 11;
        other.name = "Suzanne".into();
        other.selected = false;
        cube.children = vec![];
        let mut ac = AnimContext::default();
        ac.filters_flag = ads_filter::ONLYSEL;
        let data = FilterData {
            dopesheet: DopesheetData { objects: vec![cube, other], ..Default::default() },
            has_data: true,
            ..Default::default()
        };
        let mut out = Vec::new();
        animdata_filter(
            &ac,
            AnimFilterFlags::LIST_CHANNELS | AnimFilterFlags::NODUPLIS,
            &data,
            AnimContType::Dopesheet,
            &mut out,
        );
        assert!(out.iter().all(|ale| ale.owner_id == 10));
        assert_eq!(out.len(), 4); // object + slot + 2 curves
    }

    #[test]
    fn summary_collapsed_stops_listing() {
        let mut ac = AnimContext::default();
        ac.space_type = "SPACE_ACTION".into();
        ac.dopesheet_mode = "SACTCONT_TIMELINE".into();
        ac.ads.flag = ads_flag::SUMMARY_COLLAPSED;
        let data = FilterData {
            dopesheet: DopesheetData { objects: vec![owner_with_action()], ..Default::default() },
            has_data: true,
            ..Default::default()
        };
        let mut out = Vec::new();
        let count = animdata_filter(
            &ac,
            AnimFilterFlags::LIST_CHANNELS,
            &data,
            AnimContType::Timeline,
            &mut out,
        );
        assert_eq!(count, 1);
        assert_eq!(out[0].elem_type, AnimListElemType::Summary);
    }

    #[test]
    fn arena_hash_active_and_index() {
        let ident = ChannelIdentifier {
            owner_session_uid: 5,
            parent_session_uid: 0,
            source_rna_path: "location".into(),
        };
        let mut arena = ChannelArena::default();
        arena.data_channels.push(ArenaChannel::data("Location", ident.clone()));
        let mut sentinel = ArenaChannel::data("__SENTINEL__", ident.clone());
        sentinel.is_sentinel = true;
        arena.data_channels.push(sentinel);
        arena.compute_datachannel_hash();
        assert_ne!(arena.datachannel_hash, (0, 0));
        arena.active_channel_identifier_set(Some(ident));
        assert_eq!(arena.active_channel().as_deref(), Some("Location"));
        arena.mark_channel_data_dirty();
        assert!(arena.data_channels[0].flags & ANIM_CHANNEL_DIRTY_DATA != 0);

        let root = ArenaChannel::summary(
            "Summary",
            vec![
                ArenaChannel::data("a", ChannelIdentifier::default()),
                ArenaChannel::summary(
                    "Cube",
                    vec![ArenaChannel::data("b", ChannelIdentifier::default())],
                ),
            ],
        );
        assert_eq!(get_channel_by_index(Some(&root), false, 2).unwrap().label, "b");
        assert_eq!(get_channel_by_index(Some(&root), true, 0).unwrap().label, "Summary");
        assert!(get_channel_by_index(Some(&root), false, 99).is_none());
        assert!(get_channel_by_index(Some(&root), false, -1).is_none());
    }

    #[test]
    fn sync_helpers() {
        let from = DopeSheet {
            filterflag: 3,
            filterflag2: 1,
            flag: 2,
            searchstr: "arm".into(),
            source_id: 9,
        };
        let mut to = DopeSheet::default();
        sync_dopesheet(&from, &mut to);
        assert_eq!(to.searchstr, "arm");
        assert_eq!(to.source_id, 0, "source not synced");

        let mut regions = vec![
            RegionSize { region_type: "WINDOW".into(), size_x: 0, size_y: 0 },
            RegionSize { region_type: "HEADER".into(), size_x: 0, size_y: 0 },
        ];
        sync_region_sizes(
            &[RegionSize { region_type: "HEADER".into(), size_x: 800, size_y: 30 }],
            &mut regions,
        );
        assert_eq!(regions[1].size_x, 800);
        assert_eq!(regions[0].size_x, 0);
    }
}
