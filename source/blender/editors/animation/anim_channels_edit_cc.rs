//! Animation channel list editing: selection, settings flushing,
//! reordering, grouping, deletion, baking and the `ANIM_OT_channels_*`
//! operators.
//!
//! Original: `source/blender/editors/animation/anim_channels_edit.cc`.
//! Logic runs over stand-in [`Channel`] rows (parent links encode the
//! expander hierarchy); RNA property edits, depsgraph tagging, notifiers
//! and the new-animfilter arena are recorded as [`EditAction`]s.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_channels_edit.cc";
pub const ORIGINAL_LINES: u32 = 6497;
pub const STATUS: &str = "written-partial: RNA/depsgraph/notifier effects and new-animfilter arena recorded as actions; click-select per-type side effects summarised, not per-datablock";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelKind {
    Summary, Scene, Object, Group, Fcurve, NlaControls, NlaCurve,
    ActionSlot, Filler, DataExpander, ShapeKey, GpLayer,
    GreasePencilDatablock, GreasePencilLayerGroup, GreasePencilLayer,
    MaskDatablock, MaskLayer, NlaTrack, NlaAction,
}
impl ChannelKind {
    pub fn is_expander(self) -> bool {
        use ChannelKind::*;
        matches!(self, Summary | Scene | Object | NlaControls | ActionSlot
            | Filler | DataExpander | GreasePencilDatablock
            | GreasePencilLayerGroup | MaskDatablock)
    }
    pub fn is_fcurve_like(self) -> bool {
        matches!(self, ChannelKind::Fcurve | ChannelKind::NlaCurve)
    }
}

#[derive(Clone, Debug)]
pub struct Channel {
    pub name: String,
    pub kind: ChannelKind,
    pub parent: Option<usize>,
    pub selected: bool,
    pub active: bool,
    pub expanded: bool,
    pub muted: bool,
    pub visible: bool,
    pub protected: bool,
    pub editable: bool,
    pub group: Option<String>,
    /// (frame, value) keys for F-curve-like channels.
    pub keys: Vec<(f32, f32)>,
    pub y_min: f32,
    pub y_max: f32,
}
impl Channel {
    pub fn new(name: &str, kind: ChannelKind) -> Self {
        Self { name: name.to_string(), kind, parent: None, selected: false,
               active: false, expanded: true, muted: false, visible: true,
               protected: false, editable: true, group: None,
               keys: Vec::new(), y_min: 0.0, y_max: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EditAction {
    TagIdUpdate { channel: usize },
    Notifier { name: &'static str },
    RnaPropertyUpdate { channel: usize },
    UndoPush { name: &'static str },
    Report { message: String },
    NewAnimFilterUnsupported { operator: &'static str },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectFlag { Select, Deselect, Invert }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting { Select, Protect, Mute, Expand, Visible, Solo, Pinned, ModOff, AlwaysVisible }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RearrangeMode { Top, Up, Down, Bottom }

pub fn children_of(channels: &[Channel], parent: usize) -> Vec<usize> {
    channels.iter().enumerate()
        .filter(|(_, c)| c.parent == Some(parent)).map(|(i, _)| i).collect()
}
pub fn descendants_of(channels: &[Channel], root: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut stack = children_of(channels, root);
    while let Some(i) = stack.pop() {
        out.push(i);
        stack.extend(children_of(channels, i));
    }
    out.sort_unstable();
    out
}
pub fn ancestors_of(channels: &[Channel], mut i: usize) -> Vec<usize> {
    let mut out = Vec::new();
    while let Some(p) = channels.get(i).and_then(|c| c.parent) {
        out.push(p);
        i = p;
        if out.len() > channels.len() { break; } // cycle guard
    }
    out
}
/// A channel is shown only if every expander ancestor is expanded.
pub fn is_visible_row(channels: &[Channel], i: usize) -> bool {
    ancestors_of(channels, i).iter().all(|&a| channels[a].expanded)
}

/// `ANIM_set_active_channel` / `ANIM_is_active_channel`: at most one
/// active channel per role; setting active also selects it.
pub fn set_active_channel(channels: &mut [Channel], index: usize) -> bool {
    if index >= channels.len() { return false; }
    for c in channels.iter_mut() { c.active = false; }
    channels[index].active = true;
    channels[index].selected = true;
    true
}
pub fn is_active_channel(channels: &[Channel], index: usize) -> bool {
    channels.get(index).map(|c| c.active).unwrap_or(false)
}
pub fn active_channel(channels: &[Channel]) -> Option<usize> {
    channels.iter().position(|c| c.active)
}

/// Toggle decides select vs deselect from whether anything is selected
/// (`anim_channels_selection_flag_for_toggle`).
pub fn selection_flag_for_toggle(channels: &[Channel]) -> SelectFlag {
    if channels.iter().any(|c| c.selected) { SelectFlag::Deselect }
    else { SelectFlag::Select }
}

/// `ANIM_anim_channels_select_set` / `_toggle`.
pub fn anim_channels_select_set(channels: &mut [Channel], flag: SelectFlag) -> usize {
    let mut changed = 0;
    for c in channels.iter_mut() {
        let new = match flag {
            SelectFlag::Select => true,
            SelectFlag::Deselect => false,
            SelectFlag::Invert => !c.selected,
        };
        if c.selected != new { c.selected = new; changed += 1; }
    }
    changed
}
pub fn anim_channels_select_toggle(channels: &mut [Channel]) -> usize {
    let flag = selection_flag_for_toggle(channels);
    anim_channels_select_set(channels, flag)
}

/// Select-by-name filter (`ANIM_OT_channels_select_filter`): case-insensitive
/// substring; non-matching channels are deselected unless `extend`.
pub fn select_filter(channels: &mut [Channel], filter: &str, extend: bool) -> usize {
    let needle = filter.to_lowercase();
    let mut hits = 0;
    for c in channels.iter_mut() {
        let hit = needle.is_empty() || c.name.to_lowercase().contains(&needle);
        if hit { c.selected = true; hits += 1; }
        else if !extend { c.selected = false; }
    }
    hits
}

/// Box select over row y-extents (`box_select_anim_channels`).
pub fn box_select(channels: &mut [Channel], y0: f32, y1: f32,
                  mode: SelectFlag, extend: bool) -> usize {
    let (lo, hi) = (y0.min(y1), y0.max(y1));
    let mut hits = 0;
    for (i, c) in channels.iter_mut().enumerate() {
        let _ = i;
        let overlap = c.y_max >= lo && c.y_min <= hi;
        if overlap {
            hits += 1;
            c.selected = match mode {
                SelectFlag::Select => true,
                SelectFlag::Deselect => false,
                SelectFlag::Invert => !c.selected,
            };
        } else if !extend && mode == SelectFlag::Select {
            c.selected = false;
        }
    }
    hits
}

/// Range select between the active channel and a clicked row
/// (`animchannel_select_range`).
pub fn select_range(channels: &mut [Channel], cursor: usize, extend: bool) -> bool {
    let Some(active) = active_channel(channels) else { return false };
    if cursor >= channels.len() { return false; }
    let (lo, hi) = (active.min(cursor), active.max(cursor));
    for (i, c) in channels.iter_mut().enumerate() {
        if (lo..=hi).contains(&i) { c.selected = true; }
        else if !extend { c.selected = false; }
    }
    true
}

/// Click select: plain click replaces selection and sets active,
/// shift extends, ctrl toggles the clicked row.
pub fn click_select(channels: &mut [Channel], index: usize,
                    shift: bool, ctrl: bool) -> Vec<EditAction> {
    if index >= channels.len() { return Vec::new(); }
    if shift {
        select_range(channels, index, true);
    } else if ctrl {
        channels[index].selected = !channels[index].selected;
        if channels[index].selected {
            for c in channels.iter_mut() { c.active = false; }
            channels[index].active = true;
        }
    } else {
        for c in channels.iter_mut() { c.selected = false; c.active = false; }
        channels[index].selected = true;
        channels[index].active = true;
    }
    vec![EditAction::Notifier { name: "NC_ANIMATION | ND_ANIMCHAN" }]
}

/// Channel index under a y coordinate (`animchannels_channel_get`).
pub fn channel_at_y(channels: &[Channel], y: f32) -> Option<usize> {
    channels.iter().enumerate()
        .find(|(i, c)| is_visible_row(channels, *i) && y >= c.y_min && y <= c.y_max)
        .map(|(i, _)| i)
}

fn setting_value(c: &Channel, s: Setting) -> bool {
    match s {
        Setting::Select => c.selected, Setting::Protect => c.protected,
        Setting::Mute => c.muted, Setting::Expand => c.expanded,
        Setting::Visible => c.visible, Setting::Solo => false,
        Setting::Pinned | Setting::ModOff | Setting::AlwaysVisible => false,
    }
}
fn set_setting_value(c: &mut Channel, s: Setting, v: bool) {
    match s {
        Setting::Select => c.selected = v, Setting::Protect => c.protected = v,
        Setting::Mute => c.muted = v, Setting::Expand => c.expanded = v,
        Setting::Visible => c.visible = v,
        Setting::Solo | Setting::Pinned | Setting::ModOff
        | Setting::AlwaysVisible => {}
    }
}

/// `ANIM_flush_setting_anim_channels`: a setting changed on one channel
/// flushes down to its children and up to parents (a parent is on when
/// any child is on, for select/visible style settings).
pub fn flush_setting(channels: &mut [Channel], index: usize, s: Setting) {
    if index >= channels.len() { return; }
    let value = setting_value(&channels[index], s);
    for d in descendants_of(channels, index) {
        set_setting_value(&mut channels[d], s, value);
    }
    for a in ancestors_of(channels, index) {
        let any = children_of(channels, a).iter()
            .any(|&ch| setting_value(&channels[ch], s));
        set_setting_value(&mut channels[a], s, any);
    }
}

/// `setflag_anim_channels`: apply enable/disable/toggle of a setting to
/// all selected channels (or the active one when nothing is selected).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingMode { Enable, Disable, Toggle }
pub fn setflag_anim_channels(channels: &mut [Channel], s: Setting,
                             mode: SettingMode) -> Vec<EditAction> {
    let mut targets: Vec<usize> = channels.iter().enumerate()
        .filter(|(_, c)| c.selected).map(|(i, _)| i).collect();
    if targets.is_empty() {
        if let Some(a) = active_channel(channels) { targets.push(a); }
    }
    let mut actions = Vec::new();
    for i in targets {
        let new = match mode {
            SettingMode::Enable => true, SettingMode::Disable => false,
            SettingMode::Toggle => !setting_value(&channels[i], s),
        };
        set_setting_value(&mut channels[i], s, new);
        flush_setting(channels, i, s);
        actions.push(EditAction::TagIdUpdate { channel: i });
    }
    actions
}

/// Expand/collapse all expander rows (`ANIM_OT_channels_expand/collapse`).
pub fn expand_collapse(channels: &mut [Channel], expand: bool) -> usize {
    let mut n = 0;
    for c in channels.iter_mut() {
        if c.kind.is_expander() && c.expanded != expand {
            c.expanded = expand; n += 1;
        }
    }
    n
}

/// Enable F-curves: clear mute on selected F-curve channels
/// (`ANIM_OT_channels_fcurves_enable`).
pub fn fcurves_enable(channels: &mut [Channel]) -> usize {
    let mut n = 0;
    for c in channels.iter_mut() {
        if c.selected && c.kind.is_fcurve_like() && c.muted {
            c.muted = false; n += 1;
        }
    }
    n
}

/// Clean empty: drop groups/expanders with no F-curve descendants
/// (`ANIM_OT_channels_clean_empty`). Returns removed names.
pub fn clean_empty(channels: &mut Vec<Channel>) -> Vec<String> {
    let keep: Vec<bool> = (0..channels.len()).map(|i| {
        channels[i].kind.is_fcurve_like()
            || descendants_of(channels, i).iter()
                .any(|&d| channels[d].kind.is_fcurve_like())
            || !matches!(channels[i].kind, ChannelKind::Group | ChannelKind::Filler)
    }).collect();
    let removed: Vec<String> = channels.iter().zip(&keep)
        .filter(|(_, k)| !**k).map(|(c, _)| c.name.clone()).collect();
    retain_with_remap(channels, &keep);
    removed
}

fn retain_with_remap(channels: &mut Vec<Channel>, keep: &[bool]) {
    let mut remap = vec![usize::MAX; channels.len()];
    let mut next = 0;
    for (i, k) in keep.iter().enumerate() {
        if *k { remap[i] = next; next += 1; }
    }
    let mut idx = 0;
    channels.retain(|_| { let k = keep[idx]; idx += 1; k });
    for c in channels.iter_mut() {
        c.parent = c.parent.and_then(|p| {
            if remap[p] == usize::MAX { None } else { Some(remap[p]) }
        });
    }
}

/// Delete selected channels and their descendants
/// (`ANIM_OT_channels_delete`); protected channels are kept.
pub fn delete_selected(channels: &mut Vec<Channel>) -> Vec<EditAction> {
    let mut remove = vec![false; channels.len()];
    for i in 0..channels.len() {
        if channels[i].selected && !channels[i].protected {
            remove[i] = true;
            for d in descendants_of(channels, i) {
                if !channels[d].protected { remove[d] = true; }
            }
        }
    }
    let keep: Vec<bool> = remove.iter().map(|r| !r).collect();
    let n = remove.iter().filter(|r| **r).count();
    retain_with_remap(channels, &keep);
    if n == 0 { Vec::new() } else {
        vec![EditAction::Notifier { name: "NC_ANIMATION | ND_ANIMCHAN" },
             EditAction::UndoPush { name: "Delete Channels" }]
    }
}

/// Group selected F-curves under a (new or existing) group channel
/// (`ANIM_OT_channels_group`); returns the group index.
pub fn group_channels(channels: &mut Vec<Channel>, group_name: &str) -> Option<usize> {
    let selected: Vec<usize> = channels.iter().enumerate()
        .filter(|(_, c)| c.selected && c.kind.is_fcurve_like())
        .map(|(i, _)| i).collect();
    if selected.is_empty() { return None; }
    let group_idx = match channels.iter().position(|c|
        c.kind == ChannelKind::Group && c.name == group_name) {
        Some(i) => i,
        None => {
            let insert_at = selected[0];
            channels.insert(insert_at, Channel::new(group_name, ChannelKind::Group));
            for c in channels.iter_mut() {
                if let Some(p) = c.parent { if p >= insert_at { c.parent = Some(p + 1); } }
            }
            insert_at
        }
    };
    for c in channels.iter_mut() {
        if c.selected && c.kind.is_fcurve_like() {
            c.group = Some(group_name.to_string());
            c.parent = Some(group_idx);
        }
    }
    Some(group_idx)
}

/// Ungroup selected F-curves (`ANIM_OT_channels_ungroup`).
pub fn ungroup_channels(channels: &mut [Channel]) -> usize {
    let kinds: Vec<ChannelKind> = channels.iter().map(|c| c.kind).collect();
    let mut n = 0;
    for c in channels.iter_mut() {
        if c.selected && c.group.is_some() {
            c.group = None;
            if c.parent.map(|p| kinds[p]) == Some(ChannelKind::Group) {
                c.parent = None;
            }
            n += 1;
        }
    }
    n
}

/// Rename validation (`ANIM_OT_channels_rename`): non-empty, no clash
/// with a sibling of the same kind.
pub fn rename_channel(channels: &mut [Channel], index: usize, new_name: &str) -> bool {
    let name = new_name.trim();
    if name.is_empty() || index >= channels.len() { return false; }
    let (kind, parent) = (channels[index].kind, channels[index].parent);
    if channels.iter().enumerate().any(|(i, c)|
        i != index && c.kind == kind && c.parent == parent && c.name == name) {
        return false;
    }
    channels[index].name = name.to_string();
    true
}

/// Reorder islands: consecutive selected rows move as one island
/// (`rearrange_animchannel_islands`). Returns the new order of indices.
pub fn rearrange(channels: &[Channel], mode: RearrangeMode) -> Vec<usize> {
    let n = channels.len();
    let mut islands: Vec<Vec<usize>> = Vec::new();
    let mut i = 0;
    while i < n {
        if channels[i].selected {
            let start = i;
            while i < n && channels[i].selected { i += 1; }
            islands.push((start..i).collect());
        } else {
            islands.push(vec![i]);
            i += 1;
        }
    }
    let selected_island = |isl: &Vec<usize>| channels[isl[0]].selected;
    match mode {
        RearrangeMode::Top => islands.sort_by_key(|isl| !selected_island(isl)),
        RearrangeMode::Bottom => islands.sort_by_key(|isl| selected_island(isl)),
        RearrangeMode::Up => {
            let mut j = 1;
            while j < islands.len() {
                if selected_island(&islands[j]) && !selected_island(&islands[j - 1]) {
                    islands.swap(j, j - 1);
                    j += 1;
                }
                j += 1;
            }
        }
        RearrangeMode::Down => {
            let mut j = islands.len().saturating_sub(1);
            while j > 0 {
                if selected_island(&islands[j - 1]) && !selected_island(&islands[j]) {
                    islands.swap(j, j - 1);
                }
                j -= 1;
            }
        }
    }
    islands.into_iter().flatten().collect()
}

/// Apply a rearrangement, remapping parent links.
pub fn apply_rearrange(channels: &mut Vec<Channel>, mode: RearrangeMode) -> bool {
    let order = rearrange(channels, mode);
    if order.iter().enumerate().all(|(i, &o)| i == o) { return false; }
    let mut new_pos = vec![0usize; channels.len()];
    for (pos, &old) in order.iter().enumerate() { new_pos[old] = pos; }
    let old: Vec<Channel> = std::mem::take(channels);
    let mut taken: Vec<Option<Channel>> = old.into_iter().map(Some).collect();
    *channels = order.iter().map(|&o| {
        let mut c = taken[o].take().unwrap();
        c.parent = c.parent.map(|p| new_pos[p]);
        c
    }).collect();
    true
}

/// Key bounds of selected channels, optionally including handles margin
/// (`get_channel_data_bounds` / view-selected).
pub fn selected_key_bounds(channels: &[Channel], include_handles: bool)
    -> Option<(f32, f32, f32, f32)> {
    let mut bounds: Option<(f32, f32, f32, f32)> = None;
    for c in channels.iter().filter(|c| c.selected) {
        for &(f, v) in &c.keys {
            bounds = Some(match bounds {
                None => (f, v, f, v),
                Some((x0, y0, x1, y1)) =>
                    (x0.min(f), y0.min(v), x1.max(f), y1.max(v)),
            });
        }
    }
    bounds.map(|(x0, y0, x1, y1)| {
        if include_handles {
            let mx = ((x1 - x0) * 0.1).max(1.0);
            let my = ((y1 - y0) * 0.1).max(0.1);
            (x0 - mx, y0 - my, x1 + mx, y1 + my)
        } else { (x0, y0, x1, y1) }
    })
}

/// Evaluate a channel's keys (linear between keys, constant outside).
pub fn evaluate_keys(keys: &[(f32, f32)], frame: f32) -> f32 {
    if keys.is_empty() { return 0.0; }
    if frame <= keys[0].0 { return keys[0].1; }
    for w in keys.windows(2) {
        if frame <= w[1].0 {
            let t = (frame - w[0].0) / (w[1].0 - w[0].0).max(f32::EPSILON);
            return w[0].1 + (w[1].1 - w[0].1) * t;
        }
    }
    keys[keys.len() - 1].1
}

/// Bake selected F-curves to one key per frame in range
/// (`ANIM_OT_channels_bake` / `bake_fcurve`).
pub fn bake_channels(channels: &mut [Channel], start: f32, end: f32,
                     step: f32) -> usize {
    let step = step.abs().max(0.01);
    let mut baked = 0;
    for c in channels.iter_mut() {
        if !c.selected || !c.kind.is_fcurve_like() || c.protected { continue; }
        let old = std::mem::take(&mut c.keys);
        let mut keys = Vec::new();
        let mut f = start;
        while f <= end + step * 0.5 {
            keys.push((f, evaluate_keys(&old, f)));
            f += step;
        }
        c.keys = keys;
        baked += 1;
    }
    baked
}

/// Separate selected action slots into new actions named `<slot>Action`
/// (`ANIM_OT_separate_slots` / slot move); returns created action names.
pub fn separate_slots(channels: &[Channel]) -> Vec<String> {
    channels.iter()
        .filter(|c| c.selected && c.kind == ChannelKind::ActionSlot)
        .map(|c| format!("{}Action", c.name))
        .collect()
}

/// Y extents framing (`ANIM_frame_channel_y_extents`): total height of
/// visible rows.
pub fn frame_channel_y_extents(channels: &[Channel], row_height: f32) -> (f32, f32) {
    let visible = (0..channels.len())
        .filter(|&i| is_visible_row(channels, i)).count();
    (0.0, visible as f32 * row_height)
}

/// Poll helpers.
pub fn poll_channels_active(channels: &[Channel]) -> bool {
    active_channel(channels).is_some()
}
pub fn poll_nla_tweakmode_off(tweakmode_on: bool) -> bool { !tweakmode_on }

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub undo: bool,
    pub properties: &'static [&'static str],
}
const fn op(idname: &'static str, name: &'static str, desc: &'static str,
            undo: bool, props: &'static [&'static str]) -> OperatorDef {
    OperatorDef { idname, name, description: desc, undo, properties: props }
}

/// `ED_operatortypes_animchannels` registration table.
pub const OPERATORS: &[OperatorDef] = &[
    op("ANIM_OT_channels_select_all", "Select All", "Select or deselect all animation channels", true, &["action"]),
    op("ANIM_OT_channels_select_box", "Box Select", "Select animation channels using box selection", true, &["xmin", "xmax", "ymin", "ymax", "wait_for_input", "mode"]),
    op("ANIM_OT_channels_click", "Click Select", "Select animation channel under cursor", true, &["extend", "children_only"]),
    op("ANIM_OT_channel_select_keys", "Select Channel Keys", "Select all keyframes in channel under cursor", true, &["extend"]),
    op("ANIM_OT_channels_rename", "Rename Channel", "Rename animation channel under cursor", true, &[]),
    op("ANIM_OT_channels_select_filter", "Select Filter", "Select channels matching filter", true, &["filter"]),
    op("ANIM_OT_channels_setting_enable", "Enable Channel Setting", "Enable specified setting on selected channels", true, &["type"]),
    op("ANIM_OT_channels_setting_disable", "Disable Channel Setting", "Disable specified setting on selected channels", true, &["type"]),
    op("ANIM_OT_channels_setting_toggle", "Toggle Channel Setting", "Toggle specified setting on selected channels", true, &["type"]),
    op("ANIM_OT_channel_view_pick", "Frame Channel Under Cursor", "Reset viewable area to show the channel under the cursor", false, &["include_handles", "use_preview_range"]),
    op("ANIM_OT_channels_view_selected", "Frame Selected Channels", "Reset viewable area to show selected channels", false, &["include_handles", "use_preview_range"]),
    op("ANIM_OT_view_curve_in_graph_editor", "View In Graph Editor", "Frame the property under the cursor in the Graph Editor", false, &["rna_path"]),
    op("ANIM_OT_channels_delete", "Delete Channels", "Delete all selected animation channels", true, &[]),
    op("ANIM_OT_channels_editable_toggle", "Toggle Channel Editability", "Toggle editability of selected channels", true, &["type"]),
    op("ANIM_OT_channels_move", "Move Channels", "Move selected channels up/down", true, &["direction"]),
    op("ANIM_OT_channels_expand", "Expand Channels", "Expand all animation channels", true, &["all"]),
    op("ANIM_OT_channels_collapse", "Collapse Channels", "Collapse all animation channels", true, &["all"]),
    op("ANIM_OT_channels_fcurves_enable", "Enable F-Curves", "Clear F-Curve mute on selected channels", true, &[]),
    op("ANIM_OT_channels_clean_empty", "Clean Empty Channels", "Delete empty groups and channels", true, &[]),
    op("ANIM_OT_channels_group", "Group Channels", "Add selected channels to a group", true, &["name"]),
    op("ANIM_OT_channels_ungroup", "Ungroup Channels", "Remove selected channels from their groups", true, &[]),
    op("ANIM_OT_channels_bake", "Bake Channels", "Bake selected channels to keyframes", true, &["start", "end", "step"]),
    op("ANIM_OT_slot_channels_move_to_new_action", "Move Slots to new Action", "Move the selected slots into a newly created action", true, &[]),
    op("ANIM_OT_separate_slots", "Separate Slots", "Separate selected slots into new actions", true, &[]),
];

/// `ED_keymap_animchannels` essentials (key, operator).
pub const KEYMAP: &[(&str, &str)] = &[
    ("A", "ANIM_OT_channels_select_all"),
    ("B", "ANIM_OT_channels_select_box"),
    ("X", "ANIM_OT_channels_delete"),
    ("PageUp", "ANIM_OT_channels_move"),
    ("PageDown", "ANIM_OT_channels_move"),
    ("Home", "ANIM_OT_channels_move"),
    ("End", "ANIM_OT_channels_move"),
    ("NumpadPeriod", "ANIM_OT_channels_view_selected"),
    ("LeftMouse", "ANIM_OT_channels_click"),
];

/// Operators cancelled outright under the experimental new animfilter.
pub fn cancelled_by_new_animfilter(idname: &str, use_new_animfilter: bool) -> bool {
    use_new_animfilter && OPERATORS.iter().any(|o| o.idname == idname)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<Channel> {
        let mut g = Channel::new("Bone", ChannelKind::Group);
        g.expanded = true;
        let mut a = Channel::new("Loc X", ChannelKind::Fcurve);
        a.parent = Some(0); a.keys = vec![(1.0, 0.0), (11.0, 10.0)];
        let mut b = Channel::new("Loc Y", ChannelKind::Fcurve);
        b.parent = Some(0);
        vec![g, a, b]
    }
    #[test]
    fn select_toggle_and_filter() {
        let mut ch = sample();
        assert_eq!(anim_channels_select_toggle(&mut ch), 3);
        assert_eq!(anim_channels_select_toggle(&mut ch), 3);
        assert_eq!(select_filter(&mut ch, "loc", false), 2);
        assert!(!ch[0].selected && ch[1].selected);
    }
    #[test]
    fn rearrange_islands() {
        let mut ch = sample();
        ch[2].selected = true;
        assert_eq!(rearrange(&ch, RearrangeMode::Up), vec![0, 2, 1]);
        assert_eq!(rearrange(&ch, RearrangeMode::Top), vec![2, 0, 1]);
        assert!(apply_rearrange(&mut ch, RearrangeMode::Top));
        assert_eq!(ch[0].name, "Loc Y");
    }
    #[test]
    fn flush_and_delete_and_bake() {
        let mut ch = sample();
        ch[0].muted = true;
        flush_setting(&mut ch, 0, Setting::Mute);
        assert!(ch[1].muted && ch[2].muted);
        ch[1].selected = true;
        assert_eq!(bake_channels(&mut ch, 1.0, 11.0, 5.0), 1);
        assert_eq!(ch[1].keys.len(), 3);
        assert_eq!(evaluate_keys(&ch[1].keys, 6.0), 5.0);
        delete_selected(&mut ch);
        assert_eq!(ch.len(), 2);
    }
    #[test]
    fn operators_registered() {
        assert_eq!(OPERATORS.len(), 24);
        assert!(OPERATORS.iter().all(|o| o.idname.starts_with("ANIM_OT_")));
    }
}
