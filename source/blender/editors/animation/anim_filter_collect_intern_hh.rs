//! Rust port of `source/blender/editors/animation/anim_filter_collect_intern.hh`.
//!
//! Internal declarations shared by the channel-collection translation
//! units: the sourcing context threaded through every collector, the
//! object collector entry point, the settings-button callback, and the
//! "fake context" object queries (see `anim_filter_fake_context.cc` for
//! why the regular context system cannot be used here).
//!
//! RNA pointers, IDs and the window-manager context are stand-ins;
//! collecting and callback dispatch are real logic over them.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_collect_intern.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

/// Stand-in for an `ID *` identity (session UID in the original system).
pub type IdRef = u32;
/// Stand-in for an `Object *` identity.
pub type ObjectRef = u32;

/// Minimal channel record the collectors append to the arena. The full
/// channel model lives in the `anim_filter_channel` port; collection
/// only needs identity, label and provenance tags.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollectedChannel {
    pub label: String,
    pub owner_id: Option<IdRef>,
    pub source_rna_path: String,
    pub tags: Vec<String>,
    pub is_sentinel: bool,
}

/// Stand-in for `ChannelArena`: the sink every collector writes into.
#[derive(Clone, Debug, Default)]
pub struct ChannelArena {
    pub data_channels: Vec<CollectedChannel>,
    pub summary_labels: Vec<String>,
}

impl ChannelArena {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_data_channel(&mut self, channel: CollectedChannel) -> usize {
        self.data_channels.push(channel);
        self.data_channels.len() - 1
    }

    pub fn add_sentinel(&mut self, label: impl Into<String>, owner_id: Option<IdRef>) -> usize {
        self.add_data_channel(CollectedChannel {
            label: label.into(),
            owner_id,
            is_sentinel: true,
            ..Default::default()
        })
    }

    pub fn num_channels(&self) -> usize {
        self.data_channels.len() + self.summary_labels.len()
    }

    /// Non-sentinel channels, in collection order.
    pub fn real_channels(&self) -> impl Iterator<Item = &CollectedChannel> {
        self.data_channels.iter().filter(|c| !c.is_sentinel)
    }
}

/// Information passed around the various channel-sourcing functions.
/// Mirrors `ChannelSourcingContext`: a mutable arena plus the set of
/// IDs already visited, which prevents collecting the same animated ID
/// twice when it is reachable through several owners (object data,
/// materials, modifiers, ...).
#[derive(Debug)]
pub struct ChannelSourcingContext {
    pub arena: ChannelArena,
    pub visited_ids: HashSet<IdRef>,
}

impl ChannelSourcingContext {
    pub fn new(arena: ChannelArena) -> Self {
        Self { arena, visited_ids: HashSet::new() }
    }

    /// Mark `id` visited. Returns `true` the first time, `false` when
    /// the ID was already collected through another path.
    pub fn visit(&mut self, id: IdRef) -> bool {
        self.visited_ids.insert(id)
    }

    pub fn has_visited(&self, id: IdRef) -> bool {
        self.visited_ids.contains(&id)
    }

    pub fn visited_count(&self) -> usize {
        self.visited_ids.len()
    }
}

/// Stand-in object description for the object collector.
#[derive(Clone, Debug, Default)]
pub struct ObjectInfo {
    pub object: ObjectRef,
    pub id: IdRef,
    pub name: String,
    pub has_animdata: bool,
    pub data_id: Option<IdRef>,
    pub material_ids: Vec<IdRef>,
    pub modifier_ids: Vec<IdRef>,
}

/// Declaration of `collect_channels_for_object`: collect the object's
/// own channels plus those of its data, materials and modifier IDs,
/// honouring the visited set so shared IDs are collected once.
/// Returns the number of IDs newly visited.
pub fn collect_channels_for_object(obj: &ObjectInfo, ctx: &mut ChannelSourcingContext) -> usize {
    let mut newly = 0;
    let mut visit = |id: IdRef, label: &str, ctx: &mut ChannelSourcingContext| {
        if ctx.visit(id) {
            newly += 1;
            ctx.arena.add_data_channel(CollectedChannel {
                label: label.to_string(),
                owner_id: Some(id),
                tags: vec![format!("ANIMATED_ID:{}", obj.name)],
                ..Default::default()
            });
        }
    };
    if obj.has_animdata {
        visit(obj.id, &obj.name, ctx);
    }
    if let Some(data) = obj.data_id {
        visit(data, &format!("{} data", obj.name), ctx);
    }
    for &mat in &obj.material_ids {
        visit(mat, &format!("{} material", obj.name), ctx);
    }
    for &modifier_id in &obj.modifier_ids {
        visit(modifier_id, &format!("{} modifier target", obj.name), ctx);
    }
    newly
}

/// Setting keys understood by `setting_button_pushed`. In C++ the key
/// travels through a `void *`; here it is a typed value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelSettingKey {
    ModifiersEnabled,
    VisibleAnimEditor,
    VisibleV3d,
    Locked,
    Evaluate,
}

impl ChannelSettingKey {
    pub fn from_raw(raw: usize) -> Option<Self> {
        Some(match raw {
            0 => Self::ModifiersEnabled,
            1 => Self::VisibleAnimEditor,
            2 => Self::VisibleV3d,
            3 => Self::Locked,
            4 => Self::Evaluate,
            _ => return None,
        })
    }
    pub fn as_raw(self) -> usize {
        self as usize
    }
}

/// Recorded effect of a settings-button press. The UI execution
/// (toggling the underlying data, notifiers, undo push) belongs to the
/// tree-view layer; this declaration records the dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingButtonAction {
    pub key: ChannelSettingKey,
    pub toggle: bool,
}

/// Declaration of `setting_button_pushed(C, setting_key, arg2)`:
/// decode the raw key and produce the action to apply. An unknown key
/// is rejected instead of being cast blindly.
pub fn setting_button_pushed(raw_setting_key: usize) -> Option<SettingButtonAction> {
    ChannelSettingKey::from_raw(raw_setting_key)
        .map(|key| SettingButtonAction { key, toggle: true })
}

/// One view-layer base as seen by the fake-context queries.
#[derive(Clone, Copy, Debug, Default)]
pub struct BaseInfo {
    pub object: ObjectRef,
    pub selected: bool,
    pub visible: bool,
}

/// Stand-in for the parts of `bContext` the fake-context queries read:
/// the active view layer's bases, already synced.
#[derive(Clone, Debug, Default)]
pub struct FakeContext {
    pub bases: Vec<BaseInfo>,
}

/// Declaration of `fake_ctx_selected_objects`.
pub fn fake_ctx_selected_objects(ctx: &FakeContext) -> Vec<ObjectRef> {
    ctx.bases.iter().filter(|b| b.selected).map(|b| b.object).collect()
}

/// Declaration of `fake_ctx_visible_objects`.
pub fn fake_ctx_visible_objects(ctx: &FakeContext) -> Vec<ObjectRef> {
    ctx.bases.iter().filter(|b| b.visible).map(|b| b.object).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visited_ids_deduplicate_shared_materials() {
        let mut ctx = ChannelSourcingContext::new(ChannelArena::new());
        let a = ObjectInfo {
            object: 1, id: 10, name: "Cube".into(), has_animdata: true,
            data_id: Some(11), material_ids: vec![12], modifier_ids: vec![],
        };
        let b = ObjectInfo {
            object: 2, id: 20, name: "Suzanne".into(), has_animdata: true,
            data_id: None, material_ids: vec![12], modifier_ids: vec![13],
        };
        assert_eq!(collect_channels_for_object(&a, &mut ctx), 3);
        // Shared material 12 is not collected twice.
        assert_eq!(collect_channels_for_object(&b, &mut ctx), 2);
        assert_eq!(ctx.arena.real_channels().count(), 5);
        assert!(ctx.has_visited(12));
    }

    #[test]
    fn setting_key_round_trip_and_rejection() {
        for raw in 0..5 {
            let action = setting_button_pushed(raw).unwrap();
            assert_eq!(action.key.as_raw(), raw);
            assert!(action.toggle);
        }
        assert!(setting_button_pushed(5).is_none());
    }

    #[test]
    fn fake_context_queries_filter_bases() {
        let ctx = FakeContext { bases: vec![
            BaseInfo { object: 1, selected: true, visible: true },
            BaseInfo { object: 2, selected: false, visible: true },
            BaseInfo { object: 3, selected: false, visible: false },
        ]};
        assert_eq!(fake_ctx_selected_objects(&ctx), vec![1]);
        assert_eq!(fake_ctx_visible_objects(&ctx), vec![1, 2]);
    }
}
