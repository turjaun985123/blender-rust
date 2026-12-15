//! Sorted keyframe list (Keylist) built from channels for editing operations.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_keyframes_keylist.hh";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str = "written-partial: keylist sorting/lookup logic over stand-ins; channel traversal recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eActKeyBlock_Hold {
    ACTKEYBLOCK_FLAG_MOVING_HOLD = 1 << 0,
    ACTKEYBLOCK_FLAG_STATIC_HOLD = 1 << 1,
    ACTKEYBLOCK_FLAG_ANY_HOLD = 1 << 2,
    ACTKEYBLOCK_FLAG_GPENCIL = 1 << 4,
    ACTKEYBLOCK_FLAG_IPO_LINEAR = 1 << 5,
    ACTKEYBLOCK_FLAG_IPO_CONSTANT = 1 << 6,
    ACTKEYBLOCK_FLAG_IPO_OTHER = 1 << 7,
}
impl eActKeyBlock_Hold {
    pub const ALL: &[eActKeyBlock_Hold] = &[
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_MOVING_HOLD,
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_STATIC_HOLD,
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_ANY_HOLD,
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_GPENCIL,
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_IPO_LINEAR,
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_IPO_CONSTANT,
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_IPO_OTHER,
    ];
    pub fn name(self) -> &'static str { match self {
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_MOVING_HOLD => "ACTKEYBLOCK_FLAG_MOVING_HOLD",
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_STATIC_HOLD => "ACTKEYBLOCK_FLAG_STATIC_HOLD",
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_ANY_HOLD => "ACTKEYBLOCK_FLAG_ANY_HOLD",
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_GPENCIL => "ACTKEYBLOCK_FLAG_GPENCIL",
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_IPO_LINEAR => "ACTKEYBLOCK_FLAG_IPO_LINEAR",
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_IPO_CONSTANT => "ACTKEYBLOCK_FLAG_IPO_CONSTANT",
        eActKeyBlock_Hold::ACTKEYBLOCK_FLAG_IPO_OTHER => "ACTKEYBLOCK_FLAG_IPO_OTHER",
    } }
    pub fn from_name(name: &str) -> Option<eActKeyBlock_Hold> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyframeShapeDrawOpts {
    KEYFRAME_SHAPE_FRAME = 0,
    KEYFRAME_SHAPE_INSIDE,
    KEYFRAME_SHAPE_BOTH,
}
impl eKeyframeShapeDrawOpts {
    pub const ALL: &[eKeyframeShapeDrawOpts] = &[
        eKeyframeShapeDrawOpts::KEYFRAME_SHAPE_FRAME,
        eKeyframeShapeDrawOpts::KEYFRAME_SHAPE_INSIDE,
        eKeyframeShapeDrawOpts::KEYFRAME_SHAPE_BOTH,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyframeShapeDrawOpts::KEYFRAME_SHAPE_FRAME => "KEYFRAME_SHAPE_FRAME",
        eKeyframeShapeDrawOpts::KEYFRAME_SHAPE_INSIDE => "KEYFRAME_SHAPE_INSIDE",
        eKeyframeShapeDrawOpts::KEYFRAME_SHAPE_BOTH => "KEYFRAME_SHAPE_BOTH",
    } }
    pub fn from_name(name: &str) -> Option<eKeyframeShapeDrawOpts> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyframeHandleDrawOpts {
    KEYFRAME_HANDLE_NONE = 0,
    KEYFRAME_HANDLE_AUTO_CLAMP,
    KEYFRAME_HANDLE_AUTO,
    KEYFRAME_HANDLE_VECTOR,
    KEYFRAME_HANDLE_ALIGNED,
    KEYFRAME_HANDLE_FREE,
}
impl eKeyframeHandleDrawOpts {
    pub const ALL: &[eKeyframeHandleDrawOpts] = &[
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_NONE,
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_AUTO_CLAMP,
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_AUTO,
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_VECTOR,
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_ALIGNED,
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_FREE,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_NONE => "KEYFRAME_HANDLE_NONE",
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_AUTO_CLAMP => "KEYFRAME_HANDLE_AUTO_CLAMP",
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_AUTO => "KEYFRAME_HANDLE_AUTO",
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_VECTOR => "KEYFRAME_HANDLE_VECTOR",
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_ALIGNED => "KEYFRAME_HANDLE_ALIGNED",
        eKeyframeHandleDrawOpts::KEYFRAME_HANDLE_FREE => "KEYFRAME_HANDLE_FREE",
    } }
    pub fn from_name(name: &str) -> Option<eKeyframeHandleDrawOpts> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyframeExtremeDrawOpts {
    KEYFRAME_EXTREME_NONE = 0,
    KEYFRAME_EXTREME_MIN = 1 << 0,
    KEYFRAME_EXTREME_MAX = 1 << 1,
    KEYFRAME_EXTREME_MIXED = 1 << 2,
    KEYFRAME_EXTREME_FLAT = 1 << 3,
}
impl eKeyframeExtremeDrawOpts {
    pub const ALL: &[eKeyframeExtremeDrawOpts] = &[
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_NONE,
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_MIN,
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_MAX,
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_MIXED,
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_FLAT,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_NONE => "KEYFRAME_EXTREME_NONE",
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_MIN => "KEYFRAME_EXTREME_MIN",
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_MAX => "KEYFRAME_EXTREME_MAX",
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_MIXED => "KEYFRAME_EXTREME_MIXED",
        eKeyframeExtremeDrawOpts::KEYFRAME_EXTREME_FLAT => "KEYFRAME_EXTREME_FLAT",
    } }
    pub fn from_name(name: &str) -> Option<eKeyframeExtremeDrawOpts> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "AnimData"),
    ("struct", "CacheFile"),
    ("struct", "FCurve"),
    ("struct", "GreasePencil"),
    ("struct", "GreasePencilLayer"),
    ("struct", "GreasePencilLayerTreeGroup"),
    ("struct", "MaskLayer"),
    ("struct", "Object"),
    ("struct", "Scene"),
    ("struct", "Strip"),
    ("struct", "bAction"),
    ("struct", "bActionGroup"),
    ("struct", "bAnimContext"),
    ("struct", "bDopeSheet"),
    ("struct", "bGPDlayer"),
    ("struct", "bGPdata"),
    ("class", "Action"),
    ("class", "Slot"),
    ("struct", "AnimKeylist"),
    ("struct", "ActKeyBlockInfo"),
    ("struct", "ActKeyColumn"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_keylist_create", signature: "AnimKeylist * ED_keylist_create()", category: "editor" },
    FunctionSpec { name: "ED_keylist_free", signature: "void ED_keylist_free(AnimKeylist *keylist)", category: "editor" },
    FunctionSpec { name: "ED_keylist_prepare_for_direct_access", signature: "void ED_keylist_prepare_for_direct_access(AnimKeylist *keylist)", category: "editor" },
    FunctionSpec { name: "ED_keylist_find_exact", signature: "const ActKeyColumn * ED_keylist_find_exact(const AnimKeylist *keylist, float cfra)", category: "editor" },
    FunctionSpec { name: "ED_keylist_find_next", signature: "const ActKeyColumn * ED_keylist_find_next(const AnimKeylist *keylist, float cfra)", category: "editor" },
    FunctionSpec { name: "ED_keylist_find_prev", signature: "const ActKeyColumn * ED_keylist_find_prev(const AnimKeylist *keylist, float cfra)", category: "editor" },
    FunctionSpec { name: "ED_keylist_find_closest", signature: "const ActKeyColumn * ED_keylist_find_closest(const AnimKeylist *keylist, float cfra)", category: "editor" },
    FunctionSpec { name: "ED_keylist_find_any_between", signature: "const ActKeyColumn * ED_keylist_find_any_between(const AnimKeylist *keylist, const Bounds<float> frame_range)", category: "editor" },
    FunctionSpec { name: "ED_keylist_is_empty", signature: "bool ED_keylist_is_empty(const AnimKeylist *keylist)", category: "editor" },
    FunctionSpec { name: "ED_keylist_listbase", signature: "const ListBaseT<ActKeyColumn> * ED_keylist_listbase(const AnimKeylist *keylist)", category: "editor" },
    FunctionSpec { name: "ED_keylist_all_keys_frame_range", signature: "bool ED_keylist_all_keys_frame_range(const AnimKeylist *keylist, Bounds<float> *r_frame_range)", category: "editor" },
    FunctionSpec { name: "ED_keylist_selected_keys_frame_range", signature: "bool ED_keylist_selected_keys_frame_range(const AnimKeylist *keylist, Bounds<float> *r_frame_range)", category: "selection" },
    FunctionSpec { name: "ED_keylist_array", signature: "const ActKeyColumn * ED_keylist_array(const AnimKeylist *keylist)", category: "editor" },
    FunctionSpec { name: "ED_keylist_array_len", signature: "int64_t ED_keylist_array_len(const AnimKeylist *keylist)", category: "editor" },
    FunctionSpec { name: "fcurve_to_keylist", signature: "void fcurve_to_keylist(AnimData *adt, FCurve *fcu, AnimKeylist *keylist, int saction_flag, float2 range, bool use_nla_remapping)", category: "editor" },
    FunctionSpec { name: "action_group_to_keylist", signature: "void action_group_to_keylist(AnimData *adt, bActionGroup *agrp, AnimKeylist *keylist, int saction_flag, float2 range)", category: "editor" },
    FunctionSpec { name: "action_to_keylist", signature: "void action_to_keylist(AnimData *adt, bAction *dna_action, AnimKeylist *keylist, int saction_flag, float2 range)", category: "editor" },
    FunctionSpec { name: "ob_to_keylist", signature: "void ob_to_keylist(bDopeSheet *ads, Object *ob, AnimKeylist *keylist, int saction_flag, float2 range)", category: "editor" },
    FunctionSpec { name: "cachefile_to_keylist", signature: "void cachefile_to_keylist(bDopeSheet *ads, CacheFile *cache_file, AnimKeylist *keylist, int saction_flag)", category: "editor" },
    FunctionSpec { name: "scene_to_keylist", signature: "void scene_to_keylist(bDopeSheet *ads, Scene *sce, AnimKeylist *keylist, int saction_flag, float2 range)", category: "editor" },
    FunctionSpec { name: "summary_to_keylist", signature: "void summary_to_keylist(bAnimContext *ac, AnimKeylist *keylist, int saction_flag, float2 range)", category: "editor" },
    FunctionSpec { name: "action_slot_summary_to_keylist", signature: "void action_slot_summary_to_keylist(bAnimContext *ac, ID *animated_id, animrig::Action &action, animrig::slot_handle_t slot_handle, AnimKeylist *keylist, int saction_flag, float2 range)", category: "editor" },
    FunctionSpec { name: "gpencil_to_keylist", signature: "void gpencil_to_keylist(bDopeSheet *ads, bGPdata *gpd, AnimKeylist *keylist, bool active)", category: "editor" },
    FunctionSpec { name: "grease_pencil_cels_to_keylist", signature: "void grease_pencil_cels_to_keylist(AnimData *adt, const GreasePencilLayer *gpl, AnimKeylist *keylist, int saction_flag)", category: "editor" },
    FunctionSpec { name: "grease_pencil_layer_group_to_keylist", signature: "void grease_pencil_layer_group_to_keylist(AnimData *adt, const GreasePencilLayerTreeGroup *layer_group, AnimKeylist *keylist, const int saction_flag)", category: "editor" },
    FunctionSpec { name: "grease_pencil_data_block_to_keylist", signature: "void grease_pencil_data_block_to_keylist(AnimData *adt, const GreasePencil *grease_pencil, AnimKeylist *keylist, const int saction_flag, bool active_layer_only)", category: "editor" },
    FunctionSpec { name: "gpl_to_keylist", signature: "void gpl_to_keylist(bDopeSheet *ads, bGPDlayer *gpl, AnimKeylist *keylist)", category: "editor" },
    FunctionSpec { name: "mask_to_keylist", signature: "void mask_to_keylist(bDopeSheet *ads, MaskLayer *masklay, AnimKeylist *keylist)", category: "editor" },
    FunctionSpec { name: "sequencer_strip_to_keylist", signature: "void sequencer_strip_to_keylist(const Strip &strip, AnimKeylist &keylist, Scene &scene)", category: "editor" },
    FunctionSpec { name: "actkeyblock_is_valid", signature: "bool actkeyblock_is_valid(const ActKeyColumn *ac)", category: "editor" },
    FunctionSpec { name: "actkeyblock_get_valid_hold", signature: "int actkeyblock_get_valid_hold(const ActKeyColumn *ac)", category: "editor" },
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeylistEntry { pub frame: f32, pub selected: bool, pub channel: usize }
#[derive(Clone, Debug, Default)]
pub struct Keylist { pub entries: Vec<KeylistEntry> }
impl Keylist {
    pub fn build(mut entries: Vec<KeylistEntry>) -> Self {
        entries.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap()
            .then(a.channel.cmp(&b.channel)));
        entries.dedup_by(|a, b| a.frame == b.frame && a.channel == b.channel);
        Self { entries }
    }
    pub fn frames(&self, selected_only: bool) -> Vec<f32> {
        let mut out: Vec<f32> = self.entries.iter()
            .filter(|e| !selected_only || e.selected).map(|e| e.frame).collect();
        out.dedup(); out
    }
    pub fn find_nearest(&self, frame: f32) -> Option<&KeylistEntry> {
        self.entries.iter().min_by(|a, b|
            (a.frame - frame).abs().partial_cmp(&(b.frame - frame).abs()).unwrap())
    }
    pub fn first_selected(&self) -> Option<f32> {
        self.entries.iter().filter(|e| e.selected).map(|e| e.frame)
            .min_by(|a, b| a.partial_cmp(b).unwrap())
    }
    pub fn last_selected(&self) -> Option<f32> {
        self.entries.iter().filter(|e| e.selected).map(|e| e.frame)
            .max_by(|a, b| a.partial_cmp(b).unwrap())
    }
    pub fn has_selected(&self) -> bool { self.entries.iter().any(|e| e.selected) }
    pub fn iter_frames_between(&self, min: f32, max: f32) -> Vec<f32> {
        self.frames(false).into_iter().filter(|f| *f >= min && *f <= max).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_keylist_create").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(eActKeyBlock_Hold::ALL.len(), 7);
        for v in eActKeyBlock_Hold::ALL { assert_eq!(eActKeyBlock_Hold::from_name(v.name()), Some(*v)); }
        assert_eq!(eKeyframeShapeDrawOpts::ALL.len(), 3);
        for v in eKeyframeShapeDrawOpts::ALL { assert_eq!(eKeyframeShapeDrawOpts::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
