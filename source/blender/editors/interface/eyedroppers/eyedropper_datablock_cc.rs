//! Data-block eyedropper (`UI_OT_eyedropper_id`): sample an ID from
//! the 3D View (object or its data, matching the expected ID code)
//! or Outliner into a pointer property, with incompatible-type
//! cursor messaging, cancel-restore and poll checks.
//!
//! Scene/RNA access via stand-in hits and recorded actions; the
//! compatibility and modal logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/eyedropper_datablock.cc";
pub const ORIGINAL_LINES: u32 = 373;
pub const STATUS: &str = "written-partial: scene/outliner/RNA sampling inputs are stand-ins, cursor/modal handler recorded";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { RunningModal, Finished, Cancelled, PassThrough }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceType { View3d, Outliner, Other }

/// ID code two-letter prefixes and display names.
pub fn idcode_name(code: &str) -> Option<&'static str> {
    Some(match code {
        "OB" => "Object", "ME" => "Mesh", "CU" => "Curve", "AR" => "Armature",
        "MA" => "Material", "TE" => "Texture", "IM" => "Image", "LA" => "Light",
        "CA" => "Camera", "WO" => "World", "SC" => "Scene", "AC" => "Action",
        "NT" => "Node Tree", "GP" => "Grease Pencil", "VO" => "Volume",
        "PT" => "Point Cloud", "CV" => "Curves", _ => return None,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CursorHit {
    pub space: SpaceType,
    /// Object under cursor: (name, data id code, data name).
    pub object: Option<(String, Option<String>, Option<String>)>,
    /// Outliner ID under cursor: (id code, name).
    pub outliner_id: Option<(String, String)>,
    /// RNA pointer poll result for the sampled ID.
    pub poll_accepts: bool,
}
impl Default for SpaceType { fn default() -> Self { Self::Other } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataAction {
    CursorModalSetEyedropper,
    CursorModalRestore,
    AddModalHandler,
    DrawCursorText { pos: (i32, i32), name: String },
    SetPointerProperty { id_name: String },
    RestoreInitialId { id_name: Option<String> },
    TagRedraw,
    UndoPush { name: String },
}

#[derive(Clone, Debug)]
pub struct DataDropper {
    pub owner_id: String,
    pub prop: String,
    pub idcode: String,
    pub idcode_name: String,
    pub init_id: Option<String>,
    pub is_undo: bool,
    pub name_pos: (i32, i32),
    pub name: String,
    pub sampled_id: Option<String>,
    pub actions: Vec<DataAction>,
}

impl DataDropper {
    pub fn new(owner_id: &str, prop: &str, idcode: &str, init_id: Option<String>) -> Self {
        Self { owner_id: owner_id.into(), prop: prop.into(), idcode: idcode.into(),
            idcode_name: idcode_name(idcode).unwrap_or("Data-Block").into(),
            init_id, is_undo: false, name_pos: (0, 0), name: String::new(),
            sampled_id: None, actions: Vec::new() }
    }
    pub fn draw_cb(&mut self) {
        if !self.name.is_empty() {
            self.actions.push(DataAction::DrawCursorText {
                pos: self.name_pos, name: self.name.clone() });
        }
        self.name.clear();
    }

    /// Resolve the ID under the cursor for the expected code.
    /// Returns (sampled id name, cursor label).
    pub fn sample(&self, hit: &CursorHit) -> (Option<String>, String) {
        match hit.space {
            SpaceType::View3d => {
                let Some((ob_name, data_code, data_name)) = &hit.object else {
                    return (None, String::new());
                };
                if self.idcode == "OB" {
                    if hit.poll_accepts {
                        return (Some(ob_name.clone()),
                                format!("{}: {}", self.idcode_name, ob_name));
                    }
                    return (None, format!("Incompatible, expected a {}", self.idcode_name));
                }
                match (data_code, data_name) {
                    (Some(code), Some(name)) if *code == self.idcode => {
                        if hit.poll_accepts {
                            (Some(name.clone()), format!("{}: {}", self.idcode_name, name))
                        } else {
                            (None, format!("Incompatible, expected a {}", self.idcode_name))
                        }
                    }
                    _ => (None, format!("Incompatible, expected a {}", self.idcode_name)),
                }
            }
            SpaceType::Outliner => {
                let Some((code, name)) = &hit.outliner_id else {
                    return (None, String::new());
                };
                if *code == self.idcode && hit.poll_accepts {
                    (Some(name.clone()), format!("{}: {}", self.idcode_name, name))
                } else {
                    (None, format!("Incompatible, expected a {}", self.idcode_name))
                }
            }
            SpaceType::Other => (None, String::new()),
        }
    }

    pub fn apply(&mut self, hit: &CursorHit, xy: (i32, i32)) -> bool {
        let (id, label) = self.sample(hit);
        self.name_pos = xy;
        self.name = label;
        if let Some(id) = &id {
            self.sampled_id = Some(id.clone());
            self.actions.push(DataAction::SetPointerProperty { id_name: id.clone() });
            self.actions.push(DataAction::TagRedraw);
            true
        } else {
            false
        }
    }
    pub fn invoke(&mut self) -> OperatorStatus {
        self.actions.push(DataAction::CursorModalSetEyedropper);
        self.actions.push(DataAction::AddModalHandler);
        OperatorStatus::RunningModal
    }
    pub fn cancel(&mut self) {
        self.actions.push(DataAction::RestoreInitialId { id_name: self.init_id.clone() });
        self.actions.push(DataAction::CursorModalRestore);
        self.actions.push(DataAction::TagRedraw);
    }
    fn finish(&mut self) {
        self.actions.push(DataAction::CursorModalRestore);
        if self.is_undo {
            self.actions.push(DataAction::UndoPush { name: "Eyedropper Data-Block".into() });
        }
    }
    pub fn modal(&mut self, modal_value: Option<i32>, mouse_move: bool,
                 hit: &CursorHit, xy: (i32, i32)) -> OperatorStatus {
        match modal_value {
            Some(1) => { self.cancel(); OperatorStatus::Cancelled }
            Some(2) => {
                if self.apply(hit, xy) { self.finish(); OperatorStatus::Finished }
                else { self.cancel(); OperatorStatus::Cancelled }
            }
            _ if mouse_move => { self.apply(hit, xy); OperatorStatus::RunningModal }
            _ => OperatorStatus::PassThrough,
        }
    }
    pub fn exec(&mut self, hit: &CursorHit) -> OperatorStatus {
        if self.apply(hit, (0, 0)) { self.finish(); OperatorStatus::Finished }
        else { OperatorStatus::Cancelled }
    }
}

/// Poll: active button is a search-menu pointer property button.
pub fn datadropper_poll(button_is_search_menu: bool, button_value_clear: bool,
                        prop_is_pointer: bool) -> bool {
    button_is_search_menu && button_value_clear && prop_is_pointer
}
/// Init resolves the expected ID code from the property pointer type.
pub fn datadropper_init(pointer_type_idcode: Option<&str>) -> Option<String> {
    pointer_type_idcode.filter(|c| idcode_name(c).is_some()).map(Into::into)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub invoke: &'static str, pub modal: &'static str, pub cancel: &'static str,
    pub exec: &'static str, pub poll: &'static str, pub flag: &'static str,
}
pub fn operator_type() -> OperatorType {
    OperatorType { name: "Eyedropper Data-Block", idname: "UI_OT_eyedropper_id",
        description: "Sample a data-block from the 3D View to store in a property",
        invoke: "datadropper_invoke", modal: "datadropper_modal", cancel: "datadropper_cancel",
        exec: "datadropper_exec", poll: "datadropper_poll",
        flag: "OPTYPE_UNDO | OPTYPE_BLOCKING | OPTYPE_INTERNAL" }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hit() -> CursorHit {
        CursorHit { space: SpaceType::View3d,
            object: Some(("Cube".into(), Some("ME".into()), Some("CubeMesh".into()))),
            outliner_id: None, poll_accepts: true }
    }
    #[test]
    fn sample_object_data_and_incompatible() {
        let mesh = DataDropper::new("Scene", "mesh", "ME", None);
        assert_eq!(mesh.sample(&hit()).0.as_deref(), Some("CubeMesh"));
        let object = DataDropper::new("Scene", "object", "OB", None);
        assert_eq!(object.sample(&hit()).0.as_deref(), Some("Cube"));
        let mat = DataDropper::new("Scene", "material", "MA", None);
        let (id, label) = mat.sample(&hit());
        assert!(id.is_none());
        assert_eq!(label, "Incompatible, expected a Material");
    }
    #[test]
    fn modal_confirm_and_cancel_restore() {
        let mut d = DataDropper::new("Scene", "mesh", "ME", Some("Old".into()));
        d.invoke();
        assert_eq!(d.modal(None, true, &hit(), (5, 5)), OperatorStatus::RunningModal);
        assert_eq!(d.sampled_id.as_deref(), Some("CubeMesh"));
        assert_eq!(d.modal(Some(1), false, &hit(), (5, 5)), OperatorStatus::Cancelled);
        assert!(d.actions.iter().any(|a| matches!(a,
            DataAction::RestoreInitialId { id_name: Some(n) } if n == "Old")));
        assert!(datadropper_poll(true, true, true));
        assert_eq!(datadropper_init(Some("ME")).as_deref(), Some("ME"));
        assert!(datadropper_init(Some("XX")).is_none());
    }
}
