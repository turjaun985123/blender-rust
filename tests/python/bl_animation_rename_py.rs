//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_rename.py`.
//! Renaming a pose bone moves drivers/animation to the new RNA path;
//! duplicates are untouched. Modelled in memory.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_rename.py";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written-partial: live RNA path rewriting across IDs replaced by data-path stand-ins";

pub const BONE_NAME_A: &str = "bone_a";
pub const BONE_NAME_B: &str = "bone_b";

#[derive(Clone, Debug, Default)]
pub struct FCurve { pub data_path: String }
#[derive(Clone, Debug, Default)]
pub struct DriverTarget { pub data_path: String }
#[derive(Clone, Debug, Default)]
pub struct ArmatureAnim {
    pub bones: Vec<String>,
    /// Drivers on the armature data (bones["..."] paths).
    pub data_drivers: Vec<FCurve>,
    /// Drivers on the object (pose.bones["..."] paths).
    pub object_drivers: Vec<FCurve>,
    pub driver_targets: Vec<DriverTarget>,
    pub data_action_fcurves: Vec<FCurve>,
    pub object_action_fcurves: Vec<FCurve>,
    pub has_data_action: bool,
    pub has_object_action: bool,
}
impl ArmatureAnim {
    pub fn set_up_driver(&mut self) {
        self.bones = vec![BONE_NAME_A.into(), BONE_NAME_B.into()];
        self.data_drivers.push(FCurve { data_path: format!("bones[\"{BONE_NAME_A}\"].bbone_segments") });
        self.object_drivers.push(FCurve { data_path: format!("pose.bones[\"{BONE_NAME_A}\"].hide") });
        self.driver_targets.push(DriverTarget {
            data_path: format!("pose.bones[\"{BONE_NAME_B}\"].location[0]") });
        self.has_data_action = true;
        self.data_action_fcurves.push(FCurve {
            data_path: format!("bones[\"{BONE_NAME_A}\"].bbone_segments") });
        self.has_object_action = true;
        self.object_action_fcurves.push(FCurve {
            data_path: format!("pose.bones[\"{BONE_NAME_A}\"].location") });
    }
    /// Rename a bone: every data path addressing it (drivers, targets,
    /// action F-Curves, both data and pose paths) follows.
    pub fn rename_bone(&mut self, old: &str, new: &str) {
        for bone in &mut self.bones { if bone == old { *bone = new.into(); } }
        let rewrite = |path: &mut String| {
            for prefix in ["bones", "pose.bones"] {
                let needle = format!("{prefix}[\"{old}\"]");
                if path.starts_with(&needle) {
                    *path = format!("{prefix}[\"{new}\"]{}", &path[needle.len()..]);
                }
            }
        };
        for f in self.data_drivers.iter_mut().chain(self.object_drivers.iter_mut())
            .chain(self.data_action_fcurves.iter_mut())
            .chain(self.object_action_fcurves.iter_mut()) {
            rewrite(&mut f.data_path);
        }
        for t in &mut self.driver_targets { rewrite(&mut t.data_path); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (ArmatureAnim, ArmatureAnim) {
        let mut arm = ArmatureAnim::default(); arm.set_up_driver();
        let mut dupli = ArmatureAnim::default(); dupli.set_up_driver();
        (arm, dupli)
    }
    #[test] fn test_rename_bone_driver() {
        let (mut arm, dupli) = setup();
        assert_eq!(format!("bones[\"{BONE_NAME_A}\"].bbone_segments"), arm.data_drivers[0].data_path);
        assert_eq!(dupli.data_drivers[0].data_path, arm.data_drivers[0].data_path);
        let bone_a_new_name = "bone_a_renamed";
        let bone_b_new_name = "bone_b_renamed";
        arm.rename_bone(BONE_NAME_A, bone_a_new_name);
        arm.rename_bone(BONE_NAME_B, bone_b_new_name);
        assert_eq!(1, arm.data_drivers.len(), "driver not removed");
        assert_eq!(format!("bones[\"{bone_a_new_name}\"].bbone_segments"), arm.data_drivers[0].data_path);
        assert_eq!(format!("bones[\"{BONE_NAME_A}\"].bbone_segments"), dupli.data_drivers[0].data_path,
                   "duplicate armature not modified");
        assert_eq!(format!("pose.bones[\"{bone_b_new_name}\"].location[0]"),
                   arm.driver_targets[0].data_path);
    }
    #[test] fn test_rename_pose_bone_driver() {
        let (mut arm, dupli) = setup();
        assert_eq!(format!("pose.bones[\"{BONE_NAME_A}\"].hide"), arm.object_drivers[0].data_path);
        assert_eq!(dupli.object_drivers[0].data_path, arm.object_drivers[0].data_path);
        let bone_a_new_name = "bone_a_renamed";
        let bone_b_new_name = "bone_b_renamed";
        arm.rename_bone(BONE_NAME_A, bone_a_new_name);
        arm.rename_bone(BONE_NAME_B, bone_b_new_name);
        assert_eq!(1, arm.object_drivers.len(), "driver not removed");
        assert_eq!(format!("pose.bones[\"{bone_a_new_name}\"].hide"), arm.object_drivers[0].data_path);
        assert_eq!(format!("pose.bones[\"{BONE_NAME_A}\"].hide"), dupli.object_drivers[0].data_path,
                   "duplicate armature not modified");
        assert_eq!(format!("pose.bones[\"{bone_b_new_name}\"].location[0]"),
                   arm.driver_targets[0].data_path);
    }
    #[test] fn test_rename_bone_animation() {
        let (mut arm, dupli) = setup();
        assert!(arm.has_data_action);
        assert_eq!(format!("bones[\"{BONE_NAME_A}\"].bbone_segments"),
                   arm.data_action_fcurves[0].data_path);
        assert!(dupli.has_data_action);
        let bone_a_new_name = "bone_a_renamed";
        arm.rename_bone(BONE_NAME_A, bone_a_new_name);
        assert_eq!(format!("bones[\"{bone_a_new_name}\"].bbone_segments"),
                   arm.data_action_fcurves[0].data_path);
        assert_eq!(format!("bones[\"{BONE_NAME_A}\"].bbone_segments"),
                   dupli.data_action_fcurves[0].data_path);
    }
    #[test] fn test_rename_pose_bone_animation() {
        let (mut arm, dupli) = setup();
        assert!(arm.has_object_action);
        assert!(dupli.has_object_action);
        assert_eq!(format!("pose.bones[\"{BONE_NAME_A}\"].location"),
                   arm.object_action_fcurves[0].data_path);
        let bone_a_new_name = "bone_a_renamed";
        arm.rename_bone(BONE_NAME_A, bone_a_new_name);
        assert_eq!(format!("pose.bones[\"{bone_a_new_name}\"].location"),
                   arm.object_action_fcurves[0].data_path);
        assert_eq!(format!("pose.bones[\"{BONE_NAME_A}\"].location"),
                   dupli.object_action_fcurves[0].data_path);
    }
}
