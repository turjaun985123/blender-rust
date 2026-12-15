//! Keyframe channel draw-list construction for animation editors.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_keyframes_draw.hh";
pub const ORIGINAL_LINES: u32 = 163;
pub const STATUS: &str = "written-partial: channel draw-list model over stand-ins; GPU keyframe drawing recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "AnimData"),
    ("struct", "ChannelDrawList"),
    ("struct", "FCurve"),
    ("struct", "MaskLayer"),
    ("struct", "Object"),
    ("struct", "Scene"),
    ("struct", "View2D"),
    ("struct", "bAction"),
    ("struct", "bActionGroup"),
    ("struct", "bAnimContext"),
    ("struct", "bDopeSheet"),
    ("struct", "bGPDlayer"),
    ("struct", "GreasePencil"),
    ("struct", "GreasePencilLayer"),
    ("struct", "GreasePencilLayerTreeGroup"),
    ("struct", "KeyframeShaderBindings"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "draw_keyframe_shape", signature: "void draw_keyframe_shape(float x, float y, float size, bool sel, eBezTriple_KeyframeType key_type, eKeyframeShapeDrawOpts mode, float alpha, const KeyframeShaderBindings *sh_bindings, short handle_type, short extreme_type)", category: "draw" },
    FunctionSpec { name: "ED_add_fcurve_channel", signature: "void ED_add_fcurve_channel(ChannelDrawList *channel_list, bAnimListElem *ale, FCurve *fcu, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_action_group_channel", signature: "void ED_add_action_group_channel(ChannelDrawList *channel_list, bAnimListElem *ale, bActionGroup *agrp, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_action_layered_channel", signature: "void ED_add_action_layered_channel(ChannelDrawList *channel_list, bAnimContext *ac, bAnimListElem *ale, bAction *action, const float ypos, const float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_action_slot_channel", signature: "void ED_add_action_slot_channel(ChannelDrawList *channel_list, bAnimContext *ac, bAnimListElem *ale, animrig::Action &action, animrig::Slot &slot, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_object_channel", signature: "void ED_add_object_channel(ChannelDrawList *channel_list, bDopeSheet *ads, Object *ob, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_scene_channel", signature: "void ED_add_scene_channel(ChannelDrawList *channel_list, bDopeSheet *ads, Scene *sce, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_summary_channel", signature: "void ED_add_summary_channel(ChannelDrawList *channel_list, bAnimContext *ac, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_grease_pencil_cels_channel", signature: "void ED_add_grease_pencil_cels_channel(ChannelDrawList *channel_list, bDopeSheet *ads, const GreasePencilLayer *layer, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_grease_pencil_layer_group_channel", signature: "void ED_add_grease_pencil_layer_group_channel(ChannelDrawList *channel_list, bDopeSheet *ads, const GreasePencilLayerTreeGroup *layer_group, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_grease_pencil_datablock_channel", signature: "void ED_add_grease_pencil_datablock_channel(ChannelDrawList *channel_list, bAnimContext *ac, bAnimListElem *ale, const GreasePencil *grease_pencil, const float ypos, const float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_grease_pencil_layer_legacy_channel", signature: "void ED_add_grease_pencil_layer_legacy_channel(ChannelDrawList *channel_list, bDopeSheet *ads, bGPDlayer *gpl, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_add_mask_layer_channel", signature: "void ED_add_mask_layer_channel(ChannelDrawList *channel_list, bDopeSheet *ads, MaskLayer *masklay, float ypos, float yscale_fac, int saction_flag)", category: "editor" },
    FunctionSpec { name: "ED_channel_draw_list_create", signature: "ChannelDrawList * ED_channel_draw_list_create()", category: "draw" },
    FunctionSpec { name: "ED_channel_list_flush", signature: "void ED_channel_list_flush(ChannelDrawList *channel_list, View2D *v2d)", category: "editor" },
    FunctionSpec { name: "ED_channel_list_free", signature: "void ED_channel_list_free(ChannelDrawList *channel_list)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelDrawKind { FCurve, ActionGroup, ActionLayer, ActionSlot, Object, Scene,
    Summary, GreasePencilCels, GreasePencilLayerGroup, GreasePencilDatablock,
    GreasePencilLayerLegacy, MaskLayer }
#[derive(Clone, Debug)]
pub struct ChannelDrawEntry { pub kind: ChannelDrawKind, pub name: String, pub y: f32,
    pub height: f32, pub keyframes: Vec<f32> }
#[derive(Clone, Debug, Default)]
pub struct ChannelDrawList { pub entries: Vec<ChannelDrawEntry> }
impl ChannelDrawList {
    pub fn add_channel(&mut self, kind: ChannelDrawKind, name: &str, height: f32,
                       keyframes: Vec<f32>) {
        let y = self.entries.iter().map(|e| e.y + e.height).fold(0.0, f32::max);
        let mut keys = keyframes; keys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        self.entries.push(ChannelDrawEntry { kind, name: name.to_string(), y, height,
            keyframes: keys });
    }
    pub fn total_height(&self) -> f32 {
        self.entries.iter().map(|e| e.y + e.height).fold(0.0, f32::max)
    }
    pub fn entry_at_y(&self, y: f32) -> Option<&ChannelDrawEntry> {
        self.entries.iter().find(|e| y >= e.y && y < e.y + e.height)
    }
    /// Keyframe shape scale shrinks when keys are dense on screen.
    pub fn keyframe_shape_scale(&self, pixels_per_frame: f32) -> f32 {
        (pixels_per_frame / 10.0).clamp(0.35, 1.0)
    }
    pub fn flush(&mut self) -> Vec<HostAction> {
        let actions = self.entries.iter()
            .map(|_| HostAction::Notify("draw_keyframe_channel")).collect();
        self.entries.clear();
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("draw_keyframe_shape").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
