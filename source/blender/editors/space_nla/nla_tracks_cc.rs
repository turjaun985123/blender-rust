//! NLA track-list operators: channel click selection, action push-down and
//! unlink, track add/delete and including selected objects.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/nla_tracks.cc";
pub const ORIGINAL_LINES: u32 = 830;
pub const STATUS: &str =
    "written-partial: AnimData/NLA kernel operations modelled over stand-in channel lists";

/// DNA flag values (`DNA_anim_enums.h`).
pub const NLATRACK_ACTIVE: i32 = 1 << 0;
pub const NLATRACK_SELECTED: i32 = 1 << 1;
pub const NLATRACK_SOLO: i32 = 1 << 3;
pub const ADT_NLA_SOLO_TRACK: i32 = 1 << 0;
pub const ADT_UI_SELECTED: i32 = 1 << 14;
pub const ADT_UI_ACTIVE: i32 = 1 << 15;
/// `ADS_FILTER_NLA_NOACT` in the dope-sheet filter flags.
pub const ADS_FILTER_NLA_NOACT: i32 = 1 << 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorProperty {
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default_bool: bool,
    pub default_int: i32,
    pub hidden: bool,
    pub skip_save: bool,
}

const fn bool_prop(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    skip_save: bool,
) -> OperatorProperty {
    OperatorProperty {
        name, kind: "bool", label, description,
        default_bool: false, default_int: 0, hidden: false, skip_save,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub register: bool,
    pub undo: bool,
    pub properties: &'static [OperatorProperty],
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        idname: "NLA_OT_channels_click",
        name: "Mouse Click on NLA Tracks",
        description: "Handle clicks to select NLA tracks",
        poll: "ED_operator_nla_active",
        register: false,
        undo: true,
        properties: &[bool_prop("extend", "Extend Select", "", true)],
    },
    OperatorDef {
        idname: "NLA_OT_action_pushdown",
        name: "Push Down Action",
        description: "Push action down onto the top of the NLA stack as a new strip",
        poll: "nlaop_poll_tweakmode_off",
        register: true,
        undo: true,
        properties: &[OperatorProperty {
            name: "track_index",
            kind: "int",
            label: "Track Index",
            description: "Index of NLA action track to perform pushdown operation on",
            default_bool: false,
            default_int: -1,
            hidden: true,
            skip_save: true,
        }],
    },
    OperatorDef {
        idname: "NLA_OT_action_unlink",
        name: "Unlink Action",
        description: "Unlink this action from the active action slot (and/or exit Tweak Mode)",
        poll: "nla_action_unlink_poll",
        register: false,
        undo: false,
        properties: &[bool_prop(
            "force_delete",
            "Force Delete",
            "Clear Fake User and remove copy stashed in this data-block's NLA stack",
            true,
        )],
    },
    OperatorDef {
        idname: "NLA_OT_tracks_add",
        name: "Add Tracks",
        description: "Add NLA-Tracks above/after the selected tracks",
        poll: "nlaop_poll_tweakmode_off",
        register: true,
        undo: true,
        properties: &[bool_prop(
            "above_selected",
            "Above Selected",
            "Add a new NLA Track above every existing selected one",
            false,
        )],
    },
    OperatorDef {
        idname: "NLA_OT_tracks_delete",
        name: "Delete Tracks",
        description: "Delete selected NLA-Tracks and the strips they contain",
        poll: "nlaop_poll_tweakmode_off",
        register: true,
        undo: true,
        properties: &[],
    },
    OperatorDef {
        idname: "NLA_OT_selected_objects_add",
        name: "Include Selected Objects",
        description: "Make selected objects appear in NLA Editor by adding Animation Data",
        poll: "nlaop_poll_tweakmode_off",
        register: true,
        undo: true,
        properties: &[],
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectMode {
    Replace,
    Invert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelKind {
    Scene,
    Object,
    /// Datablock AnimData expander rows (material, lamp, camera, ...).
    AnimDataExpander,
    NlaTrack,
    NlaAction,
    /// Layered-action rows, unsupported in the NLA.
    LayeredAction,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimData {
    pub flag: i32,
    pub action: Option<String>,
    pub tracks: Vec<NlaTrack>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NlaTrack {
    pub name: String,
    pub flag: i32,
    pub nonlocal_in_liboverride: bool,
}

impl NlaTrack {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), flag: 0, nonlocal_in_liboverride: false }
    }
    pub fn selected(&self) -> bool {
        self.flag & NLATRACK_SELECTED != 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    pub kind: ChannelKind,
    /// Index into the owners list, when the row has AnimData.
    pub owner: Option<usize>,
    /// Index into the owner's track list for `NlaTrack` rows.
    pub track: Option<usize>,
    pub scene_selected: bool,
    pub object_selected: bool,
    pub object_selectable: bool,
}

impl Channel {
    pub fn simple(kind: ChannelKind, owner: Option<usize>) -> Self {
        Self {
            kind,
            owner,
            track: None,
            scene_selected: false,
            object_selected: false,
            object_selectable: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClickOutcome {
    pub notifier_selected: bool,
    pub notifier_action_change: bool,
    pub deps_update: bool,
    pub exit_tweak_mode: bool,
    pub activate_object: Option<usize>,
    pub set_active_track: Option<(usize, usize)>,
}

fn clear_all_selection(channels: &mut [Channel], owners: &mut [AnimData]) {
    for owner in owners.iter_mut() {
        owner.flag &= !(ADT_UI_SELECTED | ADT_UI_ACTIVE);
        for track in &mut owner.tracks {
            track.flag &= !NLATRACK_SELECTED;
        }
    }
    for channel in channels.iter_mut() {
        channel.scene_selected = false;
        channel.object_selected = false;
    }
}

/// Selection behaviour for a click on the channel at `track_index`.
pub fn mouse_nla_tracks(
    channels: &mut [Channel],
    owners: &mut [AnimData],
    track_index: usize,
    select_mode: SelectMode,
    tweak_mode_on: bool,
) -> ClickOutcome {
    let mut out = ClickOutcome::default();
    let Some(channel) = channels.get(track_index).cloned() else {
        return out;
    };
    match channel.kind {
        ChannelKind::Scene => {
            let ch = &mut channels[track_index];
            match select_mode {
                SelectMode::Invert => ch.scene_selected = !ch.scene_selected,
                SelectMode::Replace => ch.scene_selected = true,
            }
            if let Some(owner) = channel.owner.and_then(|i| owners.get_mut(i)) {
                match select_mode {
                    SelectMode::Invert => owner.flag ^= ADT_UI_SELECTED,
                    SelectMode::Replace => owner.flag |= ADT_UI_SELECTED,
                }
            }
            out.notifier_selected = true;
        }
        ChannelKind::Object => {
            if tweak_mode_on || !channel.object_selectable {
                return out;
            }
            match select_mode {
                SelectMode::Invert => {
                    channels[track_index].object_selected =
                        !channels[track_index].object_selected;
                    if let Some(owner) = channel.owner.and_then(|i| owners.get_mut(i)) {
                        owner.flag ^= ADT_UI_SELECTED;
                    }
                }
                SelectMode::Replace => {
                    for ch in channels.iter_mut() {
                        if ch.kind == ChannelKind::Object {
                            ch.object_selected = false;
                        }
                    }
                    for owner in owners.iter_mut() {
                        owner.flag &= !(ADT_UI_SELECTED | ADT_UI_ACTIVE);
                    }
                    channels[track_index].object_selected = true;
                    if let Some(owner) = channel.owner.and_then(|i| owners.get_mut(i)) {
                        owner.flag |= ADT_UI_SELECTED;
                    }
                }
            }
            out.activate_object = channel.owner;
            if let Some(owner) = channel.owner.and_then(|i| owners.get_mut(i)) {
                if owner.flag & ADT_UI_SELECTED != 0 {
                    owner.flag |= ADT_UI_ACTIVE;
                }
            }
            out.notifier_selected = true;
        }
        ChannelKind::AnimDataExpander => {
            if let Some(owner_idx) = channel.owner {
                match select_mode {
                    SelectMode::Invert => {
                        owners[owner_idx].flag ^= ADT_UI_SELECTED;
                    }
                    SelectMode::Replace => {
                        clear_all_selection(channels, owners);
                        owners[owner_idx].flag |= ADT_UI_SELECTED;
                    }
                }
                if owners[owner_idx].flag & ADT_UI_SELECTED != 0 {
                    owners[owner_idx].flag |= ADT_UI_ACTIVE;
                }
            }
            out.notifier_selected = true;
        }
        ChannelKind::NlaTrack => {
            if tweak_mode_on {
                return out;
            }
            if let (Some(owner_idx), Some(track_idx)) = (channel.owner, channel.track) {
                match select_mode {
                    SelectMode::Invert => {
                        owners[owner_idx].tracks[track_idx].flag ^= NLATRACK_SELECTED;
                    }
                    SelectMode::Replace => {
                        clear_all_selection(channels, owners);
                        owners[owner_idx].tracks[track_idx].flag |= NLATRACK_SELECTED;
                    }
                }
                if owners[owner_idx].tracks[track_idx].selected() {
                    out.set_active_track = Some((owner_idx, track_idx));
                }
            }
            out.notifier_selected = true;
        }
        ChannelKind::NlaAction => {
            if tweak_mode_on {
                out.exit_tweak_mode = true;
                out.notifier_action_change = true;
                out.deps_update = true;
                return out;
            }
            if let Some(owner_idx) = channel.owner {
                match select_mode {
                    SelectMode::Invert => owners[owner_idx].flag ^= ADT_UI_SELECTED,
                    SelectMode::Replace => {
                        clear_all_selection(channels, owners);
                        owners[owner_idx].flag |= ADT_UI_SELECTED;
                    }
                }
                if owners[owner_idx].flag & ADT_UI_SELECTED != 0 {
                    owners[owner_idx].flag |= ADT_UI_ACTIVE;
                }
            }
            out.notifier_selected = true;
        }
        ChannelKind::LayeredAction | ChannelKind::Other => {}
    }
    out
}

/// Row index from a view-space y coordinate, mirroring the list-view cell
/// calculation (rows grow downward from `first_top`).
pub fn track_index_from_view_y(
    y: f32,
    first_top: f32,
    track_step: f32,
) -> Option<usize> {
    if track_step <= 0.0 {
        return None;
    }
    let index = ((first_top - y) / track_step).floor();
    if index < 0.0 {
        None
    } else {
        Some(index as usize)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushDownOutcome {
    Cancelled(String),
    Finished { action: String },
}

/// `track_index == -1` uses the active AnimData; otherwise the indexed
/// channel must be an NLA action row.
pub fn nlatracks_pushdown_exec(
    channels: &[Channel],
    owners: &mut [AnimData],
    active_owner: Option<usize>,
    track_index: i32,
    tweak_mode_on: bool,
) -> PushDownOutcome {
    let owner_idx = if track_index == -1 {
        match active_owner {
            Some(idx) => idx,
            None => {
                return PushDownOutcome::Cancelled(
                    "No active AnimData block to use (select a data-block expander first or set the appropriate flags on an AnimData block)".to_string(),
                )
            }
        }
    } else {
        let Some(channel) = channels.get(track_index as usize) else {
            return PushDownOutcome::Cancelled(format!(
                "No animation track found at index {track_index}"
            ));
        };
        if channel.kind != ChannelKind::NlaAction {
            return PushDownOutcome::Cancelled(format!(
                "Animation track at index {track_index} is not a NLA 'Active Action' track"
            ));
        }
        match channel.owner {
            Some(idx) => idx,
            None => {
                return PushDownOutcome::Cancelled(
                    "Internal Error - AnimData block is not valid".to_string(),
                )
            }
        }
    };
    let Some(owner) = owners.get_mut(owner_idx) else {
        return PushDownOutcome::Cancelled(
            "Internal Error - AnimData block is not valid".to_string(),
        );
    };
    if tweak_mode_on {
        return PushDownOutcome::Cancelled(
            "Cannot push down actions while tweaking a strip's action, exit tweak mode first"
                .to_string(),
        );
    }
    let Some(action) = owner.action.take() else {
        return PushDownOutcome::Cancelled("No active action to push down".to_string());
    };
    let mut track = NlaTrack::new(&action);
    track.flag |= NLATRACK_ACTIVE;
    for existing in &mut owner.tracks {
        existing.flag &= !NLATRACK_ACTIVE;
    }
    owner.tracks.push(track);
    PushDownOutcome::Finished { action }
}

pub fn nla_action_unlink_poll(nla_active: bool, has_active_animdata: bool) -> bool {
    nla_active && has_active_animdata
}

/// Shift at invoke time means force-delete.
pub fn nla_action_unlink_invoke_force_delete(shift_held: bool) -> bool {
    shift_held
}

pub fn nla_action_unlink_exec(owner: Option<&mut AnimData>) -> Option<String> {
    owner?.action.take()
}

fn set_active_track(owner: &mut AnimData, index: usize) {
    for (i, track) in owner.tracks.iter_mut().enumerate() {
        if i == index {
            track.flag |= NLATRACK_ACTIVE;
        } else {
            track.flag &= !NLATRACK_ACTIVE;
        }
    }
}

/// Add a track above each selected track, or one at the top of each stack
/// that has a selected track. Returns whether anything was added.
pub fn nlaedit_add_tracks_existing(owners: &mut [AnimData], above_selected: bool) -> bool {
    let mut added = false;
    for owner in owners.iter_mut() {
        let selected: Vec<usize> = owner
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| t.selected())
            .map(|(i, _)| i)
            .collect();
        if selected.is_empty() {
            continue;
        }
        if above_selected {
            // Insert from the bottom up so earlier indices stay valid; the
            // last inserted (topmost selected) ends up active.
            let mut active = None;
            for &idx in selected.iter().rev() {
                owner.tracks.insert(idx + 1, NlaTrack::new("NlaTrack"));
                active = Some(idx + 1);
                added = true;
            }
            if let Some(active) = active {
                set_active_track(owner, active);
            }
        } else {
            owner.tracks.push(NlaTrack::new("NlaTrack"));
            let last = owner.tracks.len() - 1;
            set_active_track(owner, last);
            added = true;
        }
    }
    added
}

/// Selected AnimData blocks with no tracks get a first track.
pub fn nlaedit_add_tracks_empty(owners: &mut [AnimData]) -> bool {
    let mut added = false;
    for owner in owners.iter_mut() {
        if owner.flag & ADT_UI_SELECTED != 0 && owner.tracks.is_empty() {
            owner.tracks.push(NlaTrack::new("NlaTrack"));
            set_active_track(owner, 0);
            added = true;
        }
    }
    added
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddTracksOutcome {
    Finished,
    Cancelled(&'static str),
}

pub fn nlaedit_add_tracks_exec(
    owners: &mut [AnimData],
    above_selected: bool,
) -> AddTracksOutcome {
    // Existing first, so empty stacks are not handled twice.
    let mut done = nlaedit_add_tracks_existing(owners, above_selected);
    done |= nlaedit_add_tracks_empty(owners);
    if done {
        AddTracksOutcome::Finished
    } else {
        AddTracksOutcome::Cancelled(
            "Select an existing NLA Track or an empty action line first",
        )
    }
}

/// Delete selected tracks (and their strips); non-local override tracks
/// are kept, and deleting the solo track clears the solo state.
pub fn nlaedit_delete_tracks_exec(owners: &mut [AnimData]) -> usize {
    let mut deleted = 0;
    for owner in owners.iter_mut() {
        let mut i = 0;
        while i < owner.tracks.len() {
            let track = &owner.tracks[i];
            if track.selected() && !track.nonlocal_in_liboverride {
                if track.flag & NLATRACK_SOLO != 0 {
                    owner.flag &= !ADT_NLA_SOLO_TRACK;
                }
                owner.tracks.remove(i);
                deleted += 1;
            } else {
                i += 1;
            }
        }
    }
    deleted
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectAnimState {
    pub name: String,
    pub selected: bool,
    pub has_animdata: bool,
}

/// Ensure selected objects have AnimData and clear the filter that would
/// hide action-less blocks. Returns the updated filter flags.
pub fn nlaedit_objects_add_exec(
    objects: &mut [ObjectAnimState],
    filter_flag: i32,
) -> i32 {
    for object in objects.iter_mut().filter(|o| o.selected) {
        object.has_animdata = true;
    }
    filter_flag & !ADS_FILTER_NLA_NOACT
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner_with_tracks() -> AnimData {
        let mut a = NlaTrack::new("A");
        a.flag |= NLATRACK_SELECTED;
        AnimData { flag: 0, action: Some("Walk".into()), tracks: vec![a, NlaTrack::new("B")] }
    }

    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 6);
        assert_eq!(OPERATORS[1].properties[0].default_int, -1);
        assert!(OPERATORS[1].properties[0].hidden);
    }

    #[test]
    fn click_track_replace_and_invert() {
        let mut owners = vec![owner_with_tracks()];
        let mut ch = Channel::simple(ChannelKind::NlaTrack, Some(0));
        ch.track = Some(1);
        let mut channels = vec![ch];
        let out = mouse_nla_tracks(&mut channels, &mut owners, 0, SelectMode::Replace, false);
        assert!(out.notifier_selected);
        assert!(!owners[0].tracks[0].selected());
        assert!(owners[0].tracks[1].selected());
        mouse_nla_tracks(&mut channels, &mut owners, 0, SelectMode::Invert, false);
        assert!(!owners[0].tracks[1].selected());
    }

    #[test]
    fn pushdown_and_unlink() {
        let mut owners = vec![owner_with_tracks()];
        assert_eq!(
            nlatracks_pushdown_exec(&[], &mut owners, Some(0), -1, false),
            PushDownOutcome::Finished { action: "Walk".into() }
        );
        assert_eq!(owners[0].tracks.len(), 3);
        assert!(matches!(
            nlatracks_pushdown_exec(&[], &mut owners, Some(0), -1, false),
            PushDownOutcome::Cancelled(_)
        ));
        owners[0].action = Some("Run".into());
        assert_eq!(nla_action_unlink_exec(Some(&mut owners[0])), Some("Run".into()));
    }

    #[test]
    fn add_and_delete_tracks() {
        let mut owners = vec![owner_with_tracks()];
        assert_eq!(nlaedit_add_tracks_exec(&mut owners, true), AddTracksOutcome::Finished);
        assert_eq!(owners[0].tracks.len(), 3);
        owners[0].tracks[0].flag |= NLATRACK_SOLO;
        owners[0].flag |= ADT_NLA_SOLO_TRACK;
        assert_eq!(nlaedit_delete_tracks_exec(&mut owners), 1);
        assert_eq!(owners[0].flag & ADT_NLA_SOLO_TRACK, 0);

        let mut empty = vec![AnimData {
            flag: ADT_UI_SELECTED, action: None, tracks: vec![],
        }];
        assert!(nlaedit_add_tracks_empty(&mut empty));
        assert_eq!(empty[0].tracks.len(), 1);
    }
}
