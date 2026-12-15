//! Rust port of `source/blender/editors/screen/screen_context.cc`.
//! The screen context: member directory table and dispatch over a
//! stand-in context (scene objects, bones, actions, f-curves, strips,
//! markers). Each member resolves to a single value, a list, or
//! not-found, mirroring `eContextResult`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/screen_context.cc";
pub const ORIGINAL_LINES: u32 = 1411;
pub const STATUS: &str = "written";

/// `screen_context_dir`: members advertised for documentation/dir
/// queries. Note it lists `view_layer`, which has no screen-level
/// callback (resolved by the window-manager context instead).
pub const SCREEN_CONTEXT_DIR: &[&str] = &[
    "scene",
    "view_layer",
    "dynamic_override",
    "visible_objects",
    "selectable_objects",
    "selected_objects",
    "editable_objects",
    "selected_editable_objects",
    "objects_in_mode",
    "objects_in_mode_unique_data",
    "visible_bones",
    "editable_bones",
    "selected_bones",
    "selected_editable_bones",
    "visible_pose_bones",
    "selected_pose_bones",
    "selected_pose_bones_from_active_object",
    "active_bone",
    "active_pose_bone",
    "active_object",
    "object",
    "edit_object",
    "sculpt_object",
    "vertex_paint_object",
    "weight_paint_object",
    "image_paint_object",
    "particle_edit_object",
    "pose_object",
    "active_nla_track",
    "active_nla_strip",
    "selected_nla_strips",
    "selected_movieclip_tracks",
    "annotation_data",
    "annotation_data_owner",
    "active_annotation_layer",
    "grease_pencil",
    "active_operator",
    "active_action",
    "selected_visible_actions",
    "selected_editable_actions",
    "visible_fcurves",
    "editable_fcurves",
    "selected_visible_fcurves",
    "selected_editable_fcurves",
    "active_editable_fcurve",
    "selected_editable_keyframes",
    "ui_list",
    "property",
    "asset_library_reference",
    "active_strip",
    "strips",
    "selected_strips",
    "selected_editable_strips",
    "sequencer_scene",
    "markers",
    "selected_markers",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectMode {
    Object,
    Edit,
    Sculpt,
    VertexPaint,
    WeightPaint,
    ImagePaint,
    ParticleEdit,
    Pose,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectInfo {
    pub id: usize,
    pub data_id: usize,
    pub visible: bool,
    pub selectable: bool,
    pub selected: bool,
    pub editable: bool,
    pub mode: ObjectMode,
    pub is_armature: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoneInfo {
    pub id: usize,
    pub object_id: usize,
    pub visible: bool,
    pub selected: bool,
    pub editable: bool,
    pub pose_selected: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActionInfo {
    pub id: usize,
    pub visible: bool,
    pub editable: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FCurveInfo {
    pub id: usize,
    pub visible: bool,
    pub editable: bool,
    pub selected: bool,
    pub keyframes: Vec<(usize, bool, bool)>, // id, selected, editable
}

#[derive(Debug, Clone, PartialEq)]
pub struct StripInfo {
    pub id: usize,
    pub selected: bool,
    pub editable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarkerInfo {
    pub id: usize,
    pub selected: bool,
}

/// Stand-in `bContext` slice the screen callbacks read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScreenContext {
    pub scene: Option<usize>,
    pub sequencer_scene: Option<usize>,
    pub dynamic_override: Option<usize>,
    pub objects: Vec<ObjectInfo>,
    pub active_object: Option<usize>,
    pub bones: Vec<BoneInfo>,
    pub active_bone: Option<usize>,
    pub active_pose_bone: Option<usize>,
    pub active_nla_track: Option<usize>,
    pub active_nla_strip: Option<usize>,
    pub selected_nla_strips: Vec<usize>,
    pub selected_movieclip_tracks: Vec<usize>,
    pub annotation_data: Option<usize>,
    pub annotation_data_owner: Option<usize>,
    pub active_annotation_layer: Option<usize>,
    pub grease_pencil: Option<usize>,
    pub active_operator: Option<usize>,
    pub actions: Vec<ActionInfo>,
    pub active_action: Option<usize>,
    pub fcurves: Vec<FCurveInfo>,
    pub ui_list: Option<usize>,
    pub property: Option<usize>,
    pub asset_library_reference: Option<usize>,
    pub strips: Vec<StripInfo>,
    pub active_strip: Option<usize>,
    pub markers: Vec<MarkerInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextValue {
    Single(Option<usize>),
    List(Vec<usize>),
    Dir(&'static [&'static str]),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextResult {
    Ok(ContextValue),
    MemberNotFound,
}

fn single(v: Option<usize>) -> ContextResult {
    ContextResult::Ok(ContextValue::Single(v))
}

fn list(v: Vec<usize>) -> ContextResult {
    ContextResult::Ok(ContextValue::List(v))
}

impl ScreenContext {
    fn object_ids(&self, pred: impl Fn(&ObjectInfo) -> bool) -> Vec<usize> {
        self.objects.iter().filter(|o| pred(o)).map(|o| o.id).collect()
    }
    fn active(&self) -> Option<&ObjectInfo> {
        self.objects.iter().find(|o| Some(o.id) == self.active_object)
    }
    fn object_in_mode(&self, mode: ObjectMode) -> Option<usize> {
        self.active().filter(|o| o.mode == mode).map(|o| o.id)
    }
    fn bone_ids(&self, pred: impl Fn(&BoneInfo) -> bool) -> Vec<usize> {
        self.bones.iter().filter(|b| pred(b)).map(|b| b.id).collect()
    }
}

/// Member -> callback dispatch table (names only; behaviour in
/// `ed_screen_context`). Every dir member except `view_layer` appears.
pub const CONTEXT_CALLBACKS: &[&str] = &[
    "scene",
    "dynamic_override",
    "visible_objects",
    "selectable_objects",
    "selected_objects",
    "selected_editable_objects",
    "editable_objects",
    "objects_in_mode",
    "objects_in_mode_unique_data",
    "visible_bones",
    "editable_bones",
    "selected_bones",
    "selected_editable_bones",
    "visible_pose_bones",
    "selected_pose_bones",
    "selected_pose_bones_from_active_object",
    "active_bone",
    "active_pose_bone",
    "active_object",
    "object",
    "edit_object",
    "sculpt_object",
    "vertex_paint_object",
    "weight_paint_object",
    "image_paint_object",
    "particle_edit_object",
    "pose_object",
    "active_nla_track",
    "active_nla_strip",
    "selected_nla_strips",
    "selected_movieclip_tracks",
    "annotation_data",
    "annotation_data_owner",
    "active_annotation_layer",
    "grease_pencil",
    "active_operator",
    "active_action",
    "selected_visible_actions",
    "selected_editable_actions",
    "editable_fcurves",
    "visible_fcurves",
    "selected_editable_fcurves",
    "selected_visible_fcurves",
    "active_editable_fcurve",
    "selected_editable_keyframes",
    "asset_library_reference",
    "ui_list",
    "property",
    "active_strip",
    "strips",
    "selected_strips",
    "selected_editable_strips",
    "sequencer_scene",
    "markers",
    "selected_markers",
];

pub fn has_callback(member: &str) -> bool {
    CONTEXT_CALLBACKS.contains(&member)
}

/// `ed_screen_context`: dir query returns the directory; known member
/// resolves through its callback; anything else is not-found.
pub fn ed_screen_context(ctx: &ScreenContext, member: &str, is_dir_query: bool) -> ContextResult {
    if is_dir_query {
        return ContextResult::Ok(ContextValue::Dir(SCREEN_CONTEXT_DIR));
    }
    match member {
        "scene" => single(ctx.scene),
        "dynamic_override" => single(ctx.dynamic_override),
        "visible_objects" => list(ctx.object_ids(|o| o.visible)),
        "selectable_objects" => list(ctx.object_ids(|o| o.visible && o.selectable)),
        "selected_objects" => list(ctx.object_ids(|o| o.visible && o.selected)),
        "editable_objects" => list(ctx.object_ids(|o| o.visible && o.editable)),
        "selected_editable_objects" => {
            list(ctx.object_ids(|o| o.visible && o.selected && o.editable))
        }
        "objects_in_mode" => {
            let mode = ctx.active().map(|o| o.mode);
            list(match mode {
                Some(m) if m != ObjectMode::Object => {
                    ctx.object_ids(|o| o.visible && o.mode == m)
                }
                _ => Vec::new(),
            })
        }
        "objects_in_mode_unique_data" => {
            let mode = ctx.active().map(|o| o.mode);
            let mut seen: Vec<usize> = Vec::new();
            let mut out = Vec::new();
            if let Some(m) = mode {
                if m != ObjectMode::Object {
                    for o in ctx.objects.iter().filter(|o| o.visible && o.mode == m) {
                        if !seen.contains(&o.data_id) {
                            seen.push(o.data_id);
                            out.push(o.id);
                        }
                    }
                }
            }
            list(out)
        }
        "visible_bones" => list(ctx.bone_ids(|b| b.visible)),
        "editable_bones" => list(ctx.bone_ids(|b| b.visible && b.editable)),
        "selected_bones" => list(ctx.bone_ids(|b| b.visible && b.selected)),
        "selected_editable_bones" => {
            list(ctx.bone_ids(|b| b.visible && b.selected && b.editable))
        }
        "visible_pose_bones" => list(ctx.bone_ids(|b| b.visible)),
        "selected_pose_bones" => list(ctx.bone_ids(|b| b.visible && b.pose_selected)),
        "selected_pose_bones_from_active_object" => list(ctx.bone_ids(|b| {
            b.visible && b.pose_selected && Some(b.object_id) == ctx.active_object
        })),
        "active_bone" => single(ctx.active_bone),
        "active_pose_bone" => single(ctx.active_pose_bone),
        "active_object" | "object" => single(ctx.active_object),
        "edit_object" => single(ctx.object_in_mode(ObjectMode::Edit)),
        "sculpt_object" => single(ctx.object_in_mode(ObjectMode::Sculpt)),
        "vertex_paint_object" => single(ctx.object_in_mode(ObjectMode::VertexPaint)),
        "weight_paint_object" => single(ctx.object_in_mode(ObjectMode::WeightPaint)),
        "image_paint_object" => single(ctx.object_in_mode(ObjectMode::ImagePaint)),
        "particle_edit_object" => single(ctx.object_in_mode(ObjectMode::ParticleEdit)),
        "pose_object" => single(ctx.object_in_mode(ObjectMode::Pose)),
        "active_nla_track" => single(ctx.active_nla_track),
        "active_nla_strip" => single(ctx.active_nla_strip),
        "selected_nla_strips" => list(ctx.selected_nla_strips.clone()),
        "selected_movieclip_tracks" => list(ctx.selected_movieclip_tracks.clone()),
        "annotation_data" => single(ctx.annotation_data),
        "annotation_data_owner" => single(ctx.annotation_data_owner),
        "active_annotation_layer" => single(ctx.active_annotation_layer),
        "grease_pencil" => single(ctx.grease_pencil),
        "active_operator" => single(ctx.active_operator),
        "active_action" => single(ctx.active_action),
        "selected_visible_actions" => list(
            ctx.actions
                .iter()
                .filter(|a| a.selected && a.visible)
                .map(|a| a.id)
                .collect(),
        ),
        "selected_editable_actions" => list(
            ctx.actions
                .iter()
                .filter(|a| a.selected && a.editable)
                .map(|a| a.id)
                .collect(),
        ),
        "visible_fcurves" => list(
            ctx.fcurves.iter().filter(|f| f.visible).map(|f| f.id).collect(),
        ),
        "editable_fcurves" => list(
            ctx.fcurves
                .iter()
                .filter(|f| f.visible && f.editable)
                .map(|f| f.id)
                .collect(),
        ),
        "selected_visible_fcurves" => list(
            ctx.fcurves
                .iter()
                .filter(|f| f.selected && f.visible)
                .map(|f| f.id)
                .collect(),
        ),
        "selected_editable_fcurves" => list(
            ctx.fcurves
                .iter()
                .filter(|f| f.selected && f.editable)
                .map(|f| f.id)
                .collect(),
        ),
        "active_editable_fcurve" => single(
            ctx.fcurves
                .iter()
                .find(|f| f.selected && f.editable)
                .map(|f| f.id),
        ),
        "selected_editable_keyframes" => list(
            ctx.fcurves
                .iter()
                .filter(|f| f.editable)
                .flat_map(|f| f.keyframes.iter())
                .filter(|(_, sel, ed)| *sel && *ed)
                .map(|(id, _, _)| *id)
                .collect(),
        ),
        "asset_library_reference" => single(ctx.asset_library_reference),
        "ui_list" => single(ctx.ui_list),
        "property" => single(ctx.property),
        "active_strip" => single(ctx.active_strip),
        "strips" => list(ctx.strips.iter().map(|s| s.id).collect()),
        "selected_strips" => {
            list(ctx.strips.iter().filter(|s| s.selected).map(|s| s.id).collect())
        }
        "selected_editable_strips" => list(
            ctx.strips
                .iter()
                .filter(|s| s.selected && s.editable)
                .map(|s| s.id)
                .collect(),
        ),
        "sequencer_scene" => single(ctx.sequencer_scene.or(ctx.scene)),
        "markers" => list(ctx.markers.iter().map(|m| m.id).collect()),
        "selected_markers" => {
            list(ctx.markers.iter().filter(|m| m.selected).map(|m| m.id).collect())
        }
        _ => ContextResult::MemberNotFound,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> ScreenContext {
        let obj = |id, data, sel, mode| ObjectInfo {
            id,
            data_id: data,
            visible: true,
            selectable: true,
            selected: sel,
            editable: true,
            mode,
            is_armature: false,
        };
        ScreenContext {
            scene: Some(1),
            objects: vec![
                obj(10, 100, true, ObjectMode::Edit),
                obj(11, 100, false, ObjectMode::Edit), // shared data
                obj(12, 101, true, ObjectMode::Object),
            ],
            active_object: Some(10),
            bones: vec![BoneInfo {
                id: 5,
                object_id: 10,
                visible: true,
                selected: true,
                editable: true,
                pose_selected: true,
            }],
            markers: vec![MarkerInfo { id: 1, selected: true }, MarkerInfo { id: 2, selected: false }],
            ..Default::default()
        }
    }

    #[test]
    fn dispatch_and_filters() {
        let c = ctx();
        assert_eq!(
            ed_screen_context(&c, "selected_objects", false),
            ContextResult::Ok(ContextValue::List(vec![10, 12]))
        );
        assert_eq!(
            ed_screen_context(&c, "objects_in_mode_unique_data", false),
            ContextResult::Ok(ContextValue::List(vec![10]))
        );
        assert_eq!(
            ed_screen_context(&c, "edit_object", false),
            ContextResult::Ok(ContextValue::Single(Some(10)))
        );
        assert_eq!(
            ed_screen_context(&c, "sculpt_object", false),
            ContextResult::Ok(ContextValue::Single(None))
        );
        assert_eq!(ed_screen_context(&c, "nope", false), ContextResult::MemberNotFound);
        assert_eq!(ed_screen_context(&c, "view_layer", false), ContextResult::MemberNotFound);
    }

    #[test]
    fn dir_table_consistency() {
        for member in SCREEN_CONTEXT_DIR {
            if *member != "view_layer" {
                assert!(has_callback(member), "missing callback {member}");
            }
        }
        match ed_screen_context(&ctx(), "", true) {
            ContextResult::Ok(ContextValue::Dir(d)) => assert_eq!(d.len(), SCREEN_CONTEXT_DIR.len()),
            _ => panic!("dir query failed"),
        }
    }
}
