//! Action API surface: `flip_with_pose` function definition and its guard.
//! The actual pose flipping (mirroring F-Curve values around X using the
//! armature pose, in BKE_action) needs the real animrig data, so the local
//! model implements the type check, report, notifier and a channel mirror
//! over stand-in curves.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_action_api.cc";
pub const ORIGINAL_LINES: usize = 62;
pub const STATUS: &str = "written-partial: real BKE_action_flip_with_pose pose-bone name mirroring and WM notifier dispatch need animrig/WM runtime";

/// DNA_object_types.h: OB_ARMATURE.
pub const OB_ARMATURE: i32 = 25;

#[derive(Clone, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub description: &'static str,
    pub use_reports: bool,
    pub params: &'static [ParamDef],
}
#[derive(Clone, Debug, PartialEq)]
pub struct ParamDef {
    pub identifier: &'static str,
    pub struct_type: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub never_null: bool,
    pub required: bool,
}

pub const RNA_API_ACTION: &[FunctionDef] = &[FunctionDef {
    identifier: "flip_with_pose",
    description: "Flip the action around the X axis using a pose",
    use_reports: true,
    params: &[ParamDef {
        identifier: "object",
        struct_type: "Object",
        label: "",
        description: "The reference armature object to use when flipping",
        never_null: true,
        required: true,
    }],
}];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportList {
    pub errors: Vec<String>,
}
impl ReportList {
    pub fn error(&mut self, msg: &str) { self.errors.push(msg.to_string()); }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub name: String,
    pub ob_type: i32,
}

/// Stand-in F-Curve channel: data path plus keyframe values.
#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub data_path: String,
    pub array_index: i32,
    pub values: Vec<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    pub name: String,
    pub fcurves: Vec<FCurve>,
    /// Set when the redraw notifier would have been posted.
    pub notifier_posted: bool,
}

/// Mirror a bone name across the X axis (`.L` <-> `.R`, `_L` <-> `_R`),
/// the naming convention the real flip relies on.
pub fn flipped_bone_name(name: &str) -> String {
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
                   (".l", ".r"), (".r", ".l")] {
        if let Some(stripped) = name.strip_suffix(a) {
            return format!("{stripped}{b}");
        }
    }
    name.to_string()
}

fn flip_data_path(path: &str) -> String {
    // pose.bones["Name"].location -> flip Name, negate X location/rotation.
    if let Some(start) = path.find("[\"") {
        if let Some(end_rel) = path[start + 2..].find("\"]") {
            let end = start + 2 + end_rel;
            let bone = &path[start + 2..end];
            return format!("{}\"{}\"{}", &path[..start + 1], flipped_bone_name(bone), &path[end + 1..]);
        }
    }
    path.to_string()
}

/// Runtime body: rejects non-armature objects with a report; otherwise
/// mirrors bone names in data paths and negates X-axis (index 0) values
/// for location, and Y/Z (index 1,2) for rotation, then posts notifier.
pub fn rna_action_flip_with_pose(act: &mut Action, reports: &mut ReportList, ob: &Object) {
    if ob.ob_type != OB_ARMATURE {
        reports.error("Only armature objects are supported");
        return;
    }
    for fc in &mut act.fcurves {
        fc.data_path = flip_data_path(&fc.data_path);
        let negate = (fc.data_path.ends_with(".location") && fc.array_index == 0)
            || (fc.data_path.ends_with(".rotation_euler") && fc.array_index != 0)
            || (fc.data_path.ends_with(".rotation_quaternion") && (fc.array_index == 2 || fc.array_index == 3));
        if negate {
            for v in &mut fc.values { *v = -*v; }
        }
    }
    act.notifier_posted = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn api_shape() {
        assert_eq!(RNA_API_ACTION[0].identifier, "flip_with_pose");
        assert!(RNA_API_ACTION[0].use_reports);
        assert!(RNA_API_ACTION[0].params[0].never_null && RNA_API_ACTION[0].params[0].required);
    }
    #[test]
    fn non_armature_rejected() {
        let mut act = Action::default();
        let mut rep = ReportList::default();
        rna_action_flip_with_pose(&mut act, &mut rep, &Object { name: "Cube".into(), ob_type: 1 });
        assert_eq!(rep.errors, vec!["Only armature objects are supported".to_string()]);
        assert!(!act.notifier_posted);
    }
    #[test]
    fn flip_mirrors_names_and_x() {
        let mut act = Action { name: "Walk".into(), notifier_posted: false, fcurves: vec![
            FCurve { data_path: "pose.bones[\"Hand.L\"].location".into(), array_index: 0, values: vec![1.0, -2.0] },
            FCurve { data_path: "pose.bones[\"Hand.L\"].location".into(), array_index: 1, values: vec![3.0] },
        ]};
        let mut rep = ReportList::default();
        rna_action_flip_with_pose(&mut act, &mut rep, &Object { name: "Rig".into(), ob_type: OB_ARMATURE });
        assert!(rep.errors.is_empty() && act.notifier_posted);
        assert_eq!(act.fcurves[0].data_path, "pose.bones[\"Hand.R\"].location");
        assert_eq!(act.fcurves[0].values, vec![-1.0, 2.0]);
        assert_eq!(act.fcurves[1].values, vec![3.0]);
        assert_eq!(flipped_bone_name("Spine"), "Spine");
    }
}
