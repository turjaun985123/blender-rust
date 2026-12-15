//! Rust port of `source/blender/editors/animation/anim_filter_space_runtime.cc`.
//!
//! Per-space runtime state for the anim-filter channel tree: the
//! persisted per-channel UI state map, the active-channel identifier,
//! and the cached `ChannelArena` with its rebuild/reuse protocol.
//!
//! The arena and context are stand-ins; the copy, LRU-stamping and
//! cache-migration logic follow the original exactly.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_space_runtime.cc";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

/// Identifies a channel across rebuilds and file saves: owner ID
/// session UID, parent session UID and the source RNA path.
/// Zero UID = unset.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChannelIdentifier {
    pub owner_session_uid: u32,
    pub parent_session_uid: u32,
    pub source_rna_path: String,
}

impl ChannelIdentifier {
    pub fn is_default(&self) -> bool {
        self.owner_session_uid == 0
            && self.parent_session_uid == 0
            && self.source_rna_path.is_empty()
    }
}

/// Persisted UI state of one channel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationChannelUiState {
    pub is_collapsed: bool,
    /// Monotonic use stamp for trimming; negative after file load.
    pub last_used: i32,
}

/// Stand-in channel arena: enough identity to exercise the cache
/// protocol (hash, active channel, dirty marking).
#[derive(Clone, Debug, Default)]
pub struct ChannelArena {
    pub datachannel_hash: u64,
    pub channel_labels: Vec<String>,
    active: Option<ChannelIdentifier>,
    pub data_dirty: bool,
}

impl ChannelArena {
    pub fn new(datachannel_hash: u64, channel_labels: Vec<String>) -> Self {
        Self { datachannel_hash, channel_labels, active: None, data_dirty: false }
    }
    pub fn active_channel_identifier(&self) -> Option<ChannelIdentifier> {
        self.active.clone()
    }
    pub fn active_channel_identifier_set(&mut self, ident: Option<ChannelIdentifier>) {
        self.active = ident;
    }
    pub fn mark_channel_data_dirty(&mut self) {
        self.data_dirty = true;
    }
    pub fn num_channels(&self) -> usize {
        self.channel_labels.len()
    }
}

/// Stand-in for the `bContext` the build function receives.
#[derive(Clone, Copy, Debug, Default)]
pub struct BuildContext {
    pub space_type: u32,
}

/// Runtime data attached to an animation editor space.
#[derive(Clone, Debug, Default)]
pub struct AnimfilterSpaceRuntime {
    pub channel_states: HashMap<ChannelIdentifier, AnimationChannelUiState>,
    /// Next `last_used` stamp to hand out.
    pub last_used: i32,
    pub active_channel_ident: Option<ChannelIdentifier>,
    pub channel_arena: Option<ChannelArena>,
}

impl AnimfilterSpaceRuntime {
    /// Copy UI state from another space (space duplication). The
    /// arena is deliberately not shared between spaces.
    pub fn copy_ui_state_from(&mut self, other: &AnimfilterSpaceRuntime) {
        self.channel_states = other.channel_states.clone();
        self.last_used = other.last_used;
        self.active_channel_ident = other.active_channel_ident.clone();
        self.channel_arena = None;
    }

    /// Look up (creating if needed) the UI state for a channel and
    /// stamp it as most-recently used.
    pub fn channel_state_for_update(
        &mut self,
        channel_key: &ChannelIdentifier,
    ) -> &mut AnimationChannelUiState {
        let stamp = self.last_used;
        self.last_used += 1;
        let state = self.channel_states.entry(channel_key.clone()).or_default();
        state.last_used = stamp;
        state
    }

    /// The summary-tree cache protocol.
    ///
    /// `build` receives the cached arena (if any) and returns a new
    /// arena to replace it, or `None` to keep the cached one (its
    /// channel data is then marked dirty for refresh). With no cache,
    /// `build` must return an arena; the persisted active-channel
    /// identifier is seeded into it. On replacement the active
    /// channel migrates from the old arena to the new one.
    ///
    /// Panics mirror the original `BLI_assert`s: a missing arena when
    /// none was cached, and a zero datachannel hash on a new arena.
    pub fn get_summary_tree(
        &mut self,
        ctx: &BuildContext,
        build: impl FnOnce(&BuildContext, Option<&ChannelArena>) -> Option<ChannelArena>,
    ) -> &mut ChannelArena {
        let mut new_arena: Option<ChannelArena> = None;
        if let Some(cached) = &self.channel_arena {
            // Write the active channel back to the space runtime; a
            // redraw will very likely happen before saving anyway.
            self.active_channel_ident = cached.active_channel_identifier();
            new_arena = build(ctx, Some(cached));
            match &mut new_arena {
                Some(arena) => {
                    arena.active_channel_identifier_set(cached.active_channel_identifier());
                }
                None => {
                    // Reuse: structure still valid, data may be stale.
                    self.channel_arena.as_mut().unwrap().mark_channel_data_dirty();
                }
            }
        } else {
            new_arena = build(ctx, None);
            let arena = new_arena.as_mut().expect(
                "when there is no cached ChannelArena, a new one should always be built",
            );
            arena.active_channel_identifier_set(self.active_channel_ident.clone());
        }

        if let Some(arena) = new_arena {
            assert_ne!(arena.datachannel_hash, 0, "new arena must have a datachannel hash");
            self.channel_arena = Some(arena);
        }
        self.channel_arena.as_mut().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident(uid: u32) -> ChannelIdentifier {
        ChannelIdentifier {
            owner_session_uid: uid,
            parent_session_uid: 0,
            source_rna_path: "location".into(),
        }
    }

    #[test]
    fn copy_ui_state_drops_arena() {
        let mut src = AnimfilterSpaceRuntime::default();
        src.channel_state_for_update(&ident(1)).is_collapsed = true;
        src.active_channel_ident = Some(ident(1));
        src.channel_arena = Some(ChannelArena::new(7, vec!["a".into()]));

        let mut dst = AnimfilterSpaceRuntime::default();
        dst.copy_ui_state_from(&src);
        assert!(dst.channel_arena.is_none());
        assert_eq!(dst.active_channel_ident, Some(ident(1)));
        assert!(dst.channel_states[&ident(1)].is_collapsed);
        assert_eq!(dst.last_used, src.last_used);
    }

    #[test]
    fn channel_state_stamps_are_monotonic() {
        let mut rt = AnimfilterSpaceRuntime::default();
        rt.channel_state_for_update(&ident(1));
        rt.channel_state_for_update(&ident(2));
        rt.channel_state_for_update(&ident(1));
        assert_eq!(rt.channel_states[&ident(2)].last_used, 1);
        assert_eq!(rt.channel_states[&ident(1)].last_used, 2);
        assert_eq!(rt.last_used, 3);
    }

    #[test]
    fn first_build_seeds_active_channel_from_space() {
        let mut rt = AnimfilterSpaceRuntime::default();
        rt.active_channel_ident = Some(ident(5));
        let arena = rt.get_summary_tree(&BuildContext::default(), |_, cached| {
            assert!(cached.is_none());
            Some(ChannelArena::new(42, vec!["loc".into()]))
        });
        assert_eq!(arena.active_channel_identifier(), Some(ident(5)));
    }

    #[test]
    fn reuse_marks_dirty_and_writes_back_active() {
        let mut rt = AnimfilterSpaceRuntime::default();
        rt.get_summary_tree(&BuildContext::default(), |_, _| {
            Some(ChannelArena::new(1, vec![]))
        });
        rt.channel_arena.as_mut().unwrap().active_channel_identifier_set(Some(ident(9)));
        let arena = rt.get_summary_tree(&BuildContext::default(), |_, cached| {
            assert!(cached.is_some());
            None
        });
        assert!(arena.data_dirty);
        assert_eq!(rt.active_channel_ident, Some(ident(9)));
    }

    #[test]
    fn replacement_migrates_active_channel() {
        let mut rt = AnimfilterSpaceRuntime::default();
        rt.get_summary_tree(&BuildContext::default(), |_, _| {
            Some(ChannelArena::new(1, vec!["old".into()]))
        });
        rt.channel_arena.as_mut().unwrap().active_channel_identifier_set(Some(ident(3)));
        let arena = rt.get_summary_tree(&BuildContext::default(), |_, _| {
            Some(ChannelArena::new(2, vec!["new".into()]))
        });
        assert_eq!(arena.channel_labels, vec!["new"]);
        assert_eq!(arena.active_channel_identifier(), Some(ident(3)));
        assert!(!arena.data_dirty);
    }
}
