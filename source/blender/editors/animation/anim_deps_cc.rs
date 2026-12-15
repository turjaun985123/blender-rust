//! Depsgraph tagging and data<->channel selection synchronisation.
//!
//! Original: `source/blender/editors/animation/anim_deps.cc`.
//! Depsgraph/RNA calls are recorded as [`DepsAction`]s; the sync and
//! update-flag logic runs over stand-in channel elements.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_deps.cc";
pub const ORIGINAL_LINES: u32 = 714;
pub const STATUS: &str = "written-partial: depsgraph tagging, RNA property updates and new-animfilter arena traversal recorded as actions";

/// `eAnim_Update_Flags`.
pub mod update_flags {
    pub const ORDER: u32 = 1 << 0;
    pub const HANDLES: u32 = 1 << 1;
    pub const DEPS: u32 = 1 << 2;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelKind {
    None, AnimData, Summary, Scene, Object, Group, Fcurve, NlaControls,
    NlaCurve, FillActLayered, ActionSlot, FillActd, FillDrivers,
    DataExpander, ShapeKey, GpLayer, GreasePencilDatablock,
    GreasePencilLayerGroup, GreasePencilLayer, MaskDatablock, MaskLayer,
    NlaTrack, NlaAction,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyDataKind { None, Fcurve, GpLayer, MaskLayer, Action }

#[derive(Clone, Debug)]
pub struct AnimListElem {
    pub kind: ChannelKind,
    pub key_data: KeyDataKind,
    pub owner_id: Option<String>,
    pub owner_is_object: bool,
    pub owner_is_scene: bool,
    pub has_animdata: bool,
    pub action_name: Option<String>,
    pub fcurve_rna_path: String,
    pub update: u32,
    // Group sync state.
    pub group_name: String,
    pub group_selected: bool,
    pub group_active: bool,
    pub bone_selected: Option<bool>,
    pub bone_is_active: bool,
    pub owner_is_active_object: bool,
    // F-curve / layer sync state.
    pub fcurve_selected: bool,
    pub layer_active: bool,
    pub layer_selected: bool,
}
impl AnimListElem {
    pub fn new(kind: ChannelKind) -> Self {
        Self { kind, key_data: KeyDataKind::None, owner_id: None,
               owner_is_object: false, owner_is_scene: false,
               has_animdata: false, action_name: None,
               fcurve_rna_path: String::new(), update: 0,
               group_name: String::new(), group_selected: false,
               group_active: false, bone_selected: None,
               bone_is_active: false, owner_is_active_object: false,
               fcurve_selected: false, layer_active: false,
               layer_selected: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DepsAction {
    TagIdAnimation { id: String },
    TagIdEx { id: String, recalc: &'static str },
    RnaPropertyUpdate { id: String, rna_path: String },
    SortFcurveKeys { index: usize },
    RecalcFcurveHandles { index: usize },
    SortAnnotationFrames { index: usize },
    DeselectActionKeys { action: String },
    DeselectVisibleKeysNewFilter,
    RestoreContext,
}

/// `ANIM_id_update`.
pub fn anim_id_update(id: Option<&str>) -> Vec<DepsAction> {
    match id {
        Some(id) => vec![DepsAction::TagIdEx {
            id: id.to_string(), recalc: "ID_RECALC_ANIMATION" }],
        None => Vec::new(),
    }
}

/// `ANIM_list_elem_update`: tag AnimData/action, then either the RNA
/// property the F-curve drives or a plain depsgraph tag.
pub fn anim_list_elem_update(elem: &AnimListElem) -> Vec<DepsAction> {
    let Some(id) = &elem.owner_id else { return Vec::new() };
    let mut out = Vec::new();
    if elem.has_animdata {
        out.push(DepsAction::TagIdAnimation { id: id.clone() });
        if let Some(action) = &elem.action_name {
            out.push(DepsAction::TagIdAnimation { id: action.clone() });
        }
    }
    if matches!(elem.kind, ChannelKind::AnimData | ChannelKind::NlaAction
                | ChannelKind::NlaTrack | ChannelKind::NlaCurve) {
        out.push(DepsAction::TagIdAnimation { id: id.clone() });
        return out;
    }
    if elem.key_data == KeyDataKind::Fcurve && !elem.fcurve_rna_path.is_empty() {
        out.push(DepsAction::RnaPropertyUpdate {
            id: id.clone(), rna_path: elem.fcurve_rna_path.clone() });
    } else {
        out.push(DepsAction::TagIdAnimation { id: id.clone() });
    }
    out
}

/// Extract the quoted strip name from a VSE F-curve path
/// (`strips_all["Name"]. ...`), as in `animchan_sync_fcurve_scene`.
pub fn strip_name_from_path(rna_path: &str) -> Option<String> {
    let start = rna_path.find("strips_all[\"")? + "strips_all[\"".len();
    let end = rna_path[start..].find('"')? + start;
    Some(rna_path[start..end].to_string())
}

/// Sync one action group from its pose bone (`ale_chan_sync_group` /
/// `animchan_sync_group`). `active_taken` enforces a single active group.
pub fn sync_group(elem: &mut AnimListElem, active_taken: &mut bool,
                  sync_bone_selection: bool) {
    if elem.owner_id.is_none() || !elem.owner_is_object { return; }
    if sync_bone_selection {
        if let Some(selected) = elem.bone_selected {
            elem.group_selected = selected;
        }
    }
    let do_set_active = elem.owner_is_active_object && elem.bone_is_active
        && !*active_taken;
    elem.group_active = do_set_active;
    *active_taken |= do_set_active;
}

/// Sync an F-curve's selection from its VSE strip (`ale_chan_sync_fcurve`).
/// `strip_selected` is `None` when the strip/edit data cannot be found.
pub fn sync_fcurve(elem: &mut AnimListElem, strip_selected: Option<bool>) {
    if elem.owner_id.is_none() || elem.fcurve_rna_path.is_empty() { return; }
    if !elem.owner_is_scene { return; }
    if strip_name_from_path(&elem.fcurve_rna_path).is_none() { return; }
    if let Some(selected) = strip_selected {
        elem.fcurve_selected = selected;
    }
}

/// Annotation / grease-pencil layer: selection follows active
/// (`ale_chan_sync_gplayer`, `animchan_sync_annotation_layer`,
/// `animchan_sync_greasepencil_layer`).
pub fn sync_layer(elem: &mut AnimListElem) {
    elem.layer_selected = elem.layer_active;
}

/// `ANIM_sync_data_to_animchannels` over a channel list. With the new
/// animfilter the same syncs run over the arena tree; the traversal
/// itself is recorded by the caller.
pub fn sync_data_to_animchannels(elems: &mut [AnimListElem],
                                 strip_selection: &dyn Fn(&str) -> Option<bool>,
                                 sync_bone_selection: bool) {
    let mut active_taken = false;
    for elem in elems.iter_mut() {
        match elem.kind {
            ChannelKind::Group =>
                sync_group(elem, &mut active_taken, sync_bone_selection),
            ChannelKind::Fcurve => {
                let strip = strip_name_from_path(&elem.fcurve_rna_path)
                    .and_then(|name| strip_selection(&name));
                sync_fcurve(elem, strip);
            }
            ChannelKind::GpLayer | ChannelKind::GreasePencilLayer =>
                sync_layer(elem),
            _ => {}
        }
    }
}

/// `ANIM_animdata_update`: consume per-element update flags, emitting
/// sort/handle/deps actions. Every flag is cleared (upstream asserts
/// `ale.update == 0` afterwards).
pub fn animdata_update(elems: &mut [AnimListElem]) -> Vec<DepsAction> {
    use update_flags::*;
    let mut out = Vec::new();
    for (index, elem) in elems.iter_mut().enumerate() {
        match elem.kind {
            ChannelKind::GpLayer => {
                if elem.update & ORDER != 0 {
                    out.push(DepsAction::SortAnnotationFrames { index });
                }
                if elem.update & DEPS != 0 {
                    out.extend(anim_list_elem_update(elem));
                }
                // Handles disabled for annotation layers upstream.
            }
            _ if elem.key_data == KeyDataKind::MaskLayer => {
                // Order handled by mask post-transform cleanup upstream.
                if elem.update & DEPS != 0 {
                    out.extend(anim_list_elem_update(elem));
                }
            }
            _ if elem.key_data == KeyDataKind::Fcurve => {
                if elem.update & ORDER != 0 {
                    out.push(DepsAction::SortFcurveKeys { index });
                }
                if elem.update & HANDLES != 0 {
                    out.push(DepsAction::RecalcFcurveHandles { index });
                }
                if elem.update & DEPS != 0 {
                    out.extend(anim_list_elem_update(elem));
                }
            }
            ChannelKind::AnimData | ChannelKind::NlaAction
            | ChannelKind::NlaTrack | ChannelKind::NlaCurve
            | ChannelKind::GreasePencilLayer
            | ChannelKind::GreasePencilLayerGroup
            | ChannelKind::GreasePencilDatablock => {
                if elem.update & DEPS != 0 {
                    out.extend(anim_list_elem_update(elem));
                }
            }
            _ => {} // unhandled: flags simply cleared
        }
        elem.update = 0;
    }
    out
}

/// `ANIM_animdata_freelist`: debug builds assert no pending updates.
pub fn animdata_freelist(elems: &mut Vec<AnimListElem>) -> bool {
    let clean = elems.iter().all(|e| e.update == 0);
    elems.clear();
    clean
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceKind { Graph, Action, Nla, DopeSheet, Other }

/// `ANIM_deselect_keys_in_animation_editors`: collect the distinct
/// actions visible in Graph/Action editors and deselect their keys
/// (legacy path), or subtract visible datapoint selection (new filter).
pub fn deselect_keys_in_animation_editors(
    areas: &[(SpaceKind, Vec<Option<String>>)],
    use_new_animfilter: bool,
) -> Vec<DepsAction> {
    let mut out = Vec::new();
    let mut actions: Vec<String> = Vec::new();
    for (space, area_actions) in areas {
        if !matches!(space, SpaceKind::Graph | SpaceKind::Action) { continue; }
        if use_new_animfilter {
            out.push(DepsAction::DeselectVisibleKeysNewFilter);
        } else {
            for action in area_actions.iter().flatten() {
                if !actions.contains(action) { actions.push(action.clone()); }
            }
        }
    }
    out.push(DepsAction::RestoreContext);
    if !use_new_animfilter {
        for action in actions {
            out.push(DepsAction::DeselectActionKeys { action });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_elem_update_paths() {
        let mut e = AnimListElem::new(ChannelKind::Fcurve);
        assert!(anim_list_elem_update(&e).is_empty());
        e.owner_id = Some("Cube".into());
        e.has_animdata = true;
        e.action_name = Some("CubeAction".into());
        e.key_data = KeyDataKind::Fcurve;
        e.fcurve_rna_path = "location".into();
        let out = anim_list_elem_update(&e);
        assert_eq!(out.len(), 3);
        assert!(matches!(out[2], DepsAction::RnaPropertyUpdate { .. }));
        e.kind = ChannelKind::NlaTrack;
        assert!(matches!(anim_list_elem_update(&e).last(),
            Some(DepsAction::TagIdAnimation { .. })));
    }
    #[test]
    fn group_sync_single_active() {
        let mk = || {
            let mut e = AnimListElem::new(ChannelKind::Group);
            e.owner_id = Some("Armature".into());
            e.owner_is_object = true;
            e.owner_is_active_object = true;
            e.bone_is_active = true;
            e.bone_selected = Some(true);
            e
        };
        let mut elems = vec![mk(), mk()];
        sync_data_to_animchannels(&mut elems, &|_| None, true);
        assert!(elems[0].group_active && !elems[1].group_active);
        assert!(elems.iter().all(|e| e.group_selected));
    }
    #[test]
    fn strip_sync_and_update_flags() {
        let mut e = AnimListElem::new(ChannelKind::Fcurve);
        e.owner_id = Some("Scene".into());
        e.owner_is_scene = true;
        e.key_data = KeyDataKind::Fcurve;
        e.fcurve_rna_path = "sequence_editor.strips_all[\"Strip\"].alpha".into();
        assert_eq!(strip_name_from_path(&e.fcurve_rna_path).as_deref(), Some("Strip"));
        e.update = update_flags::ORDER | update_flags::HANDLES | update_flags::DEPS;
        let mut elems = vec![e];
        sync_data_to_animchannels(&mut elems, &|_| Some(true), true);
        assert!(elems[0].fcurve_selected);
        let out = animdata_update(&mut elems);
        assert_eq!(elems[0].update, 0);
        assert!(out.iter().any(|a| matches!(a, DepsAction::SortFcurveKeys { .. })));
        assert!(animdata_freelist(&mut elems));
    }
    #[test]
    fn deselect_collects_distinct_actions() {
        let areas = vec![
            (SpaceKind::Graph, vec![Some("A".to_string()), Some("A".to_string())]),
            (SpaceKind::Nla, vec![Some("B".to_string())]),
            (SpaceKind::Action, vec![None, Some("C".to_string())]),
        ];
        let out = deselect_keys_in_animation_editors(&areas, false);
        let deselected: Vec<_> = out.iter()
            .filter(|a| matches!(a, DepsAction::DeselectActionKeys { .. })).collect();
        assert_eq!(deselected.len(), 2);
    }
}
