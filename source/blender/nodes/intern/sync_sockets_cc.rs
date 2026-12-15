//! Rust port of `source/blender/nodes/intern/sync_sockets.cc`: synchronizing bundle/closure node sockets with linked signatures.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/sync_sockets.cc";
pub const ORIGINAL_LINES: u32 = 816;
pub const STATUS: &str = "written-partial: signature gathering via trace_values and editor context/cache represented by caller-supplied linked signatures and cache map";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SocketKey { pub tree: u64, pub node: usize, pub index: usize, pub is_input: bool }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureItem {
    pub key: String,
    pub socket_type: i32,
    pub structure_type: i32,
}
impl SignatureItem {
    pub fn new(key: &str, socket_type: i32) -> Self {
        Self { key: key.to_string(), socket_type, structure_type: 0 }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BundleSignature { pub items: Vec<SignatureItem> }
impl BundleSignature {
    pub fn set_auto_structure_types(&mut self) {
        for item in &mut self.items { item.structure_type = AUTO_STRUCTURE; }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClosureSignature {
    pub inputs: Vec<SignatureItem>,
    pub outputs: Vec<SignatureItem>,
}
impl ClosureSignature {
    pub fn set_auto_structure_types(&mut self) {
        for item in self.inputs.iter_mut().chain(self.outputs.iter_mut()) {
            item.structure_type = AUTO_STRUCTURE;
        }
    }
}
pub const AUTO_STRUCTURE: i32 = -1;

fn merge_items(lists: &[Vec<SignatureItem>]) -> Option<Vec<SignatureItem>> {
    let mut merged: Vec<SignatureItem> = Vec::new();
    for list in lists {
        for item in list {
            match merged.iter().find(|i| i.key == item.key) {
                Some(existing) if existing.socket_type != item.socket_type =>
                    return None,
                Some(_) => {}
                None => merged.push(item.clone()),
            }
        }
    }
    Some(merged)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedItem<S> {
    pub signature: S,
    pub is_signature_definition: bool,
    pub socket: SocketKey,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedBundleSignatures { pub items: Vec<LinkedItem<BundleSignature>> }
impl LinkedBundleSignatures {
    pub fn has_type_definition(&self) -> bool {
        self.items.iter().any(|i| i.is_signature_definition)
    }
    pub fn get_merged_signature(&self) -> Option<BundleSignature> {
        let lists: Vec<Vec<SignatureItem>> = self.items.iter()
            .map(|i| i.signature.items.clone()).collect();
        merge_items(&lists).map(|items| BundleSignature { items })
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedClosureSignatures { pub items: Vec<LinkedItem<ClosureSignature>> }
impl LinkedClosureSignatures {
    pub fn has_type_definition(&self) -> bool {
        self.items.iter().any(|i| i.is_signature_definition)
    }
    pub fn get_merged_signature(&self) -> Option<ClosureSignature> {
        let inputs: Vec<Vec<SignatureItem>> = self.items.iter()
            .map(|i| i.signature.inputs.clone()).collect();
        let outputs: Vec<Vec<SignatureItem>> = self.items.iter()
            .map(|i| i.signature.outputs.clone()).collect();
        Some(ClosureSignature { inputs: merge_items(&inputs)?,
                                outputs: merge_items(&outputs)? })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeSyncState { Synced, CanBeSynced, NoSyncSource, ConflictingSyncSources }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BundleSyncState {
    pub state: NodeSyncState,
    pub source_signature: Option<BundleSignature>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosureSyncState {
    pub state: NodeSyncState,
    pub source_signature: Option<ClosureSignature>,
}

fn bundle_sync_state(linked: &LinkedBundleSignatures,
                     current: &BundleSignature) -> BundleSyncState {
    if linked.items.is_empty() {
        return BundleSyncState { state: NodeSyncState::NoSyncSource,
                                 source_signature: None };
    }
    let Some(mut merged) = linked.get_merged_signature() else {
        return BundleSyncState { state: NodeSyncState::ConflictingSyncSources,
                                 source_signature: None };
    };
    if !linked.has_type_definition() { merged.set_auto_structure_types(); }
    if merged != *current {
        BundleSyncState { state: NodeSyncState::CanBeSynced,
                          source_signature: Some(merged) }
    } else {
        BundleSyncState { state: NodeSyncState::Synced, source_signature: None }
    }
}
fn closure_sync_state(linked: &LinkedClosureSignatures,
                      current: &ClosureSignature,
                      auto_structure: bool) -> ClosureSyncState {
    if linked.items.is_empty() {
        return ClosureSyncState { state: NodeSyncState::NoSyncSource,
                                  source_signature: None };
    }
    let Some(mut merged) = linked.get_merged_signature() else {
        return ClosureSyncState { state: NodeSyncState::ConflictingSyncSources,
                                  source_signature: None };
    };
    if auto_structure && !linked.has_type_definition() {
        merged.set_auto_structure_types();
    }
    if merged != *current {
        ClosureSyncState { state: NodeSyncState::CanBeSynced,
                           source_signature: Some(merged) }
    } else {
        ClosureSyncState { state: NodeSyncState::Synced, source_signature: None }
    }
}
/// Separate Bundle: signature comes from linked bundle origins.
pub fn get_sync_state_separate_bundle(linked: &LinkedBundleSignatures,
                                      current: &BundleSignature) -> BundleSyncState {
    bundle_sync_state(linked, current)
}
/// Combine Bundle: signature comes from linked bundle targets, or from a
/// registered bundle type when the node has one.
pub fn get_sync_state_combine_bundle(linked: &LinkedBundleSignatures,
                                     current: &BundleSignature) -> BundleSyncState {
    bundle_sync_state(linked, current)
}
pub fn expected_combine_signatures(registered: Option<BundleSignature>,
                                   linked: LinkedBundleSignatures,
                                   socket: SocketKey) -> LinkedBundleSignatures {
    match registered {
        Some(signature) => LinkedBundleSignatures { items: vec![LinkedItem {
            signature, is_signature_definition: true, socket }] },
        None => linked,
    }
}
/// Closure Output: signature from linked closure targets.
pub fn get_sync_state_closure_output(linked: &LinkedClosureSignatures,
                                     current: &ClosureSignature) -> ClosureSyncState {
    closure_sync_state(linked, current, true)
}
/// Evaluate Closure: signature from linked closure origins.
pub fn get_sync_state_evaluate_closure(linked: &LinkedClosureSignatures,
                                       current: &ClosureSignature) -> ClosureSyncState {
    closure_sync_state(linked, current, true)
}
/// Closure to List: like evaluate, without auto structure types.
pub fn get_sync_state_closure_to_list(linked: &LinkedClosureSignatures,
                                      current: &ClosureSignature) -> ClosureSyncState {
    closure_sync_state(linked, current, false)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketItem {
    pub name: String,
    pub identifier: i32,
    pub socket_type: i32,
    pub structure_type: i32,
}
/// Rebuild items from a signature, preserving identifiers of items whose
/// name survives (so existing links stay attached).
pub fn sync_items(old_items: &[SocketItem], signature: &[SignatureItem],
                  next_identifier: &mut i32) -> Vec<SocketItem> {
    let old_identifiers: HashMap<&str, i32> = old_items.iter()
        .map(|i| (i.name.as_str(), i.identifier)).collect();
    signature.iter().map(|item| {
        let identifier = match old_identifiers.get(item.key.as_str()) {
            Some(id) => *id,
            None => { let id = *next_identifier; *next_identifier += 1; id }
        };
        SocketItem { name: item.key.clone(), identifier,
                     socket_type: item.socket_type,
                     structure_type: item.structure_type }
    }).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportKind { Info, Warning }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report { pub kind: ReportKind, pub message: String }

fn bundle_report(state: NodeSyncState) -> Option<Report> {
    match state {
        NodeSyncState::Synced | NodeSyncState::CanBeSynced => None,
        NodeSyncState::NoSyncSource => Some(Report { kind: ReportKind::Info,
            message: "No bundle signature found".into() }),
        NodeSyncState::ConflictingSyncSources => Some(Report {
            kind: ReportKind::Info,
            message: "Found conflicting bundle signatures".into() }),
    }
}
fn closure_report(state: NodeSyncState, conflicting_is_warning: bool) -> Option<Report> {
    match state {
        NodeSyncState::Synced | NodeSyncState::CanBeSynced => None,
        NodeSyncState::NoSyncSource => Some(Report { kind: ReportKind::Info,
            message: "No closure signature found".into() }),
        NodeSyncState::ConflictingSyncSources => Some(Report {
            kind: if conflicting_is_warning { ReportKind::Warning }
                  else { ReportKind::Info },
            message: "Found conflicting closure signatures".into() }),
    }
}

/// Sync a Separate/Combine Bundle node's items. Returns a report when no
/// sync happened, and whether the node property was tagged for update.
pub fn sync_sockets_bundle(items: &mut Vec<SocketItem>,
                           next_identifier: &mut i32,
                           sync_state: &BundleSyncState) -> Option<Report> {
    if let Some(report) = bundle_report(sync_state.state) {
        return Some(report);
    }
    if sync_state.state == NodeSyncState::CanBeSynced {
        if let Some(signature) = &sync_state.source_signature {
            *items = sync_items(items, &signature.items, next_identifier);
        }
    }
    None
}
/// Sync Evaluate Closure / Closure zone input+output items.
pub fn sync_sockets_closure_items(input_items: &mut Vec<SocketItem>,
                                  output_items: &mut Vec<SocketItem>,
                                  next_identifier: &mut i32,
                                  sync_state: &ClosureSyncState)
    -> Option<Report> {
    if let Some(report) = closure_report(sync_state.state, false) {
        return Some(report);
    }
    if sync_state.state == NodeSyncState::CanBeSynced {
        if let Some(signature) = &sync_state.source_signature {
            *input_items = sync_items(input_items, &signature.inputs, next_identifier);
            *output_items = sync_items(output_items, &signature.outputs, next_identifier);
        }
    }
    None
}
/// Sync Closure to List items (conflicts are warnings here).
pub fn sync_sockets_closure_to_list(items: &mut Vec<SocketItem>,
                                    next_identifier: &mut i32,
                                    sync_state: &ClosureSyncState)
    -> Option<Report> {
    if let Some(report) = closure_report(sync_state.state, true) {
        return Some(report);
    }
    if sync_state.state == NodeSyncState::CanBeSynced {
        if let Some(signature) = &sync_state.source_signature {
            // The list node mirrors closure outputs as its items.
            *items = sync_items(items, &signature.outputs, next_identifier);
        }
    }
    None
}

fn diff_items(old: &[SignatureItem], new: &[SignatureItem])
    -> (Vec<String>, Vec<String>, Vec<String>, bool) {
    let mut added = Vec::new();
    let mut changed = Vec::new();
    let mut order_changed = false;
    for (new_i, new_item) in new.iter().enumerate() {
        match old.iter().position(|i| i.key == new_item.key) {
            None => added.push(new_item.key.clone()),
            Some(old_i) => {
                if old[old_i] != *new_item { changed.push(new_item.key.clone()); }
                if old_i != new_i { order_changed = true; }
            }
        }
    }
    let removed: Vec<String> = old.iter()
        .filter(|i| !new.iter().any(|n| n.key == i.key))
        .map(|i| i.key.clone()).collect();
    (added, removed, changed, order_changed)
}
pub fn get_bundle_sync_tooltip(old: &BundleSignature, new: &BundleSignature) -> String {
    let (added, removed, changed, order) = diff_items(&old.items, &new.items);
    let mut out = String::new();
    if !added.is_empty() {
        out += &format!("\u{2022} Add: {}\n", added.join(", "));
    }
    if !removed.is_empty() {
        out += &format!("\u{2022} Remove: {}\n", removed.join(", "));
    }
    if !changed.is_empty() {
        out += &format!("\u{2022} Change: {}\n", changed.join(", "));
    }
    if order { out += "\u{2022} Reorder"; }
    out += "\nUpdate based on linked bundle signature";
    out
}
pub fn get_closure_sync_tooltip(old: &ClosureSignature, new: &ClosureSignature) -> String {
    let mut out = String::new();
    for (label, old_items, new_items) in [
        ("Inputs", &old.inputs, &new.inputs),
        ("Outputs", &old.outputs, &new.outputs)] {
        let (added, removed, changed, order) = diff_items(old_items, new_items);
        if !added.is_empty() {
            out += &format!("\u{2022} Add {label}: {}\n", added.join(", "));
        }
        if !removed.is_empty() {
            out += &format!("\u{2022} Remove {label}: {}\n", removed.join(", "));
        }
        if !changed.is_empty() {
            out += &format!("\u{2022} Change {label}: {}\n", changed.join(", "));
        }
        if order { out += &format!("\u{2022} Reorder {label}\n"); }
    }
    out += "\nUpdate based on linked closure signature";
    out
}

/// Which sync operation a node type maps to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncOperation {
    EvaluateClosure, SeparateBundle, CombineBundle,
    ClosureZone, ClosureToList, None,
}
pub fn sync_operation_for(idname: &str) -> SyncOperation {
    match idname {
        "NodeEvaluateClosure" => SyncOperation::EvaluateClosure,
        "NodeSeparateBundle" => SyncOperation::SeparateBundle,
        "NodeCombineBundle" => SyncOperation::CombineBundle,
        "NodeClosureInput" | "NodeClosureOutput" => SyncOperation::ClosureZone,
        "GeometryNodeClosureToList" => SyncOperation::ClosureToList,
        _ => SyncOperation::None,
    }
}
/// Description (tooltip) for the sync operator, empty when nothing to sync.
pub fn sync_node_description(idname: &str,
                             bundle: Option<(&BundleSignature, &BundleSignature)>,
                             closure: Option<(&ClosureSignature, &ClosureSignature)>)
    -> String {
    match sync_operation_for(idname) {
        SyncOperation::SeparateBundle | SyncOperation::CombineBundle =>
            bundle.map(|(old, new)| get_bundle_sync_tooltip(old, new))
                .unwrap_or_default(),
        SyncOperation::EvaluateClosure | SyncOperation::ClosureZone
        | SyncOperation::ClosureToList =>
            closure.map(|(old, new)| get_closure_sync_tooltip(old, new))
                .unwrap_or_default(),
        SyncOperation::None => String::new(),
    }
}
/// Cached can-sync check keyed by node identifier.
pub fn node_can_sync_sockets(cache: &mut HashMap<i32, bool>, node_identifier: i32,
                             has_source_signature: bool) -> bool {
    *cache.entry(node_identifier).or_insert(has_source_signature)
}
pub fn node_can_sync_cache_clear(cache: &mut HashMap<i32, bool>) {
    cache.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sig(items: &[(&str, i32)]) -> BundleSignature {
        BundleSignature { items: items.iter()
            .map(|(k, t)| SignatureItem::new(k, *t)).collect() }
    }
    #[test] fn states_and_sync() {
        let current = sig(&[("a", 0)]);
        let linked = LinkedBundleSignatures { items: vec![LinkedItem {
            signature: sig(&[("a", 0), ("b", 6)]),
            is_signature_definition: true,
            socket: SocketKey { tree: 1, node: 0, index: 0, is_input: true } }] };
        let state = get_sync_state_separate_bundle(&linked, &current);
        assert_eq!(state.state, NodeSyncState::CanBeSynced);
        let mut items = vec![SocketItem { name: "a".into(), identifier: 7,
            socket_type: 0, structure_type: 0 }];
        let mut next = 8;
        assert!(sync_sockets_bundle(&mut items, &mut next, &state).is_none());
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].identifier, 7); // preserved
        assert_eq!(items[1].identifier, 8);
        let tooltip = get_bundle_sync_tooltip(&current, &sig(&[("a", 0), ("b", 6)]));
        assert!(tooltip.contains("Add: b"));
        assert_eq!(get_sync_state_separate_bundle(
            &LinkedBundleSignatures::default(), &current).state,
            NodeSyncState::NoSyncSource);
    }
}
