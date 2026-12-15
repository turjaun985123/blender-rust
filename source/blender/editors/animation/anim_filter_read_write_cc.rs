//! Rust port of `source/blender/editors/animation/anim_filter_read_write.cc`.
//!
//! Blend-file persistence of anim-filter space runtime data: trimming
//! the channel UI-state map, converting channel identifiers to/from
//! their DNA form (owner/parent ID pointers + RNA path string), and
//! the lib-link fixups on read, including `last_used` renormalisation
//! and duplicate detection.
//!
//! `BlendWriter`/`BlendDataReader` and ID session-UID resolution are
//! stand-ins (maps); conversion, stale-entry skipping, weak-link
//! visiting and renormalisation are real logic.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_read_write.cc";
pub const ORIGINAL_LINES: u32 = 339;
pub const STATUS: &str = "written-partial: BlendWriter/BlendDataReader struct IO and ID session-UID registry are stand-in maps";

/// Maximum persisted channel states (`N` in `channel_state_trim`).
pub const CHANNEL_STATE_LIMIT: usize = 1000;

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationChannelUiState {
    pub is_collapsed: bool,
    pub last_used: i32,
}

pub type ChannelUiStateMap = HashMap<ChannelIdentifier, AnimationChannelUiState>;

/// `channel_state_trim`: keep the 1000 most recently used states.
/// A fixed limit (not relative to visible channels) so bone-by-bone
/// animation with Only-Show-Selected keeps its history.
pub fn channel_state_trim(channel_states: &mut ChannelUiStateMap) {
    if channel_states.len() <= CHANNEL_STATE_LIMIT {
        return;
    }
    let mut key_last_used: Vec<(ChannelIdentifier, i32)> = channel_states
        .iter()
        .map(|(k, v)| (k.clone(), v.last_used))
        .collect();
    // Most recently used first.
    key_last_used.sort_by(|a, b| b.1.cmp(&a.1));
    for (key, _) in key_last_used.into_iter().skip(CHANNEL_STATE_LIMIT) {
        channel_states.remove(&key);
    }
}

/// DNA form of a channel identifier: ID pointers (stand-in handles)
/// plus an owned RNA path string.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceChannelDnaIdentifier {
    pub channel_owner_id: Option<u32>,
    pub channel_parent_id: Option<u32>,
    pub source_rna_path: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceChannelDnaState {
    pub identifier: SpaceChannelDnaIdentifier,
    pub is_collapsed: bool,
    pub last_used: i32,
}

/// Stand-in ID map: session UID -> ID handle, and back.
#[derive(Clone, Debug, Default)]
pub struct IdMap {
    pub by_uid: HashMap<u32, u32>,
    pub uid_by_id: HashMap<u32, u32>,
    /// IDs that are embedded data (cannot own channel identifiers).
    pub embedded_ids: Vec<u32>,
    pub id_names: HashMap<u32, String>,
}

impl IdMap {
    pub fn lookup_uid(&self, uid: u32) -> Option<u32> {
        if uid == 0 {
            return None;
        }
        self.by_uid.get(&uid).copied()
    }
    /// `BKE_lib_libblock_session_uid_ensure`.
    pub fn ensure_session_uid(&mut self, id: u32) -> u32 {
        if let Some(uid) = self.uid_by_id.get(&id) {
            return *uid;
        }
        let uid = self.by_uid.keys().max().copied().unwrap_or(0) + 1;
        self.by_uid.insert(uid, id);
        self.uid_by_id.insert(id, uid);
        uid
    }
    pub fn is_embedded(&self, id: u32) -> bool {
        self.embedded_ids.contains(&id)
    }
}

/// Recorded writer actions.
#[derive(Clone, Debug, Default)]
pub struct BlendWriter {
    pub id_map: IdMap,
    pub written_strings: Vec<Option<String>>,
    pub written_structs: usize,
}

impl BlendWriter {
    fn write_string(&mut self, s: &Option<String>) {
        self.written_strings.push(s.clone());
    }
}

/// Convert an identifier to DNA form. Returns false when a non-zero
/// session UID no longer resolves (stale entry — do not write it).
/// The DNA struct is cleaned first, as in the original.
pub fn write_channel_identifier_data(
    writer: &mut BlendWriter,
    dna_ident: &mut SpaceChannelDnaIdentifier,
    chan_ident: Option<&ChannelIdentifier>,
) -> bool {
    dna_ident.channel_owner_id = None;
    dna_ident.channel_parent_id = None;
    dna_ident.source_rna_path = None;

    let Some(chan_ident) = chan_ident else {
        return true;
    };
    let owner_id = writer.id_map.lookup_uid(chan_ident.owner_session_uid);
    if owner_id.is_none() && chan_ident.owner_session_uid != 0 {
        return false;
    }
    let parent_id = writer.id_map.lookup_uid(chan_ident.parent_session_uid);
    if parent_id.is_none() && chan_ident.parent_session_uid != 0 {
        return false;
    }
    dna_ident.channel_owner_id = owner_id;
    dna_ident.channel_parent_id = parent_id;
    if !chan_ident.source_rna_path.is_empty() {
        dna_ident.source_rna_path = Some(chan_ident.source_rna_path.clone());
    }
    writer.write_string(&dna_ident.source_rna_path.clone());
    true
}

/// Convert the state map to a DNA list, skipping stale entries, then
/// "write" each struct. Returns the DNA list in write order.
pub fn write_channel_states(
    writer: &mut BlendWriter,
    channel_states: &ChannelUiStateMap,
) -> Vec<SpaceChannelDnaState> {
    let mut dna_states = Vec::new();
    // Deterministic order for the stand-in (the original iterates a
    // hash map); sorted by path then UIDs.
    let mut entries: Vec<(&ChannelIdentifier, &AnimationChannelUiState)> =
        channel_states.iter().collect();
    entries.sort_by(|a, b| {
        a.0.source_rna_path
            .cmp(&b.0.source_rna_path)
            .then(a.0.owner_session_uid.cmp(&b.0.owner_session_uid))
    });
    for (ident, state) in entries {
        let mut dna = SpaceChannelDnaState {
            is_collapsed: state.is_collapsed,
            last_used: state.last_used,
            ..Default::default()
        };
        if !write_channel_identifier_data(writer, &mut dna.identifier, Some(ident)) {
            continue; // Stale entry.
        }
        dna_states.push(dna);
    }
    writer.written_structs += dna_states.len();
    dna_states
}

/// `write_space_runtime_data`: states plus the active-channel
/// identifier (from the arena when present, else empty).
pub fn write_space_runtime_data(
    writer: &mut BlendWriter,
    channel_states: &ChannelUiStateMap,
    active_channel_ident: Option<&ChannelIdentifier>,
) -> (Vec<SpaceChannelDnaState>, SpaceChannelDnaIdentifier) {
    let states = write_channel_states(writer, channel_states);
    let mut active_dna = SpaceChannelDnaIdentifier::default();
    write_channel_identifier_data(writer, &mut active_dna, active_channel_ident);
    (states, active_dna)
}

/// Parse an RNA path string; unparseable paths become empty, as
/// `ParsedSourcePath::from_string(...).value_or(...)` does. The
/// stand-in accepts any non-empty path without whitespace/control.
pub fn parse_source_path(s: &str) -> String {
    if s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        String::new()
    } else {
        s.to_string()
    }
}

/// Warnings recorded during read (the original logs via CLOG).
#[derive(Clone, Debug, Default)]
pub struct ReadLog {
    pub warnings: Vec<String>,
}

/// Convert a DNA identifier back to runtime form after lib-linking.
/// Embedded owner IDs are an assertion in the original; embedded
/// parent IDs warn and are dropped. DNA pointers are cleaned up.
pub fn read_channel_identifier_data_after_liblink(
    dna_ident: &mut SpaceChannelDnaIdentifier,
    id_map: &mut IdMap,
    log: &mut ReadLog,
) -> ChannelIdentifier {
    let mut chan_ident = ChannelIdentifier::default();
    if let Some(owner) = dna_ident.channel_owner_id {
        debug_assert!(
            !id_map.is_embedded(owner),
            "ChannelIdentifier can only work on real IDs, not embedded ones"
        );
        chan_ident.owner_session_uid = id_map.ensure_session_uid(owner);
    }
    if let Some(parent) = dna_ident.channel_parent_id {
        if id_map.is_embedded(parent) {
            let name = id_map.id_names.get(&parent).cloned().unwrap_or_default();
            log.warnings.push(format!(
                "ed::animfilter::ChannelIdentifier can only work on real IDs, \
                 not embedded ones ({name})"
            ));
        } else {
            chan_ident.parent_session_uid = id_map.ensure_session_uid(parent);
        }
    }
    if let Some(path) = &dna_ident.source_rna_path {
        chan_ident.source_rna_path = parse_source_path(path);
    }
    dna_ident.channel_owner_id = None;
    dna_ident.channel_parent_id = None;
    dna_ident.source_rna_path = None;
    chan_ident
}

/// `read_channel_states_after_liblink`. `last_used` values are
/// renormalised so the maximum becomes -1, preventing overflow in
/// long-lived files; duplicates warn once with a header and are
/// dropped. With `no_ui` (`G_FILE_NO_UI`) states are freed unread.
pub fn read_channel_states_after_liblink(
    dna_states: &mut Vec<SpaceChannelDnaState>,
    id_map: &mut IdMap,
    no_ui: bool,
    log: &mut ReadLog,
) -> ChannelUiStateMap {
    let mut channel_states = ChannelUiStateMap::new();
    if dna_states.is_empty() {
        return channel_states;
    }
    if no_ui {
        dna_states.clear();
        return channel_states;
    }
    let last_used_max = dna_states.iter().map(|s| s.last_used).max().unwrap_or(0) + 1;
    let mut has_shown_warning_header = false;
    for state in dna_states.iter_mut() {
        let chan_ident =
            read_channel_identifier_data_after_liblink(&mut state.identifier, id_map, log);
        let ui_state = AnimationChannelUiState {
            is_collapsed: state.is_collapsed,
            last_used: state.last_used - last_used_max,
        };
        if channel_states.contains_key(&chan_ident) {
            if !has_shown_warning_header {
                log.warnings.push("reading animation channel UI state:".into());
                has_shown_warning_header = true;
            }
            log.warnings.push(format!(
                "  - duplicate channel [{} {}] found",
                chan_ident.owner_session_uid, chan_ident.source_rna_path
            ));
        } else {
            channel_states.insert(chan_ident, ui_state);
        }
    }
    dna_states.clear();
    channel_states
}

/// `read_space_runtime_data_after_liblink`: states plus the active
/// identifier (only stored when non-default).
pub fn read_space_runtime_data_after_liblink(
    dna_states: &mut Vec<SpaceChannelDnaState>,
    active_dna: &mut SpaceChannelDnaIdentifier,
    id_map: &mut IdMap,
    no_ui: bool,
    log: &mut ReadLog,
) -> (ChannelUiStateMap, Option<ChannelIdentifier>) {
    let states = read_channel_states_after_liblink(dna_states, id_map, no_ui, log);
    let active = read_channel_identifier_data_after_liblink(active_dna, id_map, log);
    let active = if active.is_default() { None } else { Some(active) };
    (states, active)
}

/// `space_data_foreach_id`: visit owner/parent IDs of every state and
/// of the active identifier as direct weak links.
pub fn space_data_foreach_id(
    dna_states: &[SpaceChannelDnaState],
    active_dna: &SpaceChannelDnaIdentifier,
    visit: &mut dyn FnMut(Option<u32>, &'static str),
) {
    const WEAK: &str = "IDWALK_CB_DIRECT_WEAK_LINK";
    for state in dna_states {
        visit(state.identifier.channel_owner_id, WEAK);
        visit(state.identifier.channel_parent_id, WEAK);
    }
    visit(active_dna.channel_owner_id, WEAK);
    visit(active_dna.channel_parent_id, WEAK);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident(owner: u32, path: &str) -> ChannelIdentifier {
        ChannelIdentifier {
            owner_session_uid: owner,
            parent_session_uid: 0,
            source_rna_path: path.into(),
        }
    }

    #[test]
    fn trim_keeps_most_recent_thousand() {
        let mut states = ChannelUiStateMap::new();
        for i in 0..1005 {
            states.insert(
                ident(1, &format!("path{i}")),
                AnimationChannelUiState { is_collapsed: false, last_used: i },
            );
        }
        channel_state_trim(&mut states);
        assert_eq!(states.len(), 1000);
        assert!(!states.contains_key(&ident(1, "path0")));
        assert!(states.contains_key(&ident(1, "path1004")));
    }

    #[test]
    fn write_skips_stale_and_round_trips() {
        let mut writer = BlendWriter::default();
        writer.id_map.by_uid.insert(10, 100);
        writer.id_map.uid_by_id.insert(100, 10);
        let mut states = ChannelUiStateMap::new();
        states.insert(ident(10, "location"),
                      AnimationChannelUiState { is_collapsed: true, last_used: 5 });
        states.insert(ident(99, "stale"),
                      AnimationChannelUiState { is_collapsed: false, last_used: 6 });
        let (mut dna, mut active) =
            write_space_runtime_data(&mut writer, &states, Some(&ident(10, "rotation")));
        assert_eq!(dna.len(), 1);
        assert_eq!(dna[0].identifier.channel_owner_id, Some(100));
        assert_eq!(active.source_rna_path.as_deref(), Some("rotation"));

        let mut id_map = writer.id_map.clone();
        let mut log = ReadLog::default();
        let (read_back, active_back) =
            read_space_runtime_data_after_liblink(&mut dna, &mut active, &mut id_map, false, &mut log);
        assert_eq!(read_back.len(), 1);
        let state = read_back[&ident(10, "location")];
        assert!(state.is_collapsed);
        // Renormalised: max last_used (5) becomes -1.
        assert_eq!(state.last_used, -1);
        assert_eq!(active_back, Some(ident(10, "rotation")));
        assert!(dna.is_empty());
    }

    #[test]
    fn duplicates_warn_and_no_ui_discards() {
        let dna_state = |path: &str| SpaceChannelDnaState {
            identifier: SpaceChannelDnaIdentifier {
                channel_owner_id: Some(100),
                channel_parent_id: None,
                source_rna_path: Some(path.into()),
            },
            is_collapsed: false,
            last_used: 3,
        };
        let mut id_map = IdMap::default();
        id_map.uid_by_id.insert(100, 10);
        id_map.by_uid.insert(10, 100);
        let mut log = ReadLog::default();
        let mut dna = vec![dna_state("location"), dna_state("location")];
        let states = read_channel_states_after_liblink(&mut dna, &mut id_map, false, &mut log);
        assert_eq!(states.len(), 1);
        assert_eq!(log.warnings.len(), 2);
        assert!(log.warnings[1].contains("duplicate channel"));

        let mut dna = vec![dna_state("location")];
        let states = read_channel_states_after_liblink(&mut dna, &mut id_map, true, &mut log);
        assert!(states.is_empty());
        assert!(dna.is_empty());
    }

    #[test]
    fn foreach_id_visits_weak_links() {
        let states = vec![SpaceChannelDnaState {
            identifier: SpaceChannelDnaIdentifier {
                channel_owner_id: Some(1),
                channel_parent_id: Some(2),
                source_rna_path: None,
            },
            ..Default::default()
        }];
        let active = SpaceChannelDnaIdentifier {
            channel_owner_id: Some(3),
            channel_parent_id: None,
            source_rna_path: None,
        };
        let mut visited = Vec::new();
        space_data_foreach_id(&states, &active, &mut |id, kind| {
            assert_eq!(kind, "IDWALK_CB_DIRECT_WEAK_LINK");
            visited.push(id);
        });
        assert_eq!(visited, vec![Some(1), Some(2), Some(3), None]);
    }
}
