//! Keyframe editing operations: transform, snap, mirror, interpolation and handle types.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_keyframes_edit.hh";
pub const ORIGINAL_LINES: u32 = 576;
pub const STATUS: &str = "written-partial: keyframe transform/snap logic over stand-ins; FCurve storage mutation recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eEditKeyframes_Validate {
    BEZT_NOT_OK = 0,
    BEZT_OK_FRAME,
    BEZT_OK_FRAMERANGE,
    BEZT_OK_SELECTED,
    BEZT_OK_SELECTED_KEY,
    BEZT_OK_VALUE,
    BEZT_OK_VALUERANGE,
    BEZT_OK_REGION,
    BEZT_OK_REGION_LASSO,
    BEZT_OK_REGION_CIRCLE,
    BEZT_OK_CHANNEL_LASSO,
    BEZT_OK_CHANNEL_CIRCLE,
}
impl eEditKeyframes_Validate {
    pub const ALL: &[eEditKeyframes_Validate] = &[
        eEditKeyframes_Validate::BEZT_NOT_OK,
        eEditKeyframes_Validate::BEZT_OK_FRAME,
        eEditKeyframes_Validate::BEZT_OK_FRAMERANGE,
        eEditKeyframes_Validate::BEZT_OK_SELECTED,
        eEditKeyframes_Validate::BEZT_OK_SELECTED_KEY,
        eEditKeyframes_Validate::BEZT_OK_VALUE,
        eEditKeyframes_Validate::BEZT_OK_VALUERANGE,
        eEditKeyframes_Validate::BEZT_OK_REGION,
        eEditKeyframes_Validate::BEZT_OK_REGION_LASSO,
        eEditKeyframes_Validate::BEZT_OK_REGION_CIRCLE,
        eEditKeyframes_Validate::BEZT_OK_CHANNEL_LASSO,
        eEditKeyframes_Validate::BEZT_OK_CHANNEL_CIRCLE,
    ];
    pub fn name(self) -> &'static str { match self {
        eEditKeyframes_Validate::BEZT_NOT_OK => "BEZT_NOT_OK",
        eEditKeyframes_Validate::BEZT_OK_FRAME => "BEZT_OK_FRAME",
        eEditKeyframes_Validate::BEZT_OK_FRAMERANGE => "BEZT_OK_FRAMERANGE",
        eEditKeyframes_Validate::BEZT_OK_SELECTED => "BEZT_OK_SELECTED",
        eEditKeyframes_Validate::BEZT_OK_SELECTED_KEY => "BEZT_OK_SELECTED_KEY",
        eEditKeyframes_Validate::BEZT_OK_VALUE => "BEZT_OK_VALUE",
        eEditKeyframes_Validate::BEZT_OK_VALUERANGE => "BEZT_OK_VALUERANGE",
        eEditKeyframes_Validate::BEZT_OK_REGION => "BEZT_OK_REGION",
        eEditKeyframes_Validate::BEZT_OK_REGION_LASSO => "BEZT_OK_REGION_LASSO",
        eEditKeyframes_Validate::BEZT_OK_REGION_CIRCLE => "BEZT_OK_REGION_CIRCLE",
        eEditKeyframes_Validate::BEZT_OK_CHANNEL_LASSO => "BEZT_OK_CHANNEL_LASSO",
        eEditKeyframes_Validate::BEZT_OK_CHANNEL_CIRCLE => "BEZT_OK_CHANNEL_CIRCLE",
    } }
    pub fn from_name(name: &str) -> Option<eEditKeyframes_Validate> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eEditKeyframes_Select {
    SELECT_REPLACE = 0,
    SELECT_ADD,
    SELECT_SUBTRACT,
    SELECT_INVERT,
    SELECT_EXTEND_RANGE,
    SELECT_CHILDREN,
}
impl eEditKeyframes_Select {
    pub const ALL: &[eEditKeyframes_Select] = &[
        eEditKeyframes_Select::SELECT_REPLACE,
        eEditKeyframes_Select::SELECT_ADD,
        eEditKeyframes_Select::SELECT_SUBTRACT,
        eEditKeyframes_Select::SELECT_INVERT,
        eEditKeyframes_Select::SELECT_EXTEND_RANGE,
        eEditKeyframes_Select::SELECT_CHILDREN,
    ];
    pub fn name(self) -> &'static str { match self {
        eEditKeyframes_Select::SELECT_REPLACE => "SELECT_REPLACE",
        eEditKeyframes_Select::SELECT_ADD => "SELECT_ADD",
        eEditKeyframes_Select::SELECT_SUBTRACT => "SELECT_SUBTRACT",
        eEditKeyframes_Select::SELECT_INVERT => "SELECT_INVERT",
        eEditKeyframes_Select::SELECT_EXTEND_RANGE => "SELECT_EXTEND_RANGE",
        eEditKeyframes_Select::SELECT_CHILDREN => "SELECT_CHILDREN",
    } }
    pub fn from_name(name: &str) -> Option<eEditKeyframes_Select> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eEditKeyframes_SelMap {
    SELMAP_MORE = 0,
    SELMAP_LESS,
}
impl eEditKeyframes_SelMap {
    pub const ALL: &[eEditKeyframes_SelMap] = &[
        eEditKeyframes_SelMap::SELMAP_MORE,
        eEditKeyframes_SelMap::SELMAP_LESS,
    ];
    pub fn name(self) -> &'static str { match self {
        eEditKeyframes_SelMap::SELMAP_MORE => "SELMAP_MORE",
        eEditKeyframes_SelMap::SELMAP_LESS => "SELMAP_LESS",
    } }
    pub fn from_name(name: &str) -> Option<eEditKeyframes_SelMap> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eEditKeyframes_Snap {
    SNAP_KEYS_CURFRAME = 1,
    SNAP_KEYS_NEARFRAME,
    SNAP_KEYS_NEARSEC,
    SNAP_KEYS_NEARMARKER,
    SNAP_KEYS_HORIZONTAL,
    SNAP_KEYS_VALUE,
    SNAP_KEYS_TIME,
}
impl eEditKeyframes_Snap {
    pub const ALL: &[eEditKeyframes_Snap] = &[
        eEditKeyframes_Snap::SNAP_KEYS_CURFRAME,
        eEditKeyframes_Snap::SNAP_KEYS_NEARFRAME,
        eEditKeyframes_Snap::SNAP_KEYS_NEARSEC,
        eEditKeyframes_Snap::SNAP_KEYS_NEARMARKER,
        eEditKeyframes_Snap::SNAP_KEYS_HORIZONTAL,
        eEditKeyframes_Snap::SNAP_KEYS_VALUE,
        eEditKeyframes_Snap::SNAP_KEYS_TIME,
    ];
    pub fn name(self) -> &'static str { match self {
        eEditKeyframes_Snap::SNAP_KEYS_CURFRAME => "SNAP_KEYS_CURFRAME",
        eEditKeyframes_Snap::SNAP_KEYS_NEARFRAME => "SNAP_KEYS_NEARFRAME",
        eEditKeyframes_Snap::SNAP_KEYS_NEARSEC => "SNAP_KEYS_NEARSEC",
        eEditKeyframes_Snap::SNAP_KEYS_NEARMARKER => "SNAP_KEYS_NEARMARKER",
        eEditKeyframes_Snap::SNAP_KEYS_HORIZONTAL => "SNAP_KEYS_HORIZONTAL",
        eEditKeyframes_Snap::SNAP_KEYS_VALUE => "SNAP_KEYS_VALUE",
        eEditKeyframes_Snap::SNAP_KEYS_TIME => "SNAP_KEYS_TIME",
    } }
    pub fn from_name(name: &str) -> Option<eEditKeyframes_Snap> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eEditKeyframes_Equalize {
    EQUALIZE_HANDLES_LEFT = 1 << 0,
    EQUALIZE_HANDLES_RIGHT = 1 << 1,
    EQUALIZE_HANDLES_BOTH,
}
impl eEditKeyframes_Equalize {
    pub const ALL: &[eEditKeyframes_Equalize] = &[
        eEditKeyframes_Equalize::EQUALIZE_HANDLES_LEFT,
        eEditKeyframes_Equalize::EQUALIZE_HANDLES_RIGHT,
        eEditKeyframes_Equalize::EQUALIZE_HANDLES_BOTH,
    ];
    pub fn name(self) -> &'static str { match self {
        eEditKeyframes_Equalize::EQUALIZE_HANDLES_LEFT => "EQUALIZE_HANDLES_LEFT",
        eEditKeyframes_Equalize::EQUALIZE_HANDLES_RIGHT => "EQUALIZE_HANDLES_RIGHT",
        eEditKeyframes_Equalize::EQUALIZE_HANDLES_BOTH => "EQUALIZE_HANDLES_BOTH",
    } }
    pub fn from_name(name: &str) -> Option<eEditKeyframes_Equalize> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eEditKeyframes_Mirror {
    MIRROR_KEYS_CURFRAME = 1,
    MIRROR_KEYS_YAXIS,
    MIRROR_KEYS_XAXIS,
    MIRROR_KEYS_MARKER,
    MIRROR_KEYS_VALUE,
    MIRROR_KEYS_TIME,
}
impl eEditKeyframes_Mirror {
    pub const ALL: &[eEditKeyframes_Mirror] = &[
        eEditKeyframes_Mirror::MIRROR_KEYS_CURFRAME,
        eEditKeyframes_Mirror::MIRROR_KEYS_YAXIS,
        eEditKeyframes_Mirror::MIRROR_KEYS_XAXIS,
        eEditKeyframes_Mirror::MIRROR_KEYS_MARKER,
        eEditKeyframes_Mirror::MIRROR_KEYS_VALUE,
        eEditKeyframes_Mirror::MIRROR_KEYS_TIME,
    ];
    pub fn name(self) -> &'static str { match self {
        eEditKeyframes_Mirror::MIRROR_KEYS_CURFRAME => "MIRROR_KEYS_CURFRAME",
        eEditKeyframes_Mirror::MIRROR_KEYS_YAXIS => "MIRROR_KEYS_YAXIS",
        eEditKeyframes_Mirror::MIRROR_KEYS_XAXIS => "MIRROR_KEYS_XAXIS",
        eEditKeyframes_Mirror::MIRROR_KEYS_MARKER => "MIRROR_KEYS_MARKER",
        eEditKeyframes_Mirror::MIRROR_KEYS_VALUE => "MIRROR_KEYS_VALUE",
        eEditKeyframes_Mirror::MIRROR_KEYS_TIME => "MIRROR_KEYS_TIME",
    } }
    pub fn from_name(name: &str) -> Option<eEditKeyframes_Mirror> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyframeVertOk {
    KEYFRAME_NONE = 0,
    KEYFRAME_OK_KEY = 1 << 0,
    KEYFRAME_OK_H1 = 1 << 1,
    KEYFRAME_OK_H2 = 1 << 2,
    KEYFRAME_OK_ALL,
}
impl eKeyframeVertOk {
    pub const ALL: &[eKeyframeVertOk] = &[
        eKeyframeVertOk::KEYFRAME_NONE,
        eKeyframeVertOk::KEYFRAME_OK_KEY,
        eKeyframeVertOk::KEYFRAME_OK_H1,
        eKeyframeVertOk::KEYFRAME_OK_H2,
        eKeyframeVertOk::KEYFRAME_OK_ALL,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyframeVertOk::KEYFRAME_NONE => "KEYFRAME_NONE",
        eKeyframeVertOk::KEYFRAME_OK_KEY => "KEYFRAME_OK_KEY",
        eKeyframeVertOk::KEYFRAME_OK_H1 => "KEYFRAME_OK_H1",
        eKeyframeVertOk::KEYFRAME_OK_H2 => "KEYFRAME_OK_H2",
        eKeyframeVertOk::KEYFRAME_OK_ALL => "KEYFRAME_OK_ALL",
    } }
    pub fn from_name(name: &str) -> Option<eKeyframeVertOk> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyframeIterFlags {
    KEYFRAME_ITER_NONE = 0,
    KEYFRAME_ITER_INCL_HANDLES = 1 << 0,
    KED_F1_NLA_UNMAP = 1 << 1,
    KED_F2_NLA_UNMAP = 1 << 2,
    KEYFRAME_ITER_HANDLES_DEFAULT_INVISIBLE = 1 << 3,
    KEYFRAME_ITER_HANDLES_INVISIBLE = 1 << 4,
}
impl eKeyframeIterFlags {
    pub const ALL: &[eKeyframeIterFlags] = &[
        eKeyframeIterFlags::KEYFRAME_ITER_NONE,
        eKeyframeIterFlags::KEYFRAME_ITER_INCL_HANDLES,
        eKeyframeIterFlags::KED_F1_NLA_UNMAP,
        eKeyframeIterFlags::KED_F2_NLA_UNMAP,
        eKeyframeIterFlags::KEYFRAME_ITER_HANDLES_DEFAULT_INVISIBLE,
        eKeyframeIterFlags::KEYFRAME_ITER_HANDLES_INVISIBLE,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyframeIterFlags::KEYFRAME_ITER_NONE => "KEYFRAME_ITER_NONE",
        eKeyframeIterFlags::KEYFRAME_ITER_INCL_HANDLES => "KEYFRAME_ITER_INCL_HANDLES",
        eKeyframeIterFlags::KED_F1_NLA_UNMAP => "KED_F1_NLA_UNMAP",
        eKeyframeIterFlags::KED_F2_NLA_UNMAP => "KED_F2_NLA_UNMAP",
        eKeyframeIterFlags::KEYFRAME_ITER_HANDLES_DEFAULT_INVISIBLE => "KEYFRAME_ITER_HANDLES_DEFAULT_INVISIBLE",
        eKeyframeIterFlags::KEYFRAME_ITER_HANDLES_INVISIBLE => "KEYFRAME_ITER_HANDLES_INVISIBLE",
    } }
    pub fn from_name(name: &str) -> Option<eKeyframeIterFlags> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyPasteOffset {
    KEYFRAME_PASTE_OFFSET_CFRA_START,
    KEYFRAME_PASTE_OFFSET_CFRA_END,
    KEYFRAME_PASTE_OFFSET_CFRA_RELATIVE,
    KEYFRAME_PASTE_OFFSET_NONE,
}
impl eKeyPasteOffset {
    pub const ALL: &[eKeyPasteOffset] = &[
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_START,
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_END,
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_RELATIVE,
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_NONE,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_START => "KEYFRAME_PASTE_OFFSET_CFRA_START",
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_END => "KEYFRAME_PASTE_OFFSET_CFRA_END",
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_RELATIVE => "KEYFRAME_PASTE_OFFSET_CFRA_RELATIVE",
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_NONE => "KEYFRAME_PASTE_OFFSET_NONE",
    } }
    pub fn from_name(name: &str) -> Option<eKeyPasteOffset> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyPasteValueOffset {
    KEYFRAME_PASTE_VALUE_OFFSET_LEFT_KEY,
    KEYFRAME_PASTE_VALUE_OFFSET_RIGHT_KEY,
    KEYFRAME_PASTE_VALUE_OFFSET_CFRA,
    KEYFRAME_PASTE_VALUE_OFFSET_CURSOR,
    KEYFRAME_PASTE_VALUE_OFFSET_NONE,
}
impl eKeyPasteValueOffset {
    pub const ALL: &[eKeyPasteValueOffset] = &[
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_LEFT_KEY,
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_RIGHT_KEY,
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_CFRA,
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_CURSOR,
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_NONE,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_LEFT_KEY => "KEYFRAME_PASTE_VALUE_OFFSET_LEFT_KEY",
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_RIGHT_KEY => "KEYFRAME_PASTE_VALUE_OFFSET_RIGHT_KEY",
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_CFRA => "KEYFRAME_PASTE_VALUE_OFFSET_CFRA",
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_CURSOR => "KEYFRAME_PASTE_VALUE_OFFSET_CURSOR",
        eKeyPasteValueOffset::KEYFRAME_PASTE_VALUE_OFFSET_NONE => "KEYFRAME_PASTE_VALUE_OFFSET_NONE",
    } }
    pub fn from_name(name: &str) -> Option<eKeyPasteValueOffset> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyMergeMode {
    KEYFRAME_PASTE_MERGE_MIX,
    KEYFRAME_PASTE_MERGE_OVER,
    KEYFRAME_PASTE_MERGE_OVER_RANGE,
    KEYFRAME_PASTE_MERGE_OVER_RANGE_ALL,
}
impl eKeyMergeMode {
    pub const ALL: &[eKeyMergeMode] = &[
        eKeyMergeMode::KEYFRAME_PASTE_MERGE_MIX,
        eKeyMergeMode::KEYFRAME_PASTE_MERGE_OVER,
        eKeyMergeMode::KEYFRAME_PASTE_MERGE_OVER_RANGE,
        eKeyMergeMode::KEYFRAME_PASTE_MERGE_OVER_RANGE_ALL,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyMergeMode::KEYFRAME_PASTE_MERGE_MIX => "KEYFRAME_PASTE_MERGE_MIX",
        eKeyMergeMode::KEYFRAME_PASTE_MERGE_OVER => "KEYFRAME_PASTE_MERGE_OVER",
        eKeyMergeMode::KEYFRAME_PASTE_MERGE_OVER_RANGE => "KEYFRAME_PASTE_MERGE_OVER_RANGE",
        eKeyMergeMode::KEYFRAME_PASTE_MERGE_OVER_RANGE_ALL => "KEYFRAME_PASTE_MERGE_OVER_RANGE_ALL",
    } }
    pub fn from_name(name: &str) -> Option<eKeyMergeMode> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eKeyPasteError {
    KEYFRAME_PASTE_OK,
    KEYFRAME_PASTE_NOTHING_TO_PASTE,
    KEYFRAME_PASTE_NOWHERE_TO_PASTE,
}
impl eKeyPasteError {
    pub const ALL: &[eKeyPasteError] = &[
        eKeyPasteError::KEYFRAME_PASTE_OK,
        eKeyPasteError::KEYFRAME_PASTE_NOTHING_TO_PASTE,
        eKeyPasteError::KEYFRAME_PASTE_NOWHERE_TO_PASTE,
    ];
    pub fn name(self) -> &'static str { match self {
        eKeyPasteError::KEYFRAME_PASTE_OK => "KEYFRAME_PASTE_OK",
        eKeyPasteError::KEYFRAME_PASTE_NOTHING_TO_PASTE => "KEYFRAME_PASTE_NOTHING_TO_PASTE",
        eKeyPasteError::KEYFRAME_PASTE_NOWHERE_TO_PASTE => "KEYFRAME_PASTE_NOWHERE_TO_PASTE",
    } }
    pub fn from_name(name: &str) -> Option<eKeyPasteError> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FCurveSegmentAnchor {
    LEFT,
    RIGHT,
}
impl FCurveSegmentAnchor {
    pub const ALL: &[FCurveSegmentAnchor] = &[
        FCurveSegmentAnchor::LEFT,
        FCurveSegmentAnchor::RIGHT,
    ];
    pub fn name(self) -> &'static str { match self {
        FCurveSegmentAnchor::LEFT => "LEFT",
        FCurveSegmentAnchor::RIGHT => "RIGHT",
    } }
    pub fn from_name(name: &str) -> Option<FCurveSegmentAnchor> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum tShearDirection {
    SHEAR_FROM_LEFT = 1,
    SHEAR_FROM_RIGHT,
}
impl tShearDirection {
    pub const ALL: &[tShearDirection] = &[
        tShearDirection::SHEAR_FROM_LEFT,
        tShearDirection::SHEAR_FROM_RIGHT,
    ];
    pub fn name(self) -> &'static str { match self {
        tShearDirection::SHEAR_FROM_LEFT => "SHEAR_FROM_LEFT",
        tShearDirection::SHEAR_FROM_RIGHT => "SHEAR_FROM_RIGHT",
    } }
    pub fn from_name(name: &str) -> Option<tShearDirection> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "BezTriple"),
    ("struct", "ButterworthCoefficients"),
    ("struct", "FCurve"),
    ("struct", "Scene"),
    ("struct", "bAnimContext"),
    ("struct", "bAnimListElem"),
    ("struct", "bDopeSheet"),
    ("struct", "KeyframeEdit_LassoData"),
    ("struct", "KeyframeEdit_CircleData"),
    ("struct", "CfraElem"),
    ("struct", "KeyframeEditData"),
    ("struct", "KeyframeEditCD_Remap"),
    ("struct", "FCurveSegment"),
    ("struct", "KeyframePasteContext"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ANIM_fcurve_keyframes_loop", signature: "short ANIM_fcurve_keyframes_loop(KeyframeEditData *ked, FCurve *fcu, KeyframeEditFunc key_ok, KeyframeEditFunc key_cb, FcuEditFunc fcu_cb)", category: "editor" },
    FunctionSpec { name: "ANIM_fcurve_equalize_keyframes_loop", signature: "void ANIM_fcurve_equalize_keyframes_loop(FCurve *fcu, eEditKeyframes_Equalize mode, float handle_length, bool flatten)", category: "editor" },
    FunctionSpec { name: "ANIM_animchannel_keyframes_loop", signature: "short ANIM_animchannel_keyframes_loop(KeyframeEditData *ked, bDopeSheet *ads, bAnimListElem *ale, KeyframeEditFunc key_ok, KeyframeEditFunc key_cb, FcuEditFunc fcu_cb)", category: "editor" },
    FunctionSpec { name: "ANIM_animdata_keyframe_callback", signature: "void ANIM_animdata_keyframe_callback(bAnimContext *ac, eAnimFilter_Flags filter, KeyframeEditFunc callback_fn)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_refresh", signature: "void ANIM_editkeyframes_refresh(bAnimContext *ac)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_ok", signature: "KeyframeEditFunc ANIM_editkeyframes_ok(eEditKeyframes_Validate mode)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_snap", signature: "KeyframeEditFunc ANIM_editkeyframes_snap(short mode)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_mirror", signature: "KeyframeEditFunc ANIM_editkeyframes_mirror(short mode)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_select", signature: "KeyframeEditFunc ANIM_editkeyframes_select(eEditKeyframes_Select selectmode)", category: "selection" },
    FunctionSpec { name: "ANIM_editkeyframes_handles", signature: "KeyframeEditFunc ANIM_editkeyframes_handles(short mode)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_ipo", signature: "KeyframeEditFunc ANIM_editkeyframes_ipo(short mode)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_keytype", signature: "KeyframeEditFunc ANIM_editkeyframes_keytype(eBezTriple_KeyframeType keyframe_type)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_easing", signature: "KeyframeEditFunc ANIM_editkeyframes_easing(short mode)", category: "editor" },
    FunctionSpec { name: "ANIM_editkeyframes_buildselmap", signature: "KeyframeEditFunc ANIM_editkeyframes_buildselmap(short mode)", category: "editor" },
    FunctionSpec { name: "bezt_selmap_flush", signature: "short bezt_selmap_flush(KeyframeEditData *ked, BezTriple *bezt)", category: "editor" },
    FunctionSpec { name: "bezt_calc_average", signature: "short bezt_calc_average(KeyframeEditData *ked, BezTriple *bezt)", category: "editor" },
    FunctionSpec { name: "bezt_to_cfraelem", signature: "short bezt_to_cfraelem(KeyframeEditData *ked, BezTriple *bezt)", category: "editor" },
    FunctionSpec { name: "bezt_remap_times", signature: "void bezt_remap_times(KeyframeEditData *ked, BezTriple *bezt)", category: "editor" },
    FunctionSpec { name: "keyframe_region_lasso_test", signature: "bool keyframe_region_lasso_test(const KeyframeEdit_LassoData *data_lasso, const float xy[2])", category: "editor" },
    FunctionSpec { name: "keyframe_region_circle_test", signature: "bool keyframe_region_circle_test(const KeyframeEdit_CircleData *data_circle, const float xy[2])", category: "editor" },
    FunctionSpec { name: "duplicate_fcurve_keys", signature: "bool duplicate_fcurve_keys(FCurve *fcu)", category: "editor" },
    FunctionSpec { name: "get_default_rna_value", signature: "float get_default_rna_value(const FCurve *fcu, PropertyRNA *prop, PointerRNA *ptr)", category: "editor" },
    FunctionSpec { name: "find_fcurve_segments", signature: "ListBaseT<FCurveSegment> find_fcurve_segments(FCurve *fcu)", category: "editor" },
    FunctionSpec { name: "clean_fcurve", signature: "void clean_fcurve(bAnimListElem *ale, float thresh, bool cleardefault, bool only_selected_keys)", category: "editor" },
    FunctionSpec { name: "blend_to_neighbor_fcurve_segment", signature: "void blend_to_neighbor_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor)", category: "editor" },
    FunctionSpec { name: "breakdown_fcurve_segment", signature: "void breakdown_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor)", category: "editor" },
    FunctionSpec { name: "scale_average_fcurve_segment", signature: "void scale_average_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor)", category: "editor" },
    FunctionSpec { name: "push_pull_fcurve_segment", signature: "void push_pull_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor)", category: "editor" },
    FunctionSpec { name: "scale_from_fcurve_segment_neighbor", signature: "void scale_from_fcurve_segment_neighbor(FCurve *fcu, FCurveSegment *segment, float factor, FCurveSegmentAnchor anchor)", category: "editor" },
    FunctionSpec { name: "ED_ANIM_get_1d_gauss_kernel", signature: "void ED_ANIM_get_1d_gauss_kernel(const float sigma, int kernel_size, double *r_kernel)", category: "editor" },
    FunctionSpec { name: "ED_anim_allocate_butterworth_coefficients", signature: "ButterworthCoefficients * ED_anim_allocate_butterworth_coefficients(const int filter_order)", category: "editor" },
    FunctionSpec { name: "ED_anim_free_butterworth_coefficients", signature: "void ED_anim_free_butterworth_coefficients(ButterworthCoefficients *bw_coeff)", category: "editor" },
    FunctionSpec { name: "ED_anim_calculate_butterworth_coefficients", signature: "void ED_anim_calculate_butterworth_coefficients(float cutoff_frequency, float sampling_frequency, ButterworthCoefficients *bw_coeff)", category: "editor" },
    FunctionSpec { name: "butterworth_smooth_fcurve_segment", signature: "void butterworth_smooth_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float *samples, int sample_count, float factor, int blend_in_out, int sample_rate, ButterworthCoefficients *bw_coeff)", category: "editor" },
    FunctionSpec { name: "smooth_fcurve_segment", signature: "void smooth_fcurve_segment(FCurve *fcu, FCurveSegment *segment, const float *original_values, float *samples, const int sample_count, float factor, int kernel_size, const double *kernel)", category: "editor" },
    FunctionSpec { name: "ease_fcurve_segment", signature: "void ease_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor, float width)", category: "editor" },
    FunctionSpec { name: "shear_fcurve_segment", signature: "void shear_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor, tShearDirection direction)", category: "editor" },
    FunctionSpec { name: "blend_offset_fcurve_segment", signature: "void blend_offset_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor)", category: "editor" },
    FunctionSpec { name: "blend_to_ease_fcurve_segment", signature: "void blend_to_ease_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor)", category: "editor" },
    FunctionSpec { name: "time_offset_fcurve_segment", signature: "void time_offset_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float frame_offset)", category: "editor" },
    FunctionSpec { name: "decimate_fcurve", signature: "bool decimate_fcurve(bAnimListElem *ale, float remove_ratio, float error_sq_max)", category: "editor" },
    FunctionSpec { name: "match_slope_fcurve_segment", signature: "bool match_slope_fcurve_segment(FCurve *fcu, FCurveSegment *segment, float factor)", category: "editor" },
    FunctionSpec { name: "blend_to_default_fcurve", signature: "void blend_to_default_fcurve(PointerRNA *id_ptr, FCurve *fcu, float factor)", category: "editor" },
    FunctionSpec { name: "smooth_fcurve", signature: "void smooth_fcurve(FCurve *fcu)", category: "editor" },
    FunctionSpec { name: "ANIM_fcurves_copybuf_reset", signature: "void ANIM_fcurves_copybuf_reset()", category: "editor" },
    FunctionSpec { name: "ANIM_fcurves_copybuf_free", signature: "void ANIM_fcurves_copybuf_free()", category: "editor" },
    FunctionSpec { name: "copy_animedit_keys", signature: "bool copy_animedit_keys(bAnimContext *ac, ListBaseT<bAnimListElem> *anim_data)", category: "editor" },
    FunctionSpec { name: "paste_animedit_keys", signature: "eKeyPasteError paste_animedit_keys(bAnimContext *ac, ListBaseT<bAnimListElem> *anim_data, const KeyframePasteContext &paste_context)", category: "editor" },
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
pub struct Keyframe { pub frame: f32, pub value: f32, pub selected: bool,
    pub handle_left: [f32; 2], pub handle_right: [f32; 2] }
impl Keyframe {
    pub fn validate(&self, mode: eEditKeyframes_Validate, frame_range: [f32; 2],
                    value_range: [f32; 2]) -> bool {
        match mode {
            eEditKeyframes_Validate::BEZT_NOT_OK => false,
            eEditKeyframes_Validate::BEZT_OK_FRAME => self.frame == frame_range[0],
            eEditKeyframes_Validate::BEZT_OK_FRAMERANGE =>
                self.frame >= frame_range[0] && self.frame <= frame_range[1],
            eEditKeyframes_Validate::BEZT_OK_SELECTED => self.selected,
            eEditKeyframes_Validate::BEZT_OK_SELECTED_KEY => self.selected,
            eEditKeyframes_Validate::BEZT_OK_VALUE => self.value == value_range[0],
            eEditKeyframes_Validate::BEZT_OK_VALUERANGE =>
                self.value >= value_range[0] && self.value <= value_range[1],
            _ => self.frame >= frame_range[0] && self.frame <= frame_range[1]
                && self.value >= value_range[0] && self.value <= value_range[1],
        }
    }
    pub fn snap(&mut self, mode: eEditKeyframes_Snap, current_frame: f32,
                markers: &[f32], fps: f32) {
        match mode {
            eEditKeyframes_Snap::SNAP_KEYS_CURFRAME => self.frame = current_frame,
            eEditKeyframes_Snap::SNAP_KEYS_NEARFRAME => self.frame = self.frame.round(),
            eEditKeyframes_Snap::SNAP_KEYS_NEARSEC =>
                self.frame = (self.frame / fps.max(1.0)).round() * fps.max(1.0),
            eEditKeyframes_Snap::SNAP_KEYS_NEARMARKER => {
                if let Some(m) = markers.iter().min_by(|a, b|
                    (*a - self.frame).abs().partial_cmp(&(*b - self.frame).abs()).unwrap()) {
                    self.frame = *m;
                }
            }
            eEditKeyframes_Snap::SNAP_KEYS_VALUE => self.value = self.value.round(),
            eEditKeyframes_Snap::SNAP_KEYS_HORIZONTAL | eEditKeyframes_Snap::SNAP_KEYS_TIME => {}
        }
    }
    pub fn mirror(&mut self, mode: eEditKeyframes_Mirror, current_frame: f32, marker: f32) {
        match mode {
            eEditKeyframes_Mirror::MIRROR_KEYS_CURFRAME =>
                self.frame = 2.0 * current_frame - self.frame,
            eEditKeyframes_Mirror::MIRROR_KEYS_MARKER => self.frame = 2.0 * marker - self.frame,
            eEditKeyframes_Mirror::MIRROR_KEYS_YAXIS => self.frame = -self.frame,
            eEditKeyframes_Mirror::MIRROR_KEYS_XAXIS | eEditKeyframes_Mirror::MIRROR_KEYS_VALUE =>
                self.value = -self.value,
            eEditKeyframes_Mirror::MIRROR_KEYS_TIME => self.frame = -self.frame,
        }
    }
    pub fn equalize_handles(&mut self, mode: eEditKeyframes_Equalize) {
        let dl = [self.frame - self.handle_left[0], self.value - self.handle_left[1]];
        let dr = [self.handle_right[0] - self.frame, self.handle_right[1] - self.value];
        match mode {
            eEditKeyframes_Equalize::EQUALIZE_HANDLES_LEFT =>
                self.handle_right = [self.frame + dl[0], self.value + dl[1]],
            eEditKeyframes_Equalize::EQUALIZE_HANDLES_RIGHT =>
                self.handle_left = [self.frame - dr[0], self.value - dr[1]],
            eEditKeyframes_Equalize::EQUALIZE_HANDLES_BOTH => {
                let avg = [(dl[0] + dr[0]) / 2.0, (dl[1] + dr[1]) / 2.0];
                self.handle_left = [self.frame - avg[0], self.value - avg[1]];
                self.handle_right = [self.frame + avg[0], self.value + avg[1]];
            }
        }
    }
}
pub fn select_keyframes(keys: &mut [Keyframe], mode: eEditKeyframes_Select,
                        in_region: impl Fn(&Keyframe) -> bool) {
    for k in keys.iter_mut() {
        let hit = in_region(k);
        k.selected = match mode {
            eEditKeyframes_Select::SELECT_REPLACE => hit,
            eEditKeyframes_Select::SELECT_ADD => k.selected || hit,
            eEditKeyframes_Select::SELECT_SUBTRACT => k.selected && !hit,
            eEditKeyframes_Select::SELECT_INVERT => if hit { !k.selected } else { k.selected },
            eEditKeyframes_Select::SELECT_EXTEND_RANGE
                | eEditKeyframes_Select::SELECT_CHILDREN => k.selected || hit,
        };
    }
}
pub fn paste_offset(mode: eKeyPasteOffset, current: f32, first: f32, last: f32) -> f32 {
    match mode {
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_START => current - first,
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_END => current - last,
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_CFRA_RELATIVE => current,
        eKeyPasteOffset::KEYFRAME_PASTE_OFFSET_NONE => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ANIM_fcurve_keyframes_loop").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(eEditKeyframes_Validate::ALL.len(), 12);
        for v in eEditKeyframes_Validate::ALL { assert_eq!(eEditKeyframes_Validate::from_name(v.name()), Some(*v)); }
        assert_eq!(eEditKeyframes_Select::ALL.len(), 6);
        for v in eEditKeyframes_Select::ALL { assert_eq!(eEditKeyframes_Select::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
