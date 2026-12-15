//! Rig relation building: IK and spline-IK solver wiring, overlapping
//! IK chains, and the per-bone pose operation chain.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/deg_builder_relations_rig.cc";
pub const ORIGINAL_LINES: usize = 481;
pub const STATUS: &str =
    "written-partial: armature IK root finding, animated-property check, constraint ID walk and B-Bone handle lookup are caller-supplied descriptors";

use std::collections::{HashMap, HashSet};

/// Constants verified in DNA headers / depsgraph_relation.hh.
pub const CONSTRAINT_DISABLE: u32 = 1 << 2;
pub const CONSTRAINT_IK_TIP: u32 = 1 << 0;
pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 3;
pub const CONSTRAINT_TYPE_ROTLIKE: i32 = 8;
pub const CONSTRAINT_TYPE_LOCLIKE: i32 = 9;
pub const CONSTRAINT_TYPE_SIZELIKE: i32 = 10;
pub const CONSTRAINT_TYPE_SPLINEIK: i32 = 22;
pub const CONSTRAINT_TYPE_TRANSLIKE: i32 = 23;
pub const IKSOLVER_ITASC: i32 = 1;
pub const POSE_DONE: u32 = 1 << 10;
pub const BBONE_ADD_PARENT_END_ROLL: u32 = 1 << 0;
pub const DAG_EVAL_NEED_CURVE_PATH: u32 = 1 << 0;
pub const CD_MASK_MDEFORMVERT: u64 = 1 << 2;
pub const OB_MESH: i32 = 1;
pub const OB_LATTICE: i32 = 22;
pub const OB_ARMATURE: i32 = 25;
pub const RELATION_FLAG_GODMODE: u32 = 1 << 4;
pub const RELATION_CHECK_BEFORE_ADD: u32 = 1 << 5;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub id: u64,
    pub component: &'static str,
    pub subdata: String,
    pub operation: Option<&'static str>,
}
impl Key {
    pub fn component(id: u64, component: &'static str) -> Self {
        Self { id, component, subdata: String::new(), operation: None }
    }
    pub fn operation(id: u64, component: &'static str, operation: &'static str) -> Self {
        Self { id, component, subdata: String::new(), operation: Some(operation) }
    }
    pub fn bone(id: u64, bone: &str, operation: &'static str) -> Self {
        Self { id, component: "BONE", subdata: bone.to_string(),
               operation: Some(operation) }
    }
    pub fn pose_named(id: u64, name: &str, operation: &'static str) -> Self {
        Self { id, component: "EVAL_POSE", subdata: name.to_string(),
               operation: Some(operation) }
    }
}

/// Bone name -> set of IK chain roots influencing it.
#[derive(Clone, Debug, Default)]
pub struct RootPChanMap {
    map: HashMap<String, HashSet<String>>,
}
impl RootPChanMap {
    pub fn add_bone(&mut self, bone: &str, root: &str) {
        self.map.entry(bone.to_string()).or_default().insert(root.to_string());
    }
    pub fn has_common_root(&self, bone1: &str, bone2: &str) -> bool {
        match (self.map.get(bone1), self.map.get(bone2)) {
            (Some(a), Some(b)) => !a.is_disjoint(b),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TargetRef {
    pub object_id: u64,
    pub object_type: i32,
    pub subtarget: String,
}

#[derive(Clone, Debug)]
pub struct Constraint {
    pub name: String,
    pub constraint_type: i32,
    pub flag: u32,
    // IK data
    pub ik_flag: u32,
    pub rootbone: i32,
    pub target: Option<TargetRef>,
    pub pole_target: Option<TargetRef>,
    pub pole_subtarget: String,
    pub ik_root_bone: Option<String>,
    pub any_property_animated: bool,
    // Spline-IK data
    pub chainlen: i32,
    pub spline_root_bone: Option<String>,
}
impl Default for Constraint {
    fn default() -> Self {
        Self { name: String::new(), constraint_type: 0, flag: 0, ik_flag: 0,
               rootbone: 0, target: None, pole_target: None,
               pole_subtarget: String::new(), ik_root_bone: None,
               any_property_animated: false, chainlen: 0, spline_root_bone: None }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PoseChannel {
    pub name: String,
    pub parent: Option<String>,
    pub flag: u32,
    pub constraints: Vec<Constraint>,
    pub has_properties: bool,
    pub has_system_properties: bool,
    pub has_bbone: bool,
    pub bbone_flag: u32,
    pub bbone_prev_handle: Option<String>,
    pub bbone_next_handle: Option<String>,
    pub prev_handle_has_bbone_segments: bool,
    pub custom_object: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct RigObject {
    pub id: u64,
    pub armature_id: u64,
    pub ik_solver: i32,
    pub pose_channels: Vec<PoseChannel>,
}
impl RigObject {
    pub fn channel(&self, name: &str) -> Option<&PoseChannel> {
        self.pose_channels.iter().find(|c| c.name == name)
    }
    fn parent_of(&self, name: &str) -> Option<String> {
        self.channel(name).and_then(|c| c.parent.clone())
    }
}

pub trait RigRelationBuilder {
    fn add_relation(&mut self, from: Key, to: Key, description: &str, flags: u32);
    fn add_customdata_mask(&mut self, object: u64, mask: u64);
    fn add_special_eval_flag(&mut self, id: u64, flag: u32);
    fn build_armature(&mut self, armature_id: u64);
    fn build_idproperties(&mut self, present: bool);
    fn build_object(&mut self, object: u64);
    fn add_visibility_relation(&mut self, id_from: u64, id_to: u64);
    fn walk_constraint_ids(&mut self, bone: &str);
    fn build_constraints(&mut self, object_id: u64, bone: &str);
}

pub struct RelationBuilder<B> { pub inner: B }
impl<B: RigRelationBuilder> RelationBuilder<B> {
    pub fn new(inner: B) -> Self { Self { inner } }
    fn rel(&mut self, from: Key, to: Key, description: &str) {
        self.inner.add_relation(from, to, description, 0);
    }
    fn rel_flags(&mut self, from: Key, to: Key, description: &str, flags: u32) {
        self.inner.add_relation(from, to, description, flags);
    }

    fn ik_target_relations(&mut self, object: &RigObject, con: &Constraint,
                           target: &TargetRef, subtarget: &str,
                           target_dependent_key: &Key, init_ik_key: &Key,
                           root_map: &mut RootPChanMap, root_name: &str,
                           register_self_target: bool) {
        if target.object_id != object.id {
            self.rel(Key::component(target.object_id, "TRANSFORM"),
                     target_dependent_key.clone(), &con.name);
            self.rel_flags(Key::component(target.object_id, "COPY_ON_EVAL"),
                           init_ik_key.clone(),
                           "IK Target Copy-on-Eval -> Init IK Tree",
                           RELATION_CHECK_BEFORE_ADD);
        }
        if target.object_type == OB_ARMATURE && !subtarget.is_empty() {
            self.rel(Key::bone(target.object_id, subtarget, "BONE_DONE"),
                     target_dependent_key.clone(), &con.name);
        } else if !subtarget.is_empty()
            && matches!(target.object_type, OB_MESH | OB_LATTICE)
        {
            self.rel(Key::component(target.object_id, "GEOMETRY"),
                     target_dependent_key.clone(), &con.name);
            self.inner.add_customdata_mask(target.object_id, CD_MASK_MDEFORMVERT);
        }
        if register_self_target && target.object_id == object.id
            && !subtarget.is_empty()
        {
            root_map.add_bone(subtarget, root_name);
        }
    }

    pub fn build_ik_pose(&mut self, object: &RigObject, pchan_name: &str,
                         con: &Constraint, root_map: &mut RootPChanMap,
                         pose_done_flags: &mut HashMap<String, u32>) {
        if con.flag & CONSTRAINT_DISABLE != 0 { return; }
        let Some(root_name) = &con.ik_root_bone else { return };
        let pchan_local = Key::bone(object.id, pchan_name, "BONE_LOCAL");
        let init_ik = Key::operation(object.id, "EVAL_POSE", "POSE_INIT_IK");
        let solver = Key::pose_named(object.id, root_name, "POSE_IK_SOLVER");
        let cleanup = Key::operation(object.id, "EVAL_POSE", "POSE_CLEANUP");
        let is_itasc = object.ik_solver == IKSOLVER_ITASC;
        if is_itasc || con.any_property_animated {
            self.rel(pchan_local, init_ik.clone(), "IK Constraint -> Init IK Tree");
        }
        self.rel(init_ik.clone(), solver.clone(), "Init IK -> IK Solver");
        self.rel_flags(solver.clone(), cleanup, "IK Solver -> Cleanup",
                       RELATION_FLAG_GODMODE);
        let target_dependent = if is_itasc { init_ik.clone() } else { solver.clone() };
        if let Some(target) = &con.target {
            self.ik_target_relations(object, con, target, &target.subtarget.clone(),
                                     &target_dependent, &init_ik, root_map,
                                     root_name, true);
        }
        if let Some(pole) = &con.pole_target {
            let subtarget = con.pole_subtarget.clone();
            self.ik_target_relations(object, con, pole, &subtarget,
                                     &target_dependent, &init_ik, root_map,
                                     root_name, false);
        }
        // Chain walk, excluding the tip unless requested.
        let mut parchan = if con.ik_flag & CONSTRAINT_IK_TIP != 0 {
            Some(pchan_name.to_string())
        } else {
            object.parent_of(pchan_name)
        };
        if let Some(first) = &parchan {
            root_map.add_bone(first, root_name);
            self.rel(Key::bone(object.id, first, "BONE_READY"), solver.clone(),
                     "IK Solver Owner");
        }
        let mut segcount = 0;
        while let Some(current) = parchan.clone() {
            if current != pchan_name {
                self.rel(Key::bone(object.id, &current, "BONE_READY"),
                         solver.clone(), "IK Chain Parent");
                self.rel(solver.clone(),
                         Key::bone(object.id, &current, "BONE_DONE"),
                         "IK Chain Result");
            } else {
                self.rel(solver.clone(),
                         Key::bone(object.id, &current, "BONE_DONE"),
                         "IK Solver Result");
            }
            *pose_done_flags.entry(current.clone()).or_default() |= POSE_DONE;
            root_map.add_bone(&current, root_name);
            segcount += 1;
            if segcount == con.rootbone || segcount > 255 { break; }
            parchan = object.parent_of(&current);
        }
        self.rel(solver.clone(),
                 Key::operation(object.id, "EVAL_POSE", "POSE_DONE"),
                 "PoseEval Result-Bone Link");
        self.build_inter_ik_chains(object, &solver, root_name, root_map);
    }

    pub fn build_splineik_pose(&mut self, object: &RigObject, pchan_name: &str,
                               con: &Constraint, root_map: &mut RootPChanMap,
                               pose_done_flags: &mut HashMap<String, u32>) {
        let Some(root_name) = &con.spline_root_bone else { return };
        let transforms = Key::bone(object.id, pchan_name, "BONE_READY");
        let init_ik = Key::operation(object.id, "EVAL_POSE", "POSE_INIT_IK");
        let solver = Key::pose_named(object.id, root_name, "POSE_SPLINE_IK_SOLVER");
        let cleanup = Key::operation(object.id, "EVAL_POSE", "POSE_CLEANUP");
        self.rel(init_ik, solver.clone(), "Init IK -> IK Solver");
        self.rel(solver.clone(), cleanup, "IK Solver -> Cleanup");
        self.rel_flags(transforms, solver.clone(), "Spline IK Solver Owner",
                       RELATION_FLAG_GODMODE);
        if let Some(target) = &con.target {
            self.rel(Key::component(target.object_id, "GEOMETRY"), solver.clone(),
                     "Curve.Path -> Spline IK");
            self.rel(Key::component(target.object_id, "TRANSFORM"), solver.clone(),
                     "Curve.Transform -> Spline IK");
            self.inner.add_special_eval_flag(target.object_id,
                                             DAG_EVAL_NEED_CURVE_PATH);
        }
        *pose_done_flags.entry(pchan_name.to_string()).or_default() |= POSE_DONE;
        self.rel(solver.clone(), Key::bone(object.id, pchan_name, "BONE_DONE"),
                 "Spline IK Result");
        root_map.add_bone(pchan_name, root_name);
        let mut segcount = 1;
        let mut parchan = object.parent_of(pchan_name);
        while let Some(current) = parchan.clone() {
            if segcount >= con.chainlen { break; }
            self.rel(Key::bone(object.id, &current, "BONE_READY"), solver.clone(),
                     "Spline IK Solver Update");
            self.rel(solver.clone(), Key::bone(object.id, &current, "BONE_DONE"),
                     "Spline IK Solver Result");
            *pose_done_flags.entry(current.clone()).or_default() |= POSE_DONE;
            root_map.add_bone(&current, root_name);
            parchan = object.parent_of(&current);
            segcount += 1;
        }
        self.rel(solver.clone(),
                 Key::operation(object.id, "EVAL_POSE", "POSE_DONE"),
                 "PoseEval Result-Bone Link");
        self.build_inter_ik_chains(object, &solver, root_name, root_map);
    }

    pub fn build_inter_ik_chains(&mut self, object: &RigObject, solver_key: &Key,
                                 root_name: &str, root_map: &RootPChanMap) {
        let mut deepest_root: Option<String> = None;
        let mut parchan = object.parent_of(root_name);
        while let Some(current) = parchan.clone() {
            if !root_map.has_common_root(root_name, &current) { break; }
            deepest_root = Some(current.clone());
            parchan = object.parent_of(&current);
        }
        if let Some(deepest) = deepest_root {
            self.rel(Key::bone(object.id, &deepest, "BONE_DONE"),
                     solver_key.clone(), "IK Chain Overlap");
        }
    }

    pub fn build_rig(&mut self, object: &RigObject) {
        let pose_init = Key::operation(object.id, "EVAL_POSE", "POSE_INIT");
        let pose_init_ik = Key::operation(object.id, "EVAL_POSE", "POSE_INIT_IK");
        let pose_cleanup = Key::operation(object.id, "EVAL_POSE", "POSE_CLEANUP");
        let pose_done = Key::operation(object.id, "EVAL_POSE", "POSE_DONE");
        self.rel(Key::component(object.id, "TRANSFORM"), pose_init.clone(),
                 "Local Transform -> Pose Init");
        self.rel(pose_init.clone(), pose_init_ik.clone(), "Pose Init -> Pose Init IK");
        self.rel(pose_init_ik.clone(), pose_done.clone(),
                 "Pose Init IK -> Pose Cleanup");
        self.inner.build_armature(object.armature_id);
        self.rel(Key::operation(object.armature_id, "ARMATURE", "ARMATURE_EVAL"),
                 pose_init.clone(), "Data dependency");
        self.rel(pose_init_ik.clone(), pose_cleanup.clone(), "Init -> Cleanup");
        self.rel(Key::component(object.id, "EVAL_POSE"),
                 Key::operation(object.id, "INSTANCING", "INSTANCE"),
                 "Transform -> Instance");

        let mut root_map = RootPChanMap::default();
        let mut pose_done_flags: HashMap<String, u32> = HashMap::new();
        let mut pose_depends_on_local_transform = false;
        for pchan in &object.pose_channels {
            for con in &pchan.constraints {
                match con.constraint_type {
                    CONSTRAINT_TYPE_KINEMATIC => {
                        self.build_ik_pose(object, &pchan.name, con, &mut root_map,
                                           &mut pose_done_flags);
                        pose_depends_on_local_transform = true;
                    }
                    CONSTRAINT_TYPE_SPLINEIK => {
                        self.build_splineik_pose(object, &pchan.name, con,
                                                 &mut root_map, &mut pose_done_flags);
                        pose_depends_on_local_transform = true;
                    }
                    CONSTRAINT_TYPE_ROTLIKE | CONSTRAINT_TYPE_SIZELIKE
                    | CONSTRAINT_TYPE_LOCLIKE | CONSTRAINT_TYPE_TRANSLIKE => {
                        pose_depends_on_local_transform = true;
                    }
                    _ => {}
                }
            }
        }
        if pose_depends_on_local_transform {
            self.rel(Key::component(object.id, "TRANSFORM"),
                     Key::component(object.id, "EVAL_POSE"), "Local Transforms");
        }

        for pchan in &object.pose_channels {
            self.inner.build_idproperties(pchan.has_properties);
            self.inner.build_idproperties(pchan.has_system_properties);
            let bone_local = Key::bone(object.id, &pchan.name, "BONE_LOCAL");
            let bone_pose = Key::bone(object.id, &pchan.name, "BONE_POSE_PARENT");
            let bone_ready = Key::bone(object.id, &pchan.name, "BONE_READY");
            let bone_done = Key::bone(object.id, &pchan.name, "BONE_DONE");
            self.rel_flags(pose_init.clone(), bone_local.clone(),
                           "Pose Init - Bone Local", RELATION_FLAG_GODMODE);
            self.rel(bone_local.clone(), bone_pose.clone(), "Bone Local - Bone Pose");
            if let Some(parent) = &pchan.parent {
                let opcode = if root_map.has_common_root(&pchan.name, parent) {
                    "BONE_READY"
                } else {
                    "BONE_DONE"
                };
                self.rel(Key::bone(object.id, parent, opcode), bone_pose.clone(),
                         "Parent Bone -> Child Bone");
            }
            if !pchan.constraints.is_empty() {
                self.inner.walk_constraint_ids(&pchan.name);
                self.inner.build_constraints(object.id, &pchan.name);
                let constraints = Key::bone(object.id, &pchan.name, "BONE_CONSTRAINTS");
                self.rel(bone_pose.clone(), constraints.clone(),
                         "Pose -> Constraints Stack");
                self.rel(bone_local.clone(), constraints.clone(),
                         "Local -> Constraints Stack");
                self.rel(constraints, bone_ready.clone(), "Constraints -> Ready");
            } else {
                self.rel(bone_pose.clone(), bone_ready.clone(), "Pose -> Ready");
            }
            self.rel(bone_ready.clone(), bone_done.clone(), "Ready -> Done");
            if pchan.has_bbone {
                let segments = Key::bone(object.id, &pchan.name, "BONE_SEGMENTS");
                self.rel(bone_done.clone(), segments.clone(),
                         "Done -> B-Bone Segments");
                if let Some(prev) = &pchan.bbone_prev_handle {
                    let opcode = if pchan.bbone_flag & BBONE_ADD_PARENT_END_ROLL != 0
                        && pchan.prev_handle_has_bbone_segments
                    {
                        "BONE_SEGMENTS"
                    } else {
                        "BONE_DONE"
                    };
                    self.rel(Key::bone(object.id, prev, opcode), segments.clone(),
                             "Prev Handle -> B-Bone Segments");
                }
                if let Some(next) = &pchan.bbone_next_handle {
                    self.rel(Key::bone(object.id, next, "BONE_DONE"),
                             segments.clone(), "Next Handle -> B-Bone Segments");
                }
                self.rel_flags(segments.clone(), pose_done.clone(),
                               "PoseEval Result-Bone Link", RELATION_FLAG_GODMODE);
                self.rel(segments, pose_cleanup.clone(), "Cleanup dependency");
            } else {
                self.rel(bone_done.clone(), pose_done.clone(),
                         "PoseEval Result-Bone Link");
                self.rel(bone_done.clone(), pose_cleanup.clone(), "Done -> Cleanup");
                self.rel(bone_ready.clone(), pose_cleanup.clone(),
                         "Ready -> Cleanup");
            }
            if let Some(custom) = pchan.custom_object {
                self.inner.build_object(custom);
                self.inner.add_visibility_relation(custom, object.armature_id);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Rec { relations: Vec<(String, String, u32)>, calls: Vec<String> }
    impl RigRelationBuilder for Rec {
        fn add_relation(&mut self, from: Key, to: Key, d: &str, flags: u32) {
            self.relations.push((format!("{:?}", from.operation), d.into(), flags));
            let _ = to;
        }
        fn add_customdata_mask(&mut self, o: u64, _m: u64) {
            self.calls.push(format!("mask{o}"));
        }
        fn add_special_eval_flag(&mut self, id: u64, _f: u32) {
            self.calls.push(format!("flag{id}"));
        }
        fn build_armature(&mut self, _id: u64) { self.calls.push("armature".into()); }
        fn build_idproperties(&mut self, _p: bool) {}
        fn build_object(&mut self, o: u64) { self.calls.push(format!("object{o}")); }
        fn add_visibility_relation(&mut self, _f: u64, _t: u64) {
            self.calls.push("visibility".into());
        }
        fn walk_constraint_ids(&mut self, _b: &str) {}
        fn build_constraints(&mut self, _o: u64, _b: &str) {}
    }
    fn descriptions(rec: &Rec) -> Vec<&str> {
        rec.relations.iter().map(|(_, d, _)| d.as_str()).collect()
    }
    #[test]
    fn ik_chain_and_disabled_constraint() {
        let ik = Constraint {
            name: "IK".into(), constraint_type: CONSTRAINT_TYPE_KINEMATIC,
            ik_flag: CONSTRAINT_IK_TIP, rootbone: 2,
            ik_root_bone: Some("root".into()),
            target: Some(TargetRef { object_id: 99, object_type: OB_MESH,
                                     subtarget: "group".into() }),
            ..Default::default()
        };
        let object = RigObject {
            id: 1, armature_id: 2, ik_solver: 0,
            pose_channels: vec![
                PoseChannel { name: "root".into(), ..Default::default() },
                PoseChannel { name: "tip".into(), parent: Some("root".into()),
                              constraints: vec![ik], ..Default::default() },
            ],
        };
        let mut builder = RelationBuilder::new(Rec::default());
        builder.build_rig(&object);
        let desc = descriptions(&builder.inner);
        assert!(desc.contains(&"Init IK -> IK Solver"));
        assert!(desc.contains(&"IK Solver Owner"));
        assert!(desc.contains(&"Local Transforms"));
        assert!(builder.inner.calls.contains(&"mask99".to_string()));

        let disabled = Constraint { flag: CONSTRAINT_DISABLE, ..object
            .pose_channels[1].constraints[0].clone() };
        let mut builder = RelationBuilder::new(Rec::default());
        let mut root_map = RootPChanMap::default();
        let mut flags = HashMap::new();
        builder.build_ik_pose(&object, "tip", &disabled, &mut root_map, &mut flags);
        assert!(builder.inner.relations.is_empty());
    }
    #[test]
    fn plain_bone_chain_and_custom_shape() {
        let object = RigObject {
            id: 1, armature_id: 2, ik_solver: 0,
            pose_channels: vec![PoseChannel {
                name: "root".into(), custom_object: Some(50),
                ..Default::default()
            }],
        };
        let mut builder = RelationBuilder::new(Rec::default());
        builder.build_rig(&object);
        let desc = descriptions(&builder.inner);
        assert!(desc.contains(&"Pose -> Ready"));
        assert!(desc.contains(&"Ready -> Done"));
        assert!(builder.inner.calls.contains(&"visibility".to_string()));
    }
}
