//! Rust port of `main_invariants.cc`: after edits, propagate node-tree
//! changes (window-manager notifiers + depsgraph tags) and dynamic
//! override changes so the rest of the system observes a consistent Main.
//!
//! The notifier/tag *decisions* are implemented exactly; actually posting
//! to the window manager, tagging the depsgraph, recomputing which trees
//! changed (`BKE_ntree_update`) and applying dynamic overrides are
//! subsystem effects, returned here as data for the caller to apply.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/main_invariants.cc";
pub const ORIGINAL_LINES: usize = 112;
pub const STATUS: &str = "written-partial: WM notifier posting, depsgraph tagging, BKE_ntree_update change detection and dynamic-override application are returned as effect data instead of being performed; all decision logic is implemented";

/// ID type codes (`MAKE_ID2`) for the owners this file distinguishes.
pub mod id_type {
    pub const fn make_id2(c: u8, d: u8) -> u16 {
        ((d as u16) << 8) | (c as u16)
    }
    pub const ID_MA: u16 = make_id2(b'M', b'A');
    pub const ID_LA: u16 = make_id2(b'L', b'A');
    pub const ID_WO: u16 = make_id2(b'W', b'O');
    pub const ID_NT: u16 = make_id2(b'N', b'T');
    pub const ID_OV: u16 = make_id2(b'O', b'V');
}

/// Node tree types (`DNA_node_types.h`).
pub mod ntree_type {
    pub const NTREE_SHADER: i16 = 0;
    pub const NTREE_COMPOSIT: i16 = 1;
    pub const NTREE_TEXTURE: i16 = 2;
    pub const NTREE_GEOMETRY: i16 = 3;
}

pub const GEO_NODE_ASSET_TOOL: i32 = 1 << 0;

/// Window-manager notifier categories/actions (`WM_types.hh`).
pub mod notifier {
    pub const NC_SCENE: u32 = 5 << 24;
    pub const NC_OBJECT: u32 = 6 << 24;
    pub const NC_MATERIAL: u32 = 7 << 24;
    pub const NC_TEXTURE: u32 = 8 << 24;
    pub const NC_LAMP: u32 = 9 << 24;
    pub const NC_WORLD: u32 = 14 << 24;
    pub const NC_NODE: u32 = 18 << 24;
    pub const ND_NODE_ASSET_DATA: u32 = 1 << 16;
    pub const ND_NODES: u32 = 5 << 16;
    pub const ND_COMPO_RESULT: u32 = 13 << 16;
    pub const ND_MODIFIER: u32 = 24 << 16;
    pub const ND_SHADING: u32 = 30 << 16;
    pub const ND_LIGHTING: u32 = 40 << 16;
    pub const ND_WORLD: u32 = 92 << 16;
    pub const NA_EDITED: u32 = 1;
}

/// Depsgraph recalc tags (`DNA_ID.h`).
pub mod recalc {
    pub const ID_RECALC_SYNC_TO_EVAL: u32 = 1 << 13;
    pub const ID_RECALC_NTREE_OUTPUT: u32 = 1 << 25;
}

pub type IdHandle = u64;

/// A data-block as far as invariant propagation cares.
#[derive(Clone, Debug, PartialEq)]
pub struct IdInfo {
    pub handle: IdHandle,
    pub id_type: u16,
    pub name: String,
}

/// A node tree plus the change state `BKE_ntree_update` would report.
/// `changed` / `output_changed` are inputs here because detecting them
/// needs the full node system.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeTreeInfo {
    pub handle: IdHandle,
    pub owner: IdHandle,
    pub tree_type: i16,
    pub changed: bool,
    pub output_changed: bool,
    /// Geometry-node asset traits flag; `GEO_NODE_ASSET_TOOL` matters.
    pub geometry_asset_flag: i32,
}

/// Minimal Main view: the IDs, their node trees, and dynamic overrides.
#[derive(Clone, Debug, Default)]
pub struct MainView {
    pub ids: Vec<IdInfo>,
    pub node_trees: Vec<NodeTreeInfo>,
    /// Handles of dynamic-override IDs present in this Main.
    pub dynamic_overrides: Vec<IdHandle>,
}

impl MainView {
    fn id(&self, handle: IdHandle) -> Option<&IdInfo> {
        self.ids.iter().find(|id| id.handle == handle)
    }
}

/// One window-manager notifier to post. `reference` is `None` where the
/// original deliberately passes a null ID (compositor scene notifiers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notifier {
    pub code: u32,
    pub reference: Option<IdHandle>,
}

/// One depsgraph tag to apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DegTag {
    pub id: IdHandle,
    pub recalc: u32,
}

/// Everything `BKE_main_ensure_invariants` would cause, as data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InvariantEffects {
    pub notifiers: Vec<Notifier>,
    pub deg_tags: Vec<DegTag>,
    /// Dynamic overrides to update: `None` means "all" (no modified list
    /// was given), `Some(list)` the filtered modified ones.
    pub dynamic_overrides_to_update: Option<Vec<IdHandle>>,
}

/// Notifiers for one changed tree, mirroring
/// `send_notifiers_after_node_tree_change`.
fn notifiers_after_tree_change(
    main: &MainView,
    tree: &NodeTreeInfo,
    out: &mut Vec<Notifier>,
) {
    use notifier::*;
    let owner = main.id(tree.owner);
    out.push(Notifier {
        code: NC_NODE | NA_EDITED,
        reference: Some(tree.owner),
    });
    match tree.tree_type {
        ntree_type::NTREE_SHADER => {
            if let Some(owner) = owner {
                let code = match owner.id_type {
                    id_type::ID_MA => Some(NC_MATERIAL | ND_SHADING),
                    id_type::ID_LA => Some(NC_LAMP | ND_LIGHTING),
                    id_type::ID_WO => Some(NC_WORLD | ND_WORLD),
                    _ => None,
                };
                if let Some(code) = code {
                    out.push(Notifier { code, reference: Some(tree.owner) });
                }
            }
        }
        ntree_type::NTREE_COMPOSIT => {
            // Scene notifiers must carry no reference, or the window
            // manager drops them when the edited scene is not active.
            out.push(Notifier { code: NC_SCENE | ND_NODES, reference: None });
            out.push(Notifier { code: NC_SCENE | ND_COMPO_RESULT, reference: None });
        }
        ntree_type::NTREE_TEXTURE => {
            out.push(Notifier {
                code: NC_TEXTURE | ND_NODES,
                reference: Some(tree.owner),
            });
        }
        ntree_type::NTREE_GEOMETRY => {
            out.push(Notifier {
                code: NC_OBJECT | ND_MODIFIER,
                reference: Some(tree.owner),
            });
            if tree.geometry_asset_flag & GEO_NODE_ASSET_TOOL != 0 {
                out.push(Notifier {
                    code: NC_NODE | ND_NODE_ASSET_DATA,
                    reference: Some(tree.owner),
                });
            }
        }
        _ => {}
    }
}

/// `propagate_node_tree_changes`: when a modified-ID list is given, only
/// node trees among those IDs are considered; otherwise all trees are.
fn propagate_node_tree_changes(
    main: &MainView,
    modified_ids: Option<&[IdHandle]>,
    effects: &mut InvariantEffects,
) {
    for tree in &main.node_trees {
        if let Some(modified) = modified_ids {
            // Only trees that are themselves in the modified list, matching
            // the original filtering on ID_NT.
            let listed = modified.iter().any(|&h| {
                h == tree.handle
                    && main.id(h).map(|id| id.id_type) == Some(id_type::ID_NT)
            });
            if !listed {
                continue;
            }
        }
        if tree.changed {
            notifiers_after_tree_change(main, tree, &mut effects.notifiers);
            effects.deg_tags.push(DegTag {
                id: tree.handle,
                recalc: recalc::ID_RECALC_SYNC_TO_EVAL,
            });
        }
        if tree.output_changed {
            effects.deg_tags.push(DegTag {
                id: tree.handle,
                recalc: recalc::ID_RECALC_NTREE_OUTPUT,
            });
        }
    }
}

/// `propagate_dynamic_override_changes`.
fn propagate_dynamic_override_changes(
    main: &MainView,
    modified_ids: Option<&[IdHandle]>,
    effects: &mut InvariantEffects,
) {
    effects.dynamic_overrides_to_update = modified_ids.map(|modified| {
        modified
            .iter()
            .copied()
            .filter(|&h| {
                main.id(h).map(|id| id.id_type) == Some(id_type::ID_OV)
                    && main.dynamic_overrides.contains(&h)
            })
            .collect()
    });
}

/// `BKE_main_ensure_invariants(Main, optional modified IDs)`.
pub fn ensure_invariants(
    main: &MainView,
    modified_ids: Option<&[IdHandle]>,
) -> InvariantEffects {
    let mut effects = InvariantEffects::default();
    propagate_node_tree_changes(main, modified_ids, &mut effects);
    propagate_dynamic_override_changes(main, modified_ids, &mut effects);
    effects
}

/// `BKE_main_ensure_invariants(Main, single modified ID)`.
pub fn ensure_invariants_for_id(main: &MainView, modified_id: IdHandle) -> InvariantEffects {
    ensure_invariants(main, Some(&[modified_id]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_with(tree_type: i16, owner_type: u16) -> MainView {
        MainView {
            ids: vec![
                IdInfo { handle: 1, id_type: owner_type, name: "Owner".into() },
                IdInfo { handle: 2, id_type: id_type::ID_NT, name: "Tree".into() },
            ],
            node_trees: vec![NodeTreeInfo {
                handle: 2,
                owner: 1,
                tree_type,
                changed: true,
                output_changed: false,
                geometry_asset_flag: 0,
            }],
            dynamic_overrides: vec![],
        }
    }

    #[test]
    fn shader_tree_notifies_by_owner_type() {
        use notifier::*;
        for (owner_type, expected) in [
            (id_type::ID_MA, NC_MATERIAL | ND_SHADING),
            (id_type::ID_LA, NC_LAMP | ND_LIGHTING),
            (id_type::ID_WO, NC_WORLD | ND_WORLD),
        ] {
            let main = main_with(ntree_type::NTREE_SHADER, owner_type);
            let fx = ensure_invariants(&main, None);
            assert_eq!(fx.notifiers.len(), 2);
            assert_eq!(fx.notifiers[0].code, NC_NODE | NA_EDITED);
            assert_eq!(fx.notifiers[1], Notifier { code: expected, reference: Some(1) });
            assert_eq!(
                fx.deg_tags,
                vec![DegTag { id: 2, recalc: recalc::ID_RECALC_SYNC_TO_EVAL }]
            );
        }
    }

    #[test]
    fn compositor_notifiers_have_no_reference() {
        let main = main_with(ntree_type::NTREE_COMPOSIT, id_type::ID_MA);
        let fx = ensure_invariants(&main, None);
        assert_eq!(fx.notifiers.len(), 3);
        assert!(fx.notifiers[1].reference.is_none());
        assert!(fx.notifiers[2].reference.is_none());
    }

    #[test]
    fn geometry_tool_tree_reregisters_operators() {
        let mut main = main_with(ntree_type::NTREE_GEOMETRY, id_type::ID_NT);
        main.node_trees[0].geometry_asset_flag = GEO_NODE_ASSET_TOOL;
        let fx = ensure_invariants(&main, None);
        assert_eq!(fx.notifiers.len(), 3);
        assert_eq!(
            fx.notifiers[2].code,
            notifier::NC_NODE | notifier::ND_NODE_ASSET_DATA
        );
    }

    #[test]
    fn modified_list_filters_trees_and_overrides() {
        let mut main = main_with(ntree_type::NTREE_TEXTURE, id_type::ID_MA);
        main.ids.push(IdInfo { handle: 3, id_type: id_type::ID_OV, name: "Ov".into() });
        main.dynamic_overrides.push(3);
        // Owner modified, but the tree itself is not listed: no tree work.
        let fx = ensure_invariants_for_id(&main, 1);
        assert!(fx.notifiers.is_empty() && fx.deg_tags.is_empty());
        assert_eq!(fx.dynamic_overrides_to_update, Some(vec![]));
        // Tree and override listed.
        let fx = ensure_invariants(&main, Some(&[2, 3]));
        assert_eq!(fx.notifiers.len(), 2);
        assert_eq!(fx.dynamic_overrides_to_update, Some(vec![3]));
        // No list: all overrides.
        let fx = ensure_invariants(&main, None);
        assert_eq!(fx.dynamic_overrides_to_update, None);
    }

    #[test]
    fn output_change_only_tags_output() {
        let mut main = main_with(ntree_type::NTREE_SHADER, id_type::ID_MA);
        main.node_trees[0].changed = false;
        main.node_trees[0].output_changed = true;
        let fx = ensure_invariants(&main, None);
        assert!(fx.notifiers.is_empty());
        assert_eq!(
            fx.deg_tags,
            vec![DegTag { id: 2, recalc: recalc::ID_RECALC_NTREE_OUTPUT }]
        );
    }
}
