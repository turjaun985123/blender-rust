//! Bone eyedropper (`UI_OT_eyedropper_bone`): sample a bone from the
//! 3D View (pose/edit/object modes) or the Outliner into a search
//! property, with wrong-area/wrong-armature reporting, cursor name
//! label, modal confirm/cancel and poll messages.
//!
//! Scene/armature/RNA access is via stand-in sample inputs and
//! recorded actions; sampling decisions and modal flow are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/eyedropper_bone.cc";
pub const ORIGINAL_LINES: u32 = 577;
pub const STATUS: &str = "written-partial: armature/outliner/RNA sampling inputs are stand-ins, cursor/modal handler recorded";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleResult {
    UnknownFailure, Success, NoBone3dView, NoBoneOutliner, WrongArea, WrongArmature,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode { Object, Pose, Edit, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceType { View3d, Outliner, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoneKind { EditBone, PoseChannel, Bone }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { RunningModal, Finished, Cancelled, PassThrough }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoneSampleData {
    pub sample_result: SampleResult,
    pub bone_kind: Option<BoneKind>,
    pub owner_object: Option<String>,
    pub name: Option<String>,
}
impl Default for BoneSampleData {
    fn default() -> Self {
        Self { sample_result: SampleResult::UnknownFailure, bone_kind: None,
               owner_object: None, name: None }
    }
}

/// What is under the cursor, supplied by the (stand-in) scene query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CursorHit {
    pub space: SpaceType,
    pub object_name: Option<String>,
    pub object_is_armature: bool,
    pub mode: ObjectMode,
    pub bone_name: Option<String>,
    /// Outliner RNA under cursor: (owner id code, owner name, bone name).
    pub outliner_rna: Option<(String, String, String)>,
}
impl Default for SpaceType { fn default() -> Self { Self::Other } }
impl Default for ObjectMode { fn default() -> Self { Self::Object } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoneAction {
    CursorModalSetEyedropper,
    CursorModalRestore,
    AddModalHandler,
    DrawCursorText { pos: (i32, i32), name: String },
    SetSearchProperty { bone: String },
    TagRedraw,
    UndoPush { name: String },
}

#[derive(Clone, Debug)]
pub struct BoneDropper {
    pub owner_id: String,
    pub prop: String,
    pub search_owner: String,
    pub search_prop: String,
    pub is_undo: bool,
    pub name_pos: (i32, i32),
    pub name: String,
    pub actions: Vec<BoneAction>,
}
impl BoneDropper {
    pub fn new(owner_id: &str, prop: &str) -> Self {
        Self { owner_id: owner_id.into(), prop: prop.into(),
            search_owner: String::new(), search_prop: String::new(), is_undo: false,
            name_pos: (0, 0), name: String::new(), actions: Vec::new() }
    }
    pub fn draw_cb(&mut self) {
        if !self.name.is_empty() {
            self.actions.push(BoneAction::DrawCursorText {
                pos: self.name_pos, name: self.name.clone() });
        }
    }
}

/// Validate the search target: owner must be object/armature data and
/// the search property a string search property.
pub fn bonedropper_init(owner_id_code: &str, search_prop_is_string: bool,
                        button_is_search_menu: bool, button_value_clear: bool) -> bool {
    matches!(owner_id_code, "OB" | "AR") && search_prop_is_string
        && button_is_search_menu && button_value_clear
}

/// Sample in the 3D view: bone kind depends on mode.
pub fn sample_3dview(hit: &CursorHit, search_owner: &str) -> BoneSampleData {
    let mut data = BoneSampleData::default();
    if hit.space != SpaceType::View3d {
        data.sample_result = SampleResult::WrongArea;
        return data;
    }
    let Some(bone) = &hit.bone_name else {
        data.sample_result = SampleResult::NoBone3dView;
        return data;
    };
    if !hit.object_is_armature {
        data.sample_result = SampleResult::WrongArmature;
        return data;
    }
    // Bone must belong to the armature being searched (when known).
    if !search_owner.is_empty() && hit.object_name.as_deref() != Some(search_owner) {
        data.sample_result = SampleResult::WrongArmature;
        return data;
    }
    data.bone_kind = Some(match hit.mode {
        ObjectMode::Edit => BoneKind::EditBone,
        ObjectMode::Pose => BoneKind::PoseChannel,
        _ => BoneKind::Bone,
    });
    data.owner_object = hit.object_name.clone();
    data.name = Some(bone.clone());
    data.sample_result = SampleResult::Success;
    data
}

/// Sample in the Outliner via RNA under cursor.
pub fn sample_outliner(hit: &CursorHit) -> BoneSampleData {
    let mut data = BoneSampleData::default();
    if hit.space != SpaceType::Outliner {
        data.sample_result = SampleResult::WrongArea;
        return data;
    }
    let Some((id_code, owner, bone)) = &hit.outliner_rna else {
        data.sample_result = SampleResult::NoBoneOutliner;
        return data;
    };
    if id_code != "OB" {
        data.sample_result = SampleResult::WrongArmature;
        return data;
    }
    data.bone_kind = Some(BoneKind::PoseChannel);
    data.owner_object = Some(owner.clone());
    data.name = Some(bone.clone());
    data.sample_result = SampleResult::Success;
    data
}

pub fn bonedropper_sample(hit: &CursorHit, search_owner: &str) -> BoneSampleData {
    match hit.space {
        SpaceType::View3d => sample_3dview(hit, search_owner),
        SpaceType::Outliner => sample_outliner(hit),
        SpaceType::Other => BoneSampleData {
            sample_result: SampleResult::WrongArea, ..Default::default() },
    }
}

impl BoneDropper {
    /// Apply a sample: update cursor label; on confirm set property.
    pub fn apply_sample(&mut self, data: &BoneSampleData, xy: (i32, i32), confirm: bool)
        -> OperatorStatus
    {
        self.name_pos = xy;
        self.name = data.name.clone().unwrap_or_default();
        if confirm {
            if data.sample_result == SampleResult::Success {
                if let Some(bone) = &data.name {
                    self.actions.push(BoneAction::SetSearchProperty { bone: bone.clone() });
                }
                self.finish();
                return OperatorStatus::Finished;
            }
            // Confirm with no valid bone cancels like upstream modal.
            self.cancel();
            return OperatorStatus::Cancelled;
        }
        OperatorStatus::RunningModal
    }
    fn finish(&mut self) {
        self.actions.push(BoneAction::CursorModalRestore);
        if self.is_undo {
            self.actions.push(BoneAction::UndoPush { name: "Eyedropper Bone".into() });
        }
        self.actions.push(BoneAction::TagRedraw);
    }
    pub fn cancel(&mut self) {
        self.name.clear();
        self.actions.push(BoneAction::CursorModalRestore);
        self.actions.push(BoneAction::TagRedraw);
    }
    pub fn invoke(&mut self) -> OperatorStatus {
        self.actions.push(BoneAction::CursorModalSetEyedropper);
        self.actions.push(BoneAction::AddModalHandler);
        OperatorStatus::RunningModal
    }
    pub fn modal(&mut self, modal_value: Option<i32>, mouse_move: bool,
                 hit: &CursorHit, xy: (i32, i32)) -> OperatorStatus {
        match modal_value {
            Some(1) => { self.cancel(); OperatorStatus::Cancelled }
            Some(2) => {
                let data = bonedropper_sample(hit, &self.search_owner.clone());
                self.apply_sample(&data, xy, true)
            }
            _ if mouse_move => {
                let data = bonedropper_sample(hit, &self.search_owner.clone());
                self.apply_sample(&data, xy, false)
            }
            _ => OperatorStatus::PassThrough,
        }
    }
    pub fn exec(&mut self, hit: &CursorHit) -> OperatorStatus {
        let data = bonedropper_sample(hit, &self.search_owner.clone());
        self.apply_sample(&data, (0, 0), true)
    }
}

/// Poll: active object must be an armature in Pose or Edit mode.
pub fn bonedropper_poll(active_is_armature: bool, mode: ObjectMode) -> Result<(), &'static str> {
    if !active_is_armature {
        return Err("The active object needs to be an armature");
    }
    if !matches!(mode, ObjectMode::Pose | ObjectMode::Edit) {
        return Err("The armature needs to be in Pose mode or Edit mode");
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub invoke: &'static str, pub modal: &'static str, pub cancel: &'static str,
    pub exec: &'static str, pub poll: &'static str, pub flag: &'static str,
}
pub fn operator_type() -> OperatorType {
    OperatorType { name: "Eyedropper Bone", idname: "UI_OT_eyedropper_bone",
        description: "Sample a bone from the 3D View or the Outliner to store in a property",
        invoke: "bonedropper_invoke", modal: "bonedropper_modal", cancel: "bonedropper_cancel",
        exec: "bonedropper_exec", poll: "bonedropper_poll",
        flag: "OPTYPE_UNDO | OPTYPE_BLOCKING | OPTYPE_INTERNAL" }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hit() -> CursorHit {
        CursorHit { space: SpaceType::View3d, object_name: Some("Rig".into()),
            object_is_armature: true, mode: ObjectMode::Pose,
            bone_name: Some("spine".into()), outliner_rna: None }
    }
    #[test]
    fn sampling_modes_and_failures() {
        let data = bonedropper_sample(&hit(), "Rig");
        assert_eq!(data.sample_result, SampleResult::Success);
        assert_eq!(data.bone_kind, Some(BoneKind::PoseChannel));
        let mut edit = hit(); edit.mode = ObjectMode::Edit;
        assert_eq!(bonedropper_sample(&edit, "").bone_kind, Some(BoneKind::EditBone));
        let mut none = hit(); none.bone_name = None;
        assert_eq!(bonedropper_sample(&none, "").sample_result, SampleResult::NoBone3dView);
        assert_eq!(bonedropper_sample(&hit(), "Other").sample_result, SampleResult::WrongArmature);
        let out = CursorHit { space: SpaceType::Outliner,
            outliner_rna: Some(("OB".into(), "Rig".into(), "arm".into())), ..Default::default() };
        assert_eq!(bonedropper_sample(&out, "").name.as_deref(), Some("arm"));
    }
    #[test]
    fn modal_flow_and_poll() {
        let mut d = BoneDropper::new("Rig", "bone");
        d.search_owner = "Rig".into();
        assert_eq!(d.invoke(), OperatorStatus::RunningModal);
        assert_eq!(d.modal(None, true, &hit(), (10, 10)), OperatorStatus::RunningModal);
        assert_eq!(d.name, "spine");
        assert_eq!(d.modal(Some(2), false, &hit(), (10, 10)), OperatorStatus::Finished);
        assert!(d.actions.iter().any(|a| matches!(a, BoneAction::SetSearchProperty { .. })));
        assert!(bonedropper_poll(false, ObjectMode::Pose).is_err());
        assert!(bonedropper_poll(true, ObjectMode::Object).is_err());
        assert!(bonedropper_poll(true, ObjectMode::Edit).is_ok());
        assert_eq!(operator_type().idname, "UI_OT_eyedropper_bone");
    }
}
