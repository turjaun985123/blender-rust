//! Physics relation queries: collision/effector relations built
//! during relation building and read back during evaluation.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/DEG_depsgraph_physics.hh";
pub const ORIGINAL_LINES: usize = 60;
pub const STATUS: &str = "written-partial: DNA Collection/Object/ModifierData and ListBase storage omitted; relation storage, filtering and force-field skipping modelled on local types";

/// Collision flavour, values verified against the header enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PhysicsCollisionType {
    Collision = 0,
    SmokeCollision = 1,
    DynamicBrush = 2,
}
pub const PHYSICS_COLLISION_NUM: i32 = 3;

impl PhysicsCollisionType {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Collision),
            1 => Some(Self::SmokeCollision),
            2 => Some(Self::DynamicBrush),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectorRelation {
    pub effector_object: u64,
    pub weight: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollisionRelation {
    pub collider_object: u64,
    pub modifier_type: u32,
    pub kind: PhysicsCollisionType,
}

/// Per-collection relation lists as built by the relations builder.
/// `collection: None` is the whole-scene list.
#[derive(Clone, Debug, Default)]
pub struct PhysicsRelations {
    pub effectors: Vec<(Option<u64>, EffectorRelation)>,
    pub collisions: Vec<(Option<u64>, CollisionRelation)>,
}

#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub physics: PhysicsRelations,
}

/// Effector relations for a collection (or the whole scene).
pub fn get_effector_relations(
    depsgraph: &Depsgraph,
    collection: Option<u64>,
) -> Vec<EffectorRelation> {
    depsgraph
        .physics
        .effectors
        .iter()
        .filter(|(c, _)| *c == collection)
        .map(|(_, r)| *r)
        .collect()
}

/// Collision relations for a collection, restricted to one modifier
/// type (the upstream key includes the modifier type).
pub fn get_collision_relations(
    depsgraph: &Depsgraph,
    collection: Option<u64>,
    modifier_type: u32,
) -> Vec<CollisionRelation> {
    depsgraph
        .physics
        .collisions
        .iter()
        .filter(|(c, r)| *c == collection && r.modifier_type == modifier_type)
        .map(|(_, r)| *r)
        .collect()
}

/// Candidate collider object plus the modifier asking about it.
#[derive(Clone, Copy, Debug)]
pub struct CollobjCandidate {
    pub object: u64,
    pub modifier_type: u32,
    pub has_collision_modifier: bool,
}

/// Build collision relations: keep candidates the filter accepts.
/// The default filter mirrors the usual "has collision modifier"
/// check when the caller passes `None`.
pub fn add_collision_relations(
    relations: &mut PhysicsRelations,
    collection: Option<u64>,
    modifier_type: u32,
    candidates: &[CollobjCandidate],
    filter: Option<&dyn Fn(&CollobjCandidate) -> bool>,
    kind: PhysicsCollisionType,
) -> usize {
    let mut added = 0;
    for cand in candidates {
        let accepted = match filter {
            Some(f) => f(cand),
            None => cand.has_collision_modifier,
        };
        if accepted {
            relations.collisions.push((
                collection,
                CollisionRelation {
                    collider_object: cand.object,
                    modifier_type,
                    kind,
                },
            ));
            added += 1;
        }
    }
    added
}

/// Effector weights snapshot: per-forcefield weights plus absorption.
#[derive(Clone, Debug, Default)]
pub struct EffectorWeights {
    /// (forcefield object, weight) pairs in scene order.
    pub weights: Vec<(u64, f32)>,
    pub absorption: f32,
}

/// Build force-field relations, skipping `skip_forcefield` (object
/// id, -1 for none) and optionally adding an absorption relation
/// (object 0 sentinel) when absorption is enabled and non-zero.
pub fn add_forcefield_relations(
    relations: &mut PhysicsRelations,
    collection: Option<u64>,
    weights: &EffectorWeights,
    add_absorption: bool,
    skip_forcefield: i64,
) -> usize {
    let mut added = 0;
    for &(object, weight) in &weights.weights {
        if weight == 0.0 || object as i64 == skip_forcefield {
            continue;
        }
        relations.effectors.push((
            collection,
            EffectorRelation { effector_object: object, weight: (weight * 1000.0) as i32 },
        ));
        added += 1;
    }
    if add_absorption && weights.absorption != 0.0 {
        relations.effectors.push((
            collection,
            EffectorRelation {
                effector_object: 0,
                weight: (weights.absorption * 1000.0) as i32,
            },
        ));
        added += 1;
    }
    added
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collision_type_values() {
        assert_eq!(PhysicsCollisionType::Collision as i32, 0);
        assert_eq!(PhysicsCollisionType::SmokeCollision as i32, 1);
        assert_eq!(PhysicsCollisionType::DynamicBrush as i32, 2);
        assert_eq!(PhysicsCollisionType::from_i32(3), None);
        assert_eq!(PHYSICS_COLLISION_NUM, 3);
    }

    #[test]
    fn collision_build_and_query() {
        let mut rel = PhysicsRelations::default();
        let cands = [
            CollobjCandidate { object: 1, modifier_type: 10, has_collision_modifier: true },
            CollobjCandidate { object: 2, modifier_type: 10, has_collision_modifier: false },
        ];
        assert_eq!(
            add_collision_relations(&mut rel, Some(5), 10, &cands, None, PhysicsCollisionType::Collision),
            1
        );
        let dg = Depsgraph { physics: rel };
        assert_eq!(get_collision_relations(&dg, Some(5), 10).len(), 1);
        assert!(get_collision_relations(&dg, Some(5), 11).is_empty());
        assert!(get_collision_relations(&dg, None, 10).is_empty());
    }

    #[test]
    fn forcefield_skip_and_absorption() {
        let mut rel = PhysicsRelations::default();
        let weights = EffectorWeights {
            weights: vec![(1, 1.0), (2, 0.0), (3, 0.5)],
            absorption: 0.25,
        };
        assert_eq!(add_forcefield_relations(&mut rel, None, &weights, true, 1), 2);
        let dg = Depsgraph { physics: rel };
        let eff = get_effector_relations(&dg, None);
        assert_eq!(eff.len(), 2);
        assert!(eff.iter().any(|r| r.effector_object == 3));
    }
}
