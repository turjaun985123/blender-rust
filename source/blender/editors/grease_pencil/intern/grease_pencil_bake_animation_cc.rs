//! Bake Object Transform to Grease Pencil operator: walk a frame
//! range (stepped, optionally restricted to selected keyframes),
//! copy every bake target's layer drawings into a new Grease Pencil
//! object under `<object>_<layer>` names, remap materials, transform
//! points into the target's space and optionally reproject.
//! Depsgraph evaluation, object creation and notifiers are recorded
//! as actions; frame/target/material logic is real over stand-ins.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/grease_pencil/intern/grease_pencil_bake_animation.cc";
pub const ORIGINAL_LINES: u32 = 384;
pub const STATUS: &str = "written";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const DIALOG_WIDTH: i32 = 250;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub invoke: &'static str,
    pub exec: &'static str,
    pub poll: &'static str,
}

pub const OPERATOR: OperatorDef = OperatorDef {
    name: "Bake Object Transform to Grease Pencil",
    idname: "GREASE_PENCIL_OT_bake_grease_pencil_animation",
    description: "Bake Grease Pencil object transform to Grease Pencil keyframes",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO,
    invoke: "bake_grease_pencil_animation_invoke",
    exec: "bake_grease_pencil_animation_exec",
    poll: "bake_grease_pencil_animation_poll",
};

/// `ReprojectMode` values as ordered in ED_grease_pencil.hh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ReprojectMode {
    Front = 0,
    Side = 1,
    Top = 2,
    View = 3,
    Cursor = 4,
    Surface = 5,
    Keep = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: ReprojectMode,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// `rna_grease_pencil_reproject_type_items` (no Surface item here).
pub const REPROJECT_ITEMS: &[EnumItem] = &[
    EnumItem { value: ReprojectMode::Keep, identifier: "KEEP", name: "No Reproject", description: "" },
    EnumItem { value: ReprojectMode::Front, identifier: "FRONT", name: "Front", description: "Reproject the strokes using the X-Z plane" },
    EnumItem { value: ReprojectMode::Side, identifier: "SIDE", name: "Side", description: "Reproject the strokes using the Y-Z plane" },
    EnumItem { value: ReprojectMode::Top, identifier: "TOP", name: "Top", description: "Reproject the strokes using the X-Y plane" },
    EnumItem { value: ReprojectMode::View, identifier: "VIEW", name: "View", description: "Reproject the strokes to end up on the same plane, as if drawn from the current viewpoint using 'Cursor' Stroke Placement" },
    EnumItem { value: ReprojectMode::Cursor, identifier: "CURSOR", name: "Cursor", description: "Reproject the strokes using the orientation of 3D cursor" },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntProperty {
    pub identifier: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default_value: i32,
    pub range: (i32, i32),
    pub update: Option<&'static str>,
}

pub const INT_PROPERTIES: &[IntProperty] = &[
    IntProperty { identifier: "frame_start", label: "Start Frame", description: "The start frame", default_value: 1, range: (1, 100000), update: None },
    IntProperty { identifier: "frame_end", label: "End Frame", description: "The end frame of animation", default_value: 250, range: (1, 100000), update: Some("ensure_valid_frame_end") },
    IntProperty { identifier: "step", label: "Step", description: "Step between generated frames", default_value: 1, range: (1, 100), update: None },
    IntProperty { identifier: "frame_target", label: "Target Frame", description: "Destination frame", default_value: 1, range: (1, 100000), update: None },
];
/// Bool property between `step` and `frame_target` upstream.
pub const ONLY_SELECTED_PROPERTY: (&str, &str, &str) = (
    "only_selected",
    "Only Selected Keyframes",
    "Convert only selected keyframes",
);
/// Enum property `project_type`, default Keep.
pub const PROJECT_TYPE_PROPERTY: (&str, &str, ReprojectMode) =
    ("project_type", "Projection Type", ReprojectMode::Keep);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BakeProps {
    pub frame_start: i32,
    pub frame_end: i32,
    pub step: i32,
    pub only_selected: bool,
    pub frame_target: i32,
    pub project_type: ReprojectMode,
}

impl Default for BakeProps {
    fn default() -> Self {
        Self {
            frame_start: 1,
            frame_end: 250,
            step: 1,
            only_selected: false,
            frame_target: 1,
            project_type: ReprojectMode::Keep,
        }
    }
}

/// `ensure_valid_frame_end` update callback.
pub fn ensure_valid_frame_end(props: &mut BakeProps) {
    if props.frame_end <= props.frame_start {
        props.frame_end = props.frame_start + 1;
    }
}

/// Invoke-time clamping: unset start/end are pulled inside the scene
/// range; then the props dialog pops up (recorded by the caller).
pub fn invoke_clamp(
    props: &mut BakeProps,
    frame_start_is_set: bool,
    frame_end_is_set: bool,
    scene_start: i32,
    scene_end: i32,
) {
    if !frame_start_is_set && props.frame_start < scene_start {
        props.frame_start = scene_start;
    }
    if !frame_end_is_set && props.frame_end > scene_end {
        props.frame_end = scene_end;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    GreasePencil,
    Empty,
    Other,
}

/// Stand-in object for target collection: empties contribute their
/// Grease Pencil duplicates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BakeCandidate {
    pub name: String,
    pub object_type: ObjectType,
    pub duplicates: Vec<BakeCandidate>,
}

/// `get_bake_targets`: active object first, then selected objects
/// (skipping the active one again); Grease Pencil objects are taken
/// directly, empties expand to their Grease Pencil duplicates.
pub fn get_bake_targets(active: &BakeCandidate, selected: &[BakeCandidate]) -> Vec<String> {
    fn collect(candidate: &BakeCandidate, out: &mut Vec<String>) {
        match candidate.object_type {
            ObjectType::GreasePencil => out.push(candidate.name.clone()),
            ObjectType::Empty => {
                for duplicate in &candidate.duplicates {
                    if duplicate.object_type == ObjectType::GreasePencil {
                        out.push(duplicate.name.clone());
                    }
                }
            }
            ObjectType::Other => {}
        }
    }
    let mut targets = Vec::new();
    collect(active, &mut targets);
    for object in selected {
        if object.name == active.name {
            continue;
        }
        collect(object, &mut targets);
    }
    targets
}

/// `get_selected_object_keyframes`: integer frames of selected
/// F-Curve keys across all targets, as a sorted set.
pub fn selected_keyframes(keys: &[(f32, bool)]) -> Vec<i32> {
    let mut frames: Vec<i32> = keys
        .iter()
        .filter(|(_, selected)| *selected)
        .map(|(frame, _)| *frame as i32)
        .collect();
    frames.sort_unstable();
    frames.dedup();
    frames
}

/// Poll: active object in object mode, Grease Pencil or empty, and a
/// current area with a space type.
pub fn poll(
    has_active: bool,
    object_mode: bool,
    object_type: ObjectType,
    has_area_with_space: bool,
) -> bool {
    has_active
        && object_mode
        && matches!(object_type, ObjectType::GreasePencil | ObjectType::Empty)
        && has_area_with_space
}

/// Frames actually baked: scene-clamped range, every `step`-th frame
/// plus always the end frame, minus selected-keyframe frames when
/// `only_selected` (upstream skips frames that ARE selected keys).
pub fn bake_frames(props: &BakeProps, scene_start: i32, scene_end: i32, selected: &[i32]) -> Vec<i32> {
    let frame_start = scene_start.max(props.frame_start);
    let frame_end = scene_end.min(props.frame_end);
    let step = props.step.max(1);
    (frame_start..=frame_end)
        .filter(|frame| (frame - frame_start) % step == 0 || *frame == frame_end)
        .filter(|frame| !(props.only_selected && selected.contains(frame)))
        .collect()
}

/// Target layer name: `<object>_<layer>` (ID name without prefix).
pub fn target_layer_name(object_name: &str, layer_name: &str) -> String {
    format!("{object_name}_{layer_name}")
}

/// Material remap for one copied drawing: for each curve's source
/// material, find it in the target slots or append it, returning the
/// new per-curve indices and the materials that had to be added.
pub fn remap_materials(
    target_slots: &mut Vec<String>,
    curve_materials: &[&str],
) -> (Vec<i32>, Vec<String>) {
    let mut indices = Vec::with_capacity(curve_materials.len());
    let mut added = Vec::new();
    for material in curve_materials {
        match target_slots.iter().position(|slot| slot == material) {
            Some(index) => indices.push(index as i32),
            None => {
                target_slots.push(material.to_string());
                added.push(material.to_string());
                indices.push((target_slots.len() - 1) as i32);
            }
        }
    }
    (indices, added)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    PropsDialog { width: i32, title: &'static str, confirm: &'static str },
    AddGreasePencilObject { local_view_bits: u8 },
    CursorWait(bool),
    SetSceneFrame(i32),
    UpdateDepsgraphForNewFrame,
    AddLayer { name: String },
    InsertFrame { layer: String, frame_number: i32 },
    CopyDrawing { layer: String, source_frame: i32 },
    AddMaterialSlot { material: String },
    Reproject { mode: ReprojectMode },
    RestoreSceneFrame(i32),
    TagRelations,
    TagSceneSelect,
    TagTargetSyncToEval,
    Notify { category: &'static str },
}

/// One source layer's contribution at one frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLayerFrame {
    pub object_name: String,
    pub layer_name: String,
    pub has_frame: bool,
    pub curve_materials: Vec<String>,
}

/// Exec plan over stand-ins: create the target object, then per baked
/// frame ensure layers, insert offset frames, copy drawings (only
/// when the source layer has a frame there), add missing materials
/// and reproject unless Keep; finally restore the prior frame and
/// tag/notify. Returns the actions in upstream order.
pub fn exec_plan(
    props: &BakeProps,
    scene_start: i32,
    scene_end: i32,
    prior_frame: i32,
    local_view_bits: u8,
    selected: &[i32],
    layers: &[SourceLayerFrame],
) -> Vec<Action> {
    let frame_start = scene_start.max(props.frame_start);
    let frame_offset = props.frame_target - frame_start;
    let mut actions = vec![
        Action::AddGreasePencilObject { local_view_bits },
        Action::CursorWait(true),
    ];
    let mut known_layers: Vec<String> = Vec::new();
    let mut target_slots: Vec<String> = Vec::new();
    for frame in bake_frames(props, scene_start, scene_end, selected) {
        actions.push(Action::SetSceneFrame(frame));
        actions.push(Action::UpdateDepsgraphForNewFrame);
        for layer in layers {
            let name = target_layer_name(&layer.object_name, &layer.layer_name);
            if !known_layers.contains(&name) {
                known_layers.push(name.clone());
                actions.push(Action::AddLayer { name: name.clone() });
            }
            if !layer.has_frame {
                continue;
            }
            actions.push(Action::InsertFrame {
                layer: name.clone(),
                frame_number: frame + frame_offset,
            });
            actions.push(Action::CopyDrawing {
                layer: name.clone(),
                source_frame: frame,
            });
            let materials: Vec<&str> = layer.curve_materials.iter().map(String::as_str).collect();
            let (_, added) = remap_materials(&mut target_slots, &materials);
            for material in added {
                actions.push(Action::AddMaterialSlot { material });
            }
            if props.project_type != ReprojectMode::Keep {
                actions.push(Action::Reproject { mode: props.project_type });
            }
        }
    }
    actions.push(Action::RestoreSceneFrame(prior_frame));
    actions.push(Action::UpdateDepsgraphForNewFrame);
    actions.push(Action::TagRelations);
    actions.push(Action::TagSceneSelect);
    actions.push(Action::TagTargetSyncToEval);
    actions.push(Action::Notify { category: "NC_OBJECT | NA_ADDED" });
    actions.push(Action::Notify { category: "NC_SCENE | ND_OB_ACTIVE" });
    actions.push(Action::CursorWait(false));
    actions
}

/// `ED_operatortypes_grease_pencil_bake_animation`.
pub fn registered_operators() -> Vec<&'static str> {
    vec![OPERATOR.idname]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn props_and_clamps() {
        let mut props = BakeProps::default();
        props.frame_start = 10;
        props.frame_end = 10;
        ensure_valid_frame_end(&mut props);
        assert_eq!(props.frame_end, 11);
        let mut props = BakeProps::default();
        invoke_clamp(&mut props, false, false, 5, 100);
        assert_eq!((props.frame_start, props.frame_end), (5, 100));
        let mut props = BakeProps::default();
        invoke_clamp(&mut props, true, true, 5, 100);
        assert_eq!((props.frame_start, props.frame_end), (1, 250));
        assert_eq!(REPROJECT_ITEMS.len(), 6);
        assert_eq!(INT_PROPERTIES[1].update, Some("ensure_valid_frame_end"));
    }

    #[test]
    fn targets_and_frames() {
        let gp = |name: &str| BakeCandidate {
            name: name.into(),
            object_type: ObjectType::GreasePencil,
            duplicates: vec![],
        };
        let empty = BakeCandidate {
            name: "Empty".into(),
            object_type: ObjectType::Empty,
            duplicates: vec![gp("Dup"), BakeCandidate {
                name: "Mesh".into(),
                object_type: ObjectType::Other,
                duplicates: vec![],
            }],
        };
        let active = gp("Active");
        let targets = get_bake_targets(&active, &[gp("Active"), empty, gp("Other")]);
        assert_eq!(targets, vec!["Active", "Dup", "Other"]);

        let props = BakeProps { frame_start: 1, frame_end: 10, step: 3, ..Default::default() };
        assert_eq!(bake_frames(&props, 1, 250, &[]), vec![1, 4, 7, 10]);
        let props = BakeProps { only_selected: true, ..props };
        assert_eq!(bake_frames(&props, 1, 250, &[4]), vec![1, 7, 10]);
        assert_eq!(selected_keyframes(&[(4.0, true), (4.9, true), (7.0, false)]), vec![4]);
        assert!(poll(true, true, ObjectType::Empty, true));
        assert!(!poll(true, false, ObjectType::Empty, true));
    }

    #[test]
    fn exec_plan_shape() {
        let props = BakeProps { frame_start: 1, frame_end: 2, frame_target: 11, ..Default::default() };
        let layers = vec![SourceLayerFrame {
            object_name: "GP".into(),
            layer_name: "Lines".into(),
            has_frame: true,
            curve_materials: vec!["Black".into(), "Red".into(), "Black".into()],
        }];
        let actions = exec_plan(&props, 1, 250, 42, 0, &[], &layers);
        assert!(actions.contains(&Action::AddLayer { name: "GP_Lines".into() }));
        assert!(actions.contains(&Action::InsertFrame { layer: "GP_Lines".into(), frame_number: 11 }));
        assert!(actions.contains(&Action::InsertFrame { layer: "GP_Lines".into(), frame_number: 12 }));
        assert_eq!(
            actions.iter().filter(|a| matches!(a, Action::AddMaterialSlot { .. })).count(),
            2
        );
        assert!(actions.contains(&Action::RestoreSceneFrame(42)));
        assert_eq!(actions.last(), Some(&Action::CursorWait(false)));
    }
}
