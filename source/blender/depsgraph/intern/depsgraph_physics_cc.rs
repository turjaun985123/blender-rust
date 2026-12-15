//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_physics.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_physics.cc";
pub const ORIGINAL_LINES: usize = 317;
pub const STATUS: &str = "written-partial: effector/collision list creation and subframe recursion supplied by caller callbacks; relations emitted as data";

use std::collections::HashMap;

pub type ObjectId = u64;
pub type CollectionId = u64;

pub mod modifier_type {
    pub const COLLISION: u32 = 23;
    pub const DYNAMIC_PAINT: u32 = 40;
    pub const FLUID: u32 = 56;
}
pub mod pfield {
    pub const SHAPE_SURFACE: i32 = 2;
    pub const SHAPE_POINTS: i32 = 3;
    pub const GUIDE: i32 = 5;
    pub const FLUIDFLOW: i32 = 13;
    pub const VISIBILITY: i32 = 1 << 13;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PhysicsCollisionType {
    Collision = 0,
    SmokeCollision = 1,
    DynamicBrush = 2,
}
impl PhysicsCollisionType {
    pub const NUM: usize = 3;
}
pub fn modifier_to_collision_type(modifier_type: u32) -> Option<PhysicsCollisionType> {
    match modifier_type {
        modifier_type::COLLISION => Some(PhysicsCollisionType::Collision),
        modifier_type::FLUID => Some(PhysicsCollisionType::SmokeCollision),
        modifier_type::DYNAMIC_PAINT => Some(PhysicsCollisionType::DynamicBrush),
        _ => None,
    }
}

/// Null-safe ID extraction, generic over the wrapped value.
pub fn object_id_safe<T>(object: Option<&T>, id_of: impl Fn(&T) -> u64) -> Option<u64> {
    object.map(id_of)
}

#[derive(Debug, Clone, PartialEq)]
pub struct EffectorRelation {
    pub object: ObjectId,
    pub forcefield: i32,
    pub shape: i32,
    pub flag: i32,
    pub has_particle_system: bool,
    pub fluid_source: Option<ObjectId>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionRelation {
    pub object: ObjectId,
}

/// Cached physics relation lists on the graph. `None` as a collection key
/// means "not bound to a specific collection" and is a valid key.
#[derive(Debug, Default, Clone)]
pub struct PhysicsRelationCache {
    effector: Option<HashMap<Option<CollectionId>, Vec<EffectorRelation>>>,
    collision: [Option<HashMap<Option<CollectionId>, Vec<CollisionRelation>>>; 3],
}
impl PhysicsRelationCache {
    pub fn new() -> Self { Self::default() }

    pub fn get_effector_relations(
        &self,
        collection: Option<CollectionId>,
    ) -> Option<&[EffectorRelation]> {
        self.effector.as_ref()?.get(&collection).map(|v| v.as_slice())
    }
    pub fn get_collision_relations(
        &self,
        collection: Option<CollectionId>,
        modifier_type: u32,
    ) -> Option<&[CollisionRelation]> {
        let ty = modifier_to_collision_type(modifier_type)?;
        self.collision[ty as usize].as_ref()?.get(&collection).map(|v| v.as_slice())
    }
    /// Build (once) and return the effector list for a collection.
    pub fn build_effector_relations<F>(
        &mut self,
        collection: Option<CollectionId>,
        create: F,
    ) -> &[EffectorRelation]
    where F: FnOnce() -> Vec<EffectorRelation> {
        let hash = self.effector.get_or_insert_with(HashMap::new);
        hash.entry(collection).or_insert_with(create)
    }
    pub fn build_collision_relations<F>(
        &mut self,
        collection: Option<CollectionId>,
        modifier_type: u32,
        create: F,
    ) -> Option<&[CollisionRelation]>
    where F: FnOnce() -> Vec<CollisionRelation> {
        let ty = modifier_to_collision_type(modifier_type)?;
        let hash = self.collision[ty as usize].get_or_insert_with(HashMap::new);
        Some(hash.entry(collection).or_insert_with(create))
    }
    pub fn clear_physics_relations(&mut self) {
        self.effector = None;
        self.collision = [None, None, None];
    }
    pub fn is_cleared(&self) -> bool {
        self.effector.is_none() && self.collision.iter().all(|c| c.is_none())
    }
}

/// Object component a point-cache relation points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectComponent {
    Transform,
    Geometry,
    EvalPose,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointCacheRelation {
    pub object: ObjectId,
    pub component: ObjectComponent,
    pub name: String,
}

/// Flags tracking which components were already related per object, so
/// recursive expansion does not add duplicates.
pub mod collision_component_flag {
    pub const NONE: u8 = 0;
    pub const TRANSFORM: u8 = 1 << 0;
    pub const GEOMETRY: u8 = 1 << 1;
    pub const EVAL_POSE: u8 = 1 << 2;
}

/// One object reached by subframe recursion: whether its mesh updates and
/// whether it is an armature (pose relation needed).
#[derive(Debug, Clone, Copy)]
pub struct SubframeObject {
    pub object: ObjectId,
    pub update_mesh: bool,
    pub is_armature: bool,
}

/// Collision relations for `object` against every collider in the list.
/// Dynamic paint expands each collider recursively (parents/references)
/// via `expand`, deduplicating per object/component; other modifier
/// types relate transform+geometry directly. `filter` may veto colliders.
pub fn add_collision_relations<F, E>(
    object: ObjectId,
    relations: &[CollisionRelation],
    modifier_type: u32,
    name: &str,
    filter: F,
    expand: E,
) -> Vec<PointCacheRelation>
where
    F: Fn(ObjectId) -> bool,
    E: Fn(ObjectId) -> Vec<SubframeObject>,
{
    let use_recursive_parents = modifier_type == modifier_type::DYNAMIC_PAINT;
    let mut out = Vec::new();
    let mut seen: HashMap<ObjectId, u8> = HashMap::new();
    for relation in relations {
        let other = relation.object;
        if other == object || !filter(other) {
            continue;
        }
        if use_recursive_parents {
            for sub in expand(other) {
                let flags = seen.entry(sub.object).or_insert(collision_component_flag::NONE);
                let mut push = |flag: u8, component: ObjectComponent, out: &mut Vec<PointCacheRelation>| {
                    if *flags & flag == 0 {
                        *flags |= flag;
                        out.push(PointCacheRelation {
                            object: sub.object,
                            component,
                            name: name.to_string(),
                        });
                    }
                };
                push(collision_component_flag::TRANSFORM, ObjectComponent::Transform, &mut out);
                if sub.update_mesh {
                    push(collision_component_flag::GEOMETRY, ObjectComponent::Geometry, &mut out);
                }
                if sub.is_armature {
                    push(collision_component_flag::EVAL_POSE, ObjectComponent::EvalPose, &mut out);
                }
            }
            continue;
        }
        out.push(PointCacheRelation {
            object: other, component: ObjectComponent::Transform, name: name.to_string(),
        });
        out.push(PointCacheRelation {
            object: other, component: ObjectComponent::Geometry, name: name.to_string(),
        });
    }
    out
}

/// Force-field relations. Returns the relations plus whether absorption
/// additionally needs collision relations (visibility-flagged fields).
pub fn add_forcefield_relations(
    object: ObjectId,
    relations: &[EffectorRelation],
    add_absorption: bool,
    skip_forcefield: i32,
    name: &str,
) -> (Vec<PointCacheRelation>, bool) {
    let mut out = Vec::new();
    let mut needs_absorption_collision = false;
    for relation in relations {
        if relation.object == object || relation.forcefield == skip_forcefield {
            continue;
        }
        out.push(PointCacheRelation {
            object: relation.object,
            component: ObjectComponent::Transform,
            name: name.to_string(),
        });
        if relation.has_particle_system
            || relation.shape == pfield::SHAPE_SURFACE
            || relation.shape == pfield::SHAPE_POINTS
            || relation.forcefield == pfield::GUIDE
        {
            out.push(PointCacheRelation {
                object: relation.object,
                component: ObjectComponent::Geometry,
                name: name.to_string(),
            });
        }
        if relation.forcefield == pfield::FLUIDFLOW {
            if let Some(source) = relation.fluid_source {
                for component in [ObjectComponent::Transform, ObjectComponent::Geometry] {
                    out.push(PointCacheRelation {
                        object: source,
                        component,
                        name: "Fluid Force Domain".to_string(),
                    });
                }
            }
        }
        if add_absorption && relation.flag & pfield::VISIBILITY != 0 {
            needs_absorption_collision = true;
        }
    }
    (out, needs_absorption_collision)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modifier_mapping_and_cache() {
        assert_eq!(modifier_to_collision_type(23), Some(PhysicsCollisionType::Collision));
        assert_eq!(modifier_to_collision_type(56), Some(PhysicsCollisionType::SmokeCollision));
        assert_eq!(modifier_to_collision_type(40), Some(PhysicsCollisionType::DynamicBrush));
        assert_eq!(modifier_to_collision_type(1), None);
        let mut cache = PhysicsRelationCache::new();
        assert!(cache.get_effector_relations(None).is_none());
        cache.build_effector_relations(None, Vec::new);
        assert_eq!(cache.get_effector_relations(None).unwrap().len(), 0);
        cache.clear_physics_relations();
        assert!(cache.is_cleared());
    }
    #[test]
    fn collision_relations_skip_self_and_filter() {
        let relations = vec![
            CollisionRelation { object: 1 },
            CollisionRelation { object: 2 },
            CollisionRelation { object: 3 },
        ];
        let out = add_collision_relations(
            1, &relations, modifier_type::COLLISION, "Collision",
            |o| o != 3, |_| Vec::new(),
        );
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|r| r.object == 2));
    }
    #[test]
    fn dynamic_paint_recursion_dedupes() {
        let relations = vec![CollisionRelation { object: 2 }, CollisionRelation { object: 3 }];
        let expand = |o: u64| vec![
            SubframeObject { object: o, update_mesh: true, is_armature: false },
            SubframeObject { object: 9, update_mesh: false, is_armature: true },
        ];
        let out = add_collision_relations(
            1, &relations, modifier_type::DYNAMIC_PAINT, "DP", |_| true, expand,
        );
        // Object 9 reached twice: transform+pose only once.
        assert_eq!(out.iter().filter(|r| r.object == 9).count(), 2);
    }
    #[test]
    fn forcefield_geometry_rules() {
        let relations = vec![EffectorRelation {
            object: 2, forcefield: pfield::GUIDE, shape: 0, flag: pfield::VISIBILITY,
            has_particle_system: false, fluid_source: None,
        }];
        let (out, absorption) = add_forcefield_relations(1, &relations, true, -1, "FF");
        assert_eq!(out.len(), 2);
        assert!(absorption);
    }
}
