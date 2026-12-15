//! Public entry point for refreshing evaluated light-linking runtime
//! data on an object. The receiver lists themselves live on the
//! evaluated object; this module models that state and the refresh.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/DEG_depsgraph_light_linking.hh";
pub const ORIGINAL_LINES: usize = 22;
pub const STATUS: &str = "written-partial: actual DNA Object/light-linking collection traversal omitted (no DNA subsystem in a self-contained file); refresh semantics modelled on local receiver lists";

use std::collections::BTreeSet;

/// One light-linking receiver entry: an object (by id) and whether it
/// receives light from the owner (`true`) or is excluded (`false`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Receiver {
    pub object_id: u64,
    pub receives: bool,
}

/// Runtime light-linking state stored on an evaluated object.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LightLinkingRuntime {
    pub receivers: BTreeSet<Receiver>,
    pub shadow_blockers: BTreeSet<Receiver>,
    /// Bumped on every refresh so consumers can detect stale data.
    pub generation: u64,
}

impl LightLinkingRuntime {
    pub fn is_linked(&self) -> bool {
        !self.receivers.is_empty() || !self.shadow_blockers.is_empty()
    }
    pub fn receives_from(&self, object_id: u64) -> Option<bool> {
        self.receivers.iter().find(|r| r.object_id == object_id).map(|r| r.receives)
    }
}

/// Evaluated object carrying the runtime data being refreshed.
#[derive(Clone, Debug, Default)]
pub struct ObjectEval {
    pub id: u64,
    pub light_linking: LightLinkingRuntime,
}

/// What the depsgraph knows about an object's linking collections:
/// the resolved receiver/shadow sets from the original data.
#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub resolved: std::collections::HashMap<u64, (BTreeSet<Receiver>, BTreeSet<Receiver>)>,
}

/// Refresh runtime light-linking data on the evaluated object from
/// the depsgraph's resolved collections. Objects without linking
/// data end up with empty (cleared) runtime state.
pub fn eval_runtime_data(depsgraph: &Depsgraph, object_eval: &mut ObjectEval) {
    let generation = object_eval.light_linking.generation.wrapping_add(1);
    match depsgraph.resolved.get(&object_eval.id) {
        Some((receivers, blockers)) => {
            object_eval.light_linking.receivers = receivers.clone();
            object_eval.light_linking.shadow_blockers = blockers.clone();
        }
        None => {
            object_eval.light_linking.receivers.clear();
            object_eval.light_linking.shadow_blockers.clear();
        }
    }
    object_eval.light_linking.generation = generation;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_copies_resolved_sets() {
        let mut dg = Depsgraph::default();
        dg.resolved.insert(
            7,
            (
                [Receiver { object_id: 1, receives: true }].into_iter().collect(),
                [Receiver { object_id: 2, receives: false }].into_iter().collect(),
            ),
        );
        let mut ob = ObjectEval { id: 7, ..Default::default() };
        eval_runtime_data(&dg, &mut ob);
        assert!(ob.light_linking.is_linked());
        assert_eq!(ob.light_linking.receives_from(1), Some(true));
        assert_eq!(ob.light_linking.receives_from(9), None);
        assert_eq!(ob.light_linking.generation, 1);
    }

    #[test]
    fn refresh_clears_unlinked_object() {
        let dg = Depsgraph::default();
        let mut ob = ObjectEval { id: 3, ..Default::default() };
        ob.light_linking.receivers.insert(Receiver { object_id: 1, receives: true });
        eval_runtime_data(&dg, &mut ob);
        assert!(!ob.light_linking.is_linked());
    }
}
