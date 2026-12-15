//! Rig node construction: pose init/cleanup/done, per-bone
//! operations, pose constraints, and IK / spline-IK solver nodes
//! (one per chain root).

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_nodes_rig.cc";
pub const ORIGINAL_LINES: usize = 302;
pub const STATUS: &str = "written-partial: BKE pose evaluation callbacks, pose rebuild and IK root finding modelled as descriptors; node construction and solver deduplication implemented";

// Constraint types (DNA_constraint_types.h, verified values below
// are the ones this file branches on).
pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 3;
pub const CONSTRAINT_TYPE_SPLINEIK: i32 = 22;

#[derive(Clone, Debug, Default)]
pub struct ConstraintDesc {
    pub constraint_type: i32,
    /// Chain root bone for IK constraints, if found.
    pub ik_root_bone: Option<String>,
    /// IDs referenced by the constraint.
    pub referenced_ids: Vec<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct PoseChannelDesc {
    pub name: String,
    pub has_bbone: bool,
    pub has_id_properties: bool,
    pub constraints: Vec<ConstraintDesc>,
    pub custom_shape_object: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct RigObjectDesc {
    pub id: u64,
    pub armature_id: u64,
    pub pose_exists: bool,
    pub pose_needs_recalc: bool,
    pub channels: Vec<PoseChannelDesc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationNode {
    pub owner_id: u64,
    pub component_type: String,
    pub component_name: String,
    pub opcode: String,
    pub name_tag: i32,
    pub is_entry: bool,
    pub is_exit: bool,
}

#[derive(Clone, Debug, Default)]
pub struct RigBuilder {
    pub operations: Vec<OperationNode>,
    pub built_objects: Vec<u64>,
    pub built_idproperties: Vec<String>,
    pub pose_rebuilt: bool,
    pub bone_indices_ensured: bool,
}

impl RigBuilder {
    pub fn has_operation(
        &self,
        owner: u64,
        component_type: &str,
        component_name: &str,
        opcode: &str,
    ) -> bool {
        self.operations.iter().any(|op| {
            op.owner_id == owner
                && op.component_type == component_type
                && op.component_name == component_name
                && op.opcode == opcode
        })
    }

    fn add_operation(
        &mut self,
        owner: u64,
        component_type: &str,
        component_name: &str,
        opcode: &str,
        name_tag: i32,
    ) -> usize {
        if let Some(existing) = self.operations.iter().position(|op| {
            op.owner_id == owner
                && op.component_type == component_type
                && op.component_name == component_name
                && op.opcode == opcode
                && op.name_tag == name_tag
        }) {
            return existing;
        }
        self.operations.push(OperationNode {
            owner_id: owner,
            component_type: component_type.to_string(),
            component_name: component_name.to_string(),
            opcode: opcode.to_string(),
            name_tag,
            is_entry: false,
            is_exit: false,
        });
        self.operations.len() - 1
    }

    pub fn build_pose_constraints(
        &mut self,
        object: &RigObjectDesc,
        pchan: &PoseChannelDesc,
        pchan_index: i32,
    ) {
        for constraint in &pchan.constraints {
            for &referenced in &constraint.referenced_ids {
                self.built_objects.push(referenced);
            }
        }
        self.add_operation(object.id, "BONE", &pchan.name, "BONE_CONSTRAINTS", pchan_index);
    }

    pub fn build_ik_pose(
        &mut self,
        object: &RigObjectDesc,
        _pchan: &PoseChannelDesc,
        constraint: &ConstraintDesc,
    ) {
        let Some(root) = &constraint.ik_root_bone else {
            return;
        };
        if self.has_operation(object.id, "EVAL_POSE", root, "POSE_IK_SOLVER") {
            return;
        }
        let root_index = object
            .channels
            .iter()
            .position(|c| &c.name == root)
            .expect("IK root must be a pose channel") as i32;
        self.add_operation(object.id, "EVAL_POSE", root, "POSE_IK_SOLVER", root_index);
    }

    pub fn build_splineik_pose(
        &mut self,
        object: &RigObjectDesc,
        _pchan: &PoseChannelDesc,
        constraint: &ConstraintDesc,
    ) {
        let Some(root) = &constraint.ik_root_bone else {
            return;
        };
        if self.has_operation(object.id, "EVAL_POSE", root, "POSE_SPLINE_IK_SOLVER") {
            return;
        }
        let root_index = object
            .channels
            .iter()
            .position(|c| &c.name == root)
            .expect("spline IK root must be a pose channel") as i32;
        self.add_operation(object.id, "EVAL_POSE", root, "POSE_SPLINE_IK_SOLVER", root_index);
    }

    pub fn build_rig(&mut self, object: &RigObjectDesc) {
        // Armature datablock first.
        self.built_objects.push(object.armature_id);
        if !object.pose_exists || object.pose_needs_recalc {
            self.pose_rebuilt = true;
        } else {
            self.bone_indices_ensured = true;
        }

        let init = self.add_operation(object.id, "EVAL_POSE", "", "POSE_INIT", -1);
        self.operations[init].is_entry = true;
        self.add_operation(object.id, "EVAL_POSE", "", "POSE_INIT_IK", -1);
        self.add_operation(object.id, "EVAL_POSE", "", "POSE_CLEANUP", -1);
        let done = self.add_operation(object.id, "EVAL_POSE", "", "POSE_DONE", -1);
        self.operations[done].is_exit = true;

        for (index, pchan) in object.channels.iter().enumerate() {
            let index = index as i32;
            let local = self.add_operation(object.id, "BONE", &pchan.name, "BONE_LOCAL", index);
            self.operations[local].is_entry = true;
            self.add_operation(object.id, "BONE", &pchan.name, "BONE_VISIBILITY", index);
            self.add_operation(object.id, "BONE", &pchan.name, "BONE_POSE_PARENT", index);
            self.add_operation(object.id, "BONE", &pchan.name, "BONE_READY", index);
            let bone_done =
                self.add_operation(object.id, "BONE", &pchan.name, "BONE_DONE", index);
            let mut exit_op = bone_done;
            if pchan.has_bbone {
                exit_op =
                    self.add_operation(object.id, "BONE", &pchan.name, "BONE_SEGMENTS", index);
            }
            self.operations[exit_op].is_exit = true;

            if pchan.has_id_properties {
                self.built_idproperties.push(pchan.name.clone());
                self.add_operation(object.id, "PARAMETERS", "", "PARAMETERS_EVAL", index);
            }
            if !pchan.constraints.is_empty() {
                self.build_pose_constraints(object, pchan, index);
            }
            for constraint in &pchan.constraints {
                match constraint.constraint_type {
                    CONSTRAINT_TYPE_KINEMATIC => self.build_ik_pose(object, pchan, constraint),
                    CONSTRAINT_TYPE_SPLINEIK => {
                        self.build_splineik_pose(object, pchan, constraint)
                    }
                    _ => {}
                }
            }
            if let Some(custom) = pchan.custom_shape_object {
                self.built_objects.push(custom);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rig() -> RigObjectDesc {
        RigObjectDesc {
            id: 10,
            armature_id: 11,
            pose_exists: true,
            pose_needs_recalc: false,
            channels: vec![
                PoseChannelDesc { name: "root".into(), ..Default::default() },
                PoseChannelDesc {
                    name: "spine".into(),
                    has_bbone: true,
                    has_id_properties: true,
                    constraints: vec![
                        ConstraintDesc {
                            constraint_type: CONSTRAINT_TYPE_KINEMATIC,
                            ik_root_bone: Some("root".into()),
                            referenced_ids: vec![99],
                        },
                        ConstraintDesc {
                            constraint_type: CONSTRAINT_TYPE_KINEMATIC,
                            ik_root_bone: Some("root".into()),
                            referenced_ids: vec![],
                        },
                    ],
                    custom_shape_object: Some(42),
                },
            ],
        }
    }

    #[test]
    fn rig_builds_pose_and_bone_operations() {
        let mut b = RigBuilder::default();
        b.build_rig(&rig());
        assert!(b.bone_indices_ensured);
        assert!(!b.pose_rebuilt);
        for opcode in ["POSE_INIT", "POSE_INIT_IK", "POSE_CLEANUP", "POSE_DONE"] {
            assert!(b.has_operation(10, "EVAL_POSE", "", opcode), "{opcode}");
        }
        for opcode in
            ["BONE_LOCAL", "BONE_VISIBILITY", "BONE_POSE_PARENT", "BONE_READY", "BONE_DONE"]
        {
            assert!(b.has_operation(10, "BONE", "spine", opcode), "{opcode}");
        }
        assert!(b.has_operation(10, "BONE", "spine", "BONE_SEGMENTS"));
        assert!(!b.has_operation(10, "BONE", "root", "BONE_SEGMENTS"));
        assert!(b.has_operation(10, "BONE", "spine", "BONE_CONSTRAINTS"));
        // Custom shape and constraint target pulled in.
        assert!(b.built_objects.contains(&42));
        assert!(b.built_objects.contains(&99));
        assert!(b.built_objects.contains(&11));
    }

    #[test]
    fn ik_solver_deduplicated_per_root() {
        let mut b = RigBuilder::default();
        b.build_rig(&rig());
        let solvers = b
            .operations
            .iter()
            .filter(|op| op.opcode == "POSE_IK_SOLVER")
            .count();
        assert_eq!(solvers, 1);
    }

    #[test]
    fn missing_pose_triggers_rebuild() {
        let mut object = rig();
        object.pose_exists = false;
        let mut b = RigBuilder::default();
        b.build_rig(&object);
        assert!(b.pose_rebuilt);
    }

    #[test]
    fn entry_exit_marking() {
        let mut b = RigBuilder::default();
        b.build_rig(&rig());
        let init = b.operations.iter().find(|op| op.opcode == "POSE_INIT").unwrap();
        assert!(init.is_entry);
        let done = b.operations.iter().find(|op| op.opcode == "POSE_DONE").unwrap();
        assert!(done.is_exit);
        // B-Bone segments is the exit when present.
        let segments = b.operations.iter().find(|op| op.opcode == "BONE_SEGMENTS").unwrap();
        assert!(segments.is_exit);
    }
}
