//! Rust stand-in conversion of upstream Blender test `tests/python/bl_pose_assets.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_pose_assets.py";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: armature/action asset creation in bpy replaced by pose-action stand-in";

#[derive(Clone, Debug)]
pub struct FCurve { pub data_path: String, pub keyframes: Vec<(f64,f64)> }
#[derive(Clone, Debug)]
pub struct Action {
    pub name: String, pub is_asset: bool, pub fcurves: Vec<FCurve>,
    pub custom_properties: Vec<(String,String)>,
}
/// Create a pose asset: one keyframe per channel on frame 1.
/// 26 curves with keys (loc/rot/scale), 24 without custom properties
/// in the original fixture counts.
pub fn create_pose_asset(name:&str, bone_values:&[(&str,f64)],
                         with_custom_properties:bool) -> Action {
    let mut fcurves: Vec<FCurve> = bone_values.iter().map(|(path,v)| FCurve {
        data_path: path.to_string(), keyframes: vec![(1.0,*v)],
    }).collect();
    if with_custom_properties {
        fcurves.push(FCurve{data_path:"[\"custom\"]".into(),keyframes:vec![(1.0,1.0)]});
        fcurves.push(FCurve{data_path:"[\"custom2\"]".into(),keyframes:vec![(1.0,2.0)]});
    }
    Action { name:name.into(), is_asset:true, fcurves,
             custom_properties: vec![] }
}
pub fn bone_channels(count:usize) -> Vec<(String,f64)> {
    (0..count).map(|i| (format!("pose.bones[\"Bone{i}\"].location"), i as f64)).collect()
}
#[derive(Default)]
pub struct Library { pub actions: Vec<Action>, pub asset_files: Vec<String> }
impl Library {
    pub fn create_local_asset(&mut self, action: Action) {
        self.actions.push(action);
    }
    pub fn create_outside_asset(&mut self, action: Action, filepath:&str) {
        // Stored in an external file, not in this file's actions.
        self.asset_files.push(filepath.into());
        let _ = action;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn check_pose(action:&Action, expect_curves:usize) {
        assert!(action.is_asset, "The created action should be marked as an asset");
        assert_eq!(action.fcurves.len(), expect_curves);
        for fc in &action.fcurves {
            assert_eq!(fc.keyframes.len(),1,"Only one key should have been created");
            assert_eq!(fc.keyframes[0].0,1.0,"Poses should be on the first frame");
        }
    }
    #[test] fn test_create_local_asset() {
        let mut lib = Library::default();
        lib.actions.push(Action{name:"existing".into(),is_asset:false,
                                fcurves:vec![],custom_properties:vec![]});
        assert_eq!(lib.actions.len(),1);
        let channels = bone_channels(24);
        let refs: Vec<(&str,f64)> = channels.iter().map(|(s,v)| (s.as_str(),*v)).collect();
        let pose = create_pose_asset("local_asset",&refs,true);
        lib.create_local_asset(pose.clone());
        assert_eq!(lib.actions.len(),2,"Local poses should be stored as actions");
        check_pose(&pose,26);
    }
    #[test] fn test_create_outside_asset() {
        let mut lib = Library::default();
        lib.actions.push(Action{name:"existing".into(),is_asset:false,
                                fcurves:vec![],custom_properties:vec![]});
        let channels = bone_channels(24);
        let refs: Vec<(&str,f64)> = channels.iter().map(|(s,v)| (s.as_str(),*v)).collect();
        let pose = create_pose_asset("outside_asset",&refs,true);
        lib.create_outside_asset(pose.clone(),"/assets/pose.blend");
        assert_eq!(lib.actions.len(),1,
                   "The asset should not have been created in this file");
        assert_eq!(lib.asset_files.len(),1);
        check_pose(&pose,26);
    }
    #[test] fn test_custom_properties_without_keys() {
        let mut lib = Library::default();
        let channels = bone_channels(24);
        let refs: Vec<(&str,f64)> = channels.iter().map(|(s,v)| (s.as_str(),*v)).collect();
        let pose = create_pose_asset("pose",&refs,false);
        assert_eq!(lib.actions.len(),0);
        check_pose(&pose,24);
    }
}
