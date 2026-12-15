//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_physics.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_physics.hh";
pub const ORIGINAL_LINES: usize = 30;
pub const STATUS: &str = "written";

pub type GraphId = u64;
pub type CollectionId = u64;
pub type ObjectId = u64;

/// Which physics system a collision relation belongs to. Values verified
/// against the public physics header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PhysicsCollisionType {
    Collision = 0,
    SmokeCollision = 1,
    DynamicBrush = 2,
}
impl PhysicsCollisionType {
    pub const NUM: usize = 3;
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Collision),
            1 => Some(Self::SmokeCollision),
            2 => Some(Self::DynamicBrush),
            _ => None,
        }
    }
}

/// One effector (force field) influencing a simulated object.
#[derive(Debug, Clone, PartialEq)]
pub struct EffectorRelation {
    pub effector: ObjectId,
    pub weight: f32,
    pub falloff: f32,
}
/// One collision object a simulation must collide with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollisionRelation {
    pub collider: ObjectId,
    pub collision_type: PhysicsCollisionType,
}

/// Physics relations cached on the graph, keyed by collection when the
/// simulation draws effectors/colliders from a specific collection.
#[derive(Debug, Default, Clone)]
pub struct PhysicsRelations {
    pub effectors: Vec<(Option<CollectionId>, EffectorRelation)>,
    pub colliders: Vec<(Option<CollectionId>, CollisionRelation)>,
}
impl PhysicsRelations {
    pub fn build_effector_relations(
        &self,
        collection: Option<CollectionId>,
    ) -> Vec<EffectorRelation> {
        self.effectors.iter()
            .filter(|(c, _)| *c == collection)
            .map(|(_, r)| r.clone())
            .collect()
    }
    pub fn build_collision_relations(
        &self,
        collection: Option<CollectionId>,
        collision_type: PhysicsCollisionType,
    ) -> Vec<CollisionRelation> {
        self.colliders.iter()
            .filter(|(c, r)| *c == collection && r.collision_type == collision_type)
            .map(|(_, r)| r.clone())
            .collect()
    }
    pub fn clear_physics_relations(&mut self) {
        self.effectors.clear();
        self.colliders.clear();
    }
    pub fn is_empty(&self) -> bool {
        self.effectors.is_empty() && self.colliders.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_by_collection_and_type() {
        let mut p = PhysicsRelations::default();
        p.effectors.push((Some(1), EffectorRelation { effector: 9, weight: 1.0, falloff: 0.0 }));
        p.effectors.push((None, EffectorRelation { effector: 8, weight: 0.5, falloff: 0.0 }));
        p.colliders.push((Some(1), CollisionRelation {
            collider: 7, collision_type: PhysicsCollisionType::SmokeCollision }));
        assert_eq!(p.build_effector_relations(Some(1)).len(), 1);
        assert_eq!(p.build_collision_relations(Some(1), PhysicsCollisionType::Collision).len(), 0);
        assert_eq!(PhysicsCollisionType::from_index(2), Some(PhysicsCollisionType::DynamicBrush));
        assert_eq!(PhysicsCollisionType::from_index(3), None);
        p.clear_physics_relations();
        assert!(p.is_empty());
    }
}
