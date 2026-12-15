// Rust port of `source/blender/makesdna/DNA_action_types.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_action_types.h";
pub const ORIGINAL_LINES: usize = 1445;
pub const STATUS: &str = "written-partial: ActionChannelbag methods not ported: wrap; ActionLayer methods not ported: wrap; ActionSlot methods not ported: wrap; ActionStrip methods not ported: wrap; ActionStripKeyframeData methods not ported: wrap; bAction methods not ported: wrap; bActionGroup methods not ported: wrap; bPoseChannel methods not ported: bone_get; static_assert not reproduced: std::is_same_v<decltype(ActionSlot::handle), decltype(ActionChannelbag::slot_handle)>; static_assert not reproduced: std::is_same_v<decltype(ActionSlot::handle), decltype(bAction::last_slot_handle)>";


pub const BONE_INDEX_UNKNOWN: i64 = -1;
pub const DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE: i32 = 0x37627bf5;

/// Doubly-linked list head (first/last), as stored in .blend files.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first: None, last: core::ptr::null_mut() } }
}
impl<T: Clone> Clone for ListBaseT<T> {
    fn clone(&self) -> Self { Self { first: self.first.clone(), last: self.last } }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first.is_none() }
}

/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ARegion { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AssetMetaData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Batch { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Collection { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct FCurve { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDOverrideLibrary { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDProperty { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ID_Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Library { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LibraryWeakReference { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Mat4 { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct PoseTree { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct PreviewImage { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SlotRuntime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SmoothView2DStore { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SpaceAction_Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct TimeMarker { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct VertBuf { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct bConstraint { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct bPoseRuntime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct tSplineIK_Tree { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct wmTimer { pub _opaque: [u8; 0] }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eMotionPathVert_Flag(pub i32);
impl eMotionPathVert_Flag {
    pub const MOTIONPATH_VERT_SEL: Self = Self(1);
    pub const MOTIONPATH_VERT_KEY: Self = Self(2);
    pub const MOTIONPATH_VERT_EVALUATED: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMotionPathVert_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMotionPathVert_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMotionPathVert_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eMotionPathVert_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMotionPathVert_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eMotionPathVert_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eMotionPath_Flag(pub i32);
impl eMotionPath_Flag {
    pub const MOTIONPATH_FLAG_BHEAD: Self = Self(1);
    pub const MOTIONPATH_FLAG_EDIT: Self = Self(2);
    pub const MOTIONPATH_FLAG_CUSTOM: Self = Self(4);
    pub const MOTIONPATH_FLAG_LINES: Self = Self(8);
    pub const MOTIONPATH_FLAG_BAKE_CAMERA: Self = Self(16);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMotionPath_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMotionPath_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMotionPath_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eMotionPath_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMotionPath_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eMotionPath_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eAnimViz_RecalcFlags(pub i16);
impl eAnimViz_RecalcFlags {
    pub const ANIMVIZ_RECALC_PATHS: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eAnimViz_RecalcFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eAnimViz_RecalcFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eAnimViz_RecalcFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eAnimViz_RecalcFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eAnimViz_RecalcFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eAnimViz_RecalcFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eMotionPaths_Types {
    MOTIONPATH_TYPE_RANGE = 0,
    MOTIONPATH_TYPE_ACFRA = 1,
}
impl Default for eMotionPaths_Types { fn default() -> Self { Self::MOTIONPATH_TYPE_RANGE } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eMotionPath_Ranges {
    MOTIONPATH_RANGE_SCENE = 0,
    MOTIONPATH_RANGE_KEYS_SELECTED = 1,
    MOTIONPATH_RANGE_KEYS_ALL = 2,
    MOTIONPATH_RANGE_MANUAL = 3,
}
impl Default for eMotionPath_Ranges { fn default() -> Self { Self::MOTIONPATH_RANGE_SCENE } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eMotionPaths_ViewFlag(pub i16);
impl eMotionPaths_ViewFlag {
    pub const MOTIONPATH_VIEW_FNUMS: Self = Self(1);
    pub const MOTIONPATH_VIEW_KFRAS: Self = Self(2);
    pub const MOTIONPATH_VIEW_KFNOS: Self = Self(4);
    pub const MOTIONPATH_VIEW_KFACT: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMotionPaths_ViewFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMotionPaths_ViewFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMotionPaths_ViewFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eMotionPaths_ViewFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMotionPaths_ViewFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eMotionPaths_ViewFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eMotionPath_BakeFlag(pub i16);
impl eMotionPath_BakeFlag {
    pub const MOTIONPATH_BAKE_HEADS: Self = Self(2);
    pub const MOTIONPATH_BAKE_HAS_PATHS: Self = Self(4);
    pub const MOTIONPATH_BAKE_CAMERA_SPACE: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMotionPath_BakeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMotionPath_BakeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMotionPath_BakeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eMotionPath_BakeFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMotionPath_BakeFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eMotionPath_BakeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct bPoseChannelRuntimeFlag(pub u8);
impl bPoseChannelRuntimeFlag {
    pub const POSE_RUNTIME_TRANSFORM: Self = Self(1);
    pub const POSE_RUNTIME_HINGE_CHILD_TRANSFORM: Self = Self(2);
    pub const POSE_RUNTIME_TRANSFORM_CHILD: Self = Self(4);
    pub const POSE_RUNTIME_IN_SELECTION_AREA: Self = Self(8);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for bPoseChannelRuntimeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for bPoseChannelRuntimeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for bPoseChannelRuntimeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for bPoseChannelRuntimeFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for bPoseChannelRuntimeFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for bPoseChannelRuntimeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePchan_Flag(pub i16);
impl ePchan_Flag {
    pub const POSE_TRANSFORM_AT_CUSTOM_TX: Self = Self(16);
    pub const POSE_TRANSFORM_AROUND_CUSTOM_TX: Self = Self(32);
    pub const POSE_SELECTED: Self = Self(64);
    pub const POSE_SELECTED_ROOT: Self = Self(128);
    pub const POSE_SELECTED_TIP: Self = Self(256);
    pub const POSE_SELECTED_ALL: Self = Self(448);
    pub const POSE_CHAIN: Self = Self(512);
    pub const POSE_DONE: Self = Self(1024);
    pub const POSE_CHANNEL_SELECTED: Self = Self(2048);
    pub const POSE_IKTREE: Self = Self(8192);
    pub const POSE_IKSPLINE: Self = Self(8193);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePchan_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePchan_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePchan_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePchan_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePchan_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePchan_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePchan_ConstFlag(pub i8);
impl ePchan_ConstFlag {
    pub const PCHAN_HAS_IK: Self = Self(1);
    pub const PCHAN_HAS_CONST: Self = Self(2);
    pub const PCHAN_HAS_NO_TARGET: Self = Self(8);
    pub const PCHAN_HAS_SPLINEIK: Self = Self(32);
    pub const PCHAN_INFLUENCED_BY_IK: Self = Self(64);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePchan_ConstFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePchan_ConstFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePchan_ConstFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePchan_ConstFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePchan_ConstFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePchan_ConstFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePchan_IkFlag(pub i16);
impl ePchan_IkFlag {
    pub const BONE_IK_NO_XDOF: Self = Self(1);
    pub const BONE_IK_NO_YDOF: Self = Self(2);
    pub const BONE_IK_NO_ZDOF: Self = Self(4);
    pub const BONE_IK_XLIMIT: Self = Self(8);
    pub const BONE_IK_YLIMIT: Self = Self(16);
    pub const BONE_IK_ZLIMIT: Self = Self(32);
    pub const BONE_IK_ROTCTL: Self = Self(64);
    pub const BONE_IK_LINCTL: Self = Self(128);
    pub const BONE_IK_NO_XDOF_TEMP: Self = Self(1024);
    pub const BONE_IK_NO_YDOF_TEMP: Self = Self(2048);
    pub const BONE_IK_NO_ZDOF_TEMP: Self = Self(4096);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePchan_IkFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePchan_IkFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePchan_IkFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePchan_IkFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePchan_IkFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePchan_IkFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePchan_DrawFlag(pub i8);
impl ePchan_DrawFlag {
    pub const PCHAN_DRAW_NO_CUSTOM_BONE_SIZE: Self = Self(1);
    pub const PCHAN_DRAW_HIDDEN: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePchan_DrawFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePchan_DrawFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePchan_DrawFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePchan_DrawFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePchan_DrawFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePchan_DrawFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum ePchan_BBoneFlag {
    PCHAN_BBONE_CUSTOM_HANDLES = 2,
    PCHAN_BBONE_CUSTOM_START_REL = 4,
    PCHAN_BBONE_CUSTOM_END_REL = 8,
}
impl Default for ePchan_BBoneFlag { fn default() -> Self { Self::PCHAN_BBONE_CUSTOM_HANDLES } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eRotationModes {
    ROT_MODE_QUAT = 0,
    ROT_MODE_EUL = 1,
    ROT_MODE_XZY = 2,
    ROT_MODE_YXZ = 3,
    ROT_MODE_YZX = 4,
    ROT_MODE_ZXY = 5,
    ROT_MODE_ZYX = 6,
    ROT_MODE_AXISANGLE = -1,
}
impl eRotationModes {
    // C++ enum aliases (duplicate discriminants are not Rust variants).
    pub const ROT_MODE_XYZ: Self = Self::ROT_MODE_EUL;
    pub const ROT_MODE_MIN: Self = Self::ROT_MODE_AXISANGLE;
    pub const ROT_MODE_MAX: Self = Self::ROT_MODE_ZYX;
}
impl Default for eRotationModes { fn default() -> Self { Self::ROT_MODE_QUAT } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePose_Flags(pub i16);
impl ePose_Flags {
    pub const POSE_RECALC: Self = Self(1);
    pub const POSE_CONSTRAINTS_TIMEDEPEND: Self = Self(8);
    pub const POSE_WAS_REBUILT: Self = Self(32);
    pub const POSE_FLAG_DEPRECATED: Self = Self(64);
    pub const POSE_CONSTRAINTS_NEED_UPDATE_FLAGS: Self = Self(128);
    pub const POSE_AUTO_IK: Self = Self(256);
    pub const POSE_MIRROR_EDIT: Self = Self(512);
    pub const POSE_MIRROR_RELATIVE: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePose_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePose_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePose_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePose_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePose_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePose_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ePose_IKSolverType {
    IKSOLVER_STANDARD = 0,
    IKSOLVER_ITASC = 1,
}
impl Default for ePose_IKSolverType { fn default() -> Self { Self::IKSOLVER_STANDARD } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eItasc_Flags(pub i16);
impl eItasc_Flags {
    pub const ITASC_AUTO_STEP: Self = Self(1);
    pub const ITASC_INITIAL_REITERATION: Self = Self(2);
    pub const ITASC_REITERATION: Self = Self(4);
    pub const ITASC_SIMULATION: Self = Self(8);
    pub const ITASC_TRANSLATE_ROOT_BONES: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eItasc_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eItasc_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eItasc_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eItasc_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eItasc_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eItasc_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eItasc_Solver {
    ITASC_SOLVER_SDLS = 0,
    ITASC_SOLVER_DLS = 1,
}
impl Default for eItasc_Solver { fn default() -> Self { Self::ITASC_SOLVER_SDLS } }

/// Flag set (originally an enum with bitwise operators); stored as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eActionGroup_Flag(pub u32);
impl eActionGroup_Flag {
    pub const AGRP_SELECTED: Self = Self(1);
    pub const AGRP_ACTIVE: Self = Self(2);
    pub const AGRP_PROTECTED: Self = Self(4);
    pub const AGRP_EXPANDED: Self = Self(8);
    pub const AGRP_MUTED: Self = Self(16);
    pub const AGRP_NOTVISIBLE: Self = Self(32);
    pub const AGRP_EXPANDED_G: Self = Self(64);
    pub const AGRP_MODIFIERS_OFF: Self = Self(128);
    pub const AGRP_CURVES_ALWAYS_VISIBLE: Self = Self(131072);
    pub const AGRP_TEMP: Self = Self(1073741824);
    pub const AGRP_MOVED: Self = Self(2147483648);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eActionGroup_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eActionGroup_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eActionGroup_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eActionGroup_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eActionGroup_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eActionGroup_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eAction_Flags(pub i32);
impl eAction_Flags {
    pub const ACT_COLLAPSED: Self = Self(1);
    pub const ACT_SELECTED: Self = Self(2);
    pub const ACT_MUTED: Self = Self(512);
    pub const ACT_FRAME_RANGE: Self = Self(4096);
    pub const ACT_CYCLIC: Self = Self(8192);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eAction_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eAction_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eAction_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eAction_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eAction_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eAction_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDopeSheet_FilterFlag(pub i32);
impl eDopeSheet_FilterFlag {
    pub const ADS_FILTER_ONLYSEL: Self = Self(1);
    pub const ADS_FILTER_ONLYDRIVERS: Self = Self(2);
    pub const ADS_FILTER_ONLYNLA: Self = Self(4);
    pub const ADS_FILTER_SELEDIT: Self = Self(8);
    pub const ADS_FILTER_SUMMARY: Self = Self(16);
    pub const ADS_FILTER_ONLY_SLOTS_OF_ACTIVE: Self = Self(32);
    pub const ADS_FILTER_NOSHAPEKEYS: Self = Self(64);
    pub const ADS_FILTER_NOMESH: Self = Self(128);
    pub const ADS_FILTER_NOOBJ: Self = Self(256);
    pub const ADS_FILTER_NOLAT: Self = Self(512);
    pub const ADS_FILTER_NOCAM: Self = Self(1024);
    pub const ADS_FILTER_NOMAT: Self = Self(2048);
    pub const ADS_FILTER_NOLAM: Self = Self(4096);
    pub const ADS_FILTER_NOCUR: Self = Self(8192);
    pub const ADS_FILTER_NOWOR: Self = Self(16384);
    pub const ADS_FILTER_NOSCE: Self = Self(32768);
    pub const ADS_FILTER_NOPART: Self = Self(65536);
    pub const ADS_FILTER_NOMBA: Self = Self(131072);
    pub const ADS_FILTER_NOARM: Self = Self(262144);
    pub const ADS_FILTER_NONTREE: Self = Self(524288);
    pub const ADS_FILTER_NOTEX: Self = Self(1048576);
    pub const ADS_FILTER_NOSPK: Self = Self(2097152);
    pub const ADS_FILTER_NOLINESTYLE: Self = Self(4194304);
    pub const ADS_FILTER_NOMODIFIERS: Self = Self(8388608);
    pub const ADS_FILTER_NOGPENCIL: Self = Self(16777216);
    pub const ADS_FILTER_NLA_NOACT: Self = Self(33554432);
    pub const ADS_FILTER_INCL_HIDDEN: Self = Self(67108864);
    pub const ADS_FILTER_ONLY_ERRORS: Self = Self(268435456);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDopeSheet_FilterFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDopeSheet_FilterFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDopeSheet_FilterFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDopeSheet_FilterFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDopeSheet_FilterFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDopeSheet_FilterFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDopeSheet_FilterFlag2(pub i32);
impl eDopeSheet_FilterFlag2 {
    pub const ADS_FILTER_NOCACHEFILES: Self = Self(2);
    pub const ADS_FILTER_NOMOVIECLIPS: Self = Self(4);
    pub const ADS_FILTER_NOHAIR: Self = Self(8);
    pub const ADS_FILTER_NOPOINTCLOUD: Self = Self(16);
    pub const ADS_FILTER_NOVOLUME: Self = Self(32);
    pub const ADS_FILTER_DRIVER_FALLBACK_AS_ERROR: Self = Self(64);
    pub const ADS_FILTER_NOLIGHTPROBE: Self = Self(128);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDopeSheet_FilterFlag2 { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDopeSheet_FilterFlag2 { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDopeSheet_FilterFlag2 { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDopeSheet_FilterFlag2 { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDopeSheet_FilterFlag2 { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDopeSheet_FilterFlag2 { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDopeSheet_Flag(pub i32);
impl eDopeSheet_Flag {
    pub const ADS_FLAG_SUMMARY_COLLAPSED: Self = Self(1);
    pub const ADS_FLAG_SHOW_DBFILTERS: Self = Self(2);
    pub const ADS_FLAG_FUZZY_NAMES: Self = Self(4);
    pub const ADS_FLAG_NO_DB_SORT: Self = Self(8);
    pub const ADS_FLAG_INVERT_FILTER: Self = Self(16);
    pub const ADS_FLAG_MINIMAL_GROUPING: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDopeSheet_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDopeSheet_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDopeSheet_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDopeSheet_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDopeSheet_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDopeSheet_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct SpaceActionOverlays_Flag(pub i32);
impl SpaceActionOverlays_Flag {
    pub const ADS_OVERLAY_SHOW_OVERLAYS: Self = Self(1);
    pub const ADS_SHOW_SCENE_STRIP_FRAME_RANGE: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for SpaceActionOverlays_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SpaceActionOverlays_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SpaceActionOverlays_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for SpaceActionOverlays_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SpaceActionOverlays_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for SpaceActionOverlays_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eSAction_Flag(pub i16);
impl eSAction_Flag {
    pub const SACTION_MOVING: Self = Self(1);
    pub const SACTION_SLIDERS: Self = Self(2);
    pub const SACTION_DRAWTIME: Self = Self(4);
    pub const SACTION_NOTRANSKEYCULL: Self = Self(16);
    pub const SACTION_POSEMARKERS_SHOW: Self = Self(64);
    pub const SACTION_NOREALTIMEUPDATES: Self = Self(1024);
    pub const SACTION_MARKERS_MOVE: Self = Self(2048);
    pub const SACTION_SHOW_INTERPOLATION: Self = Self(4096);
    pub const SACTION_SHOW_EXTREMES: Self = Self(8192);
    pub const SACTION_SHOW_MARKERS: Self = Self(16384);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eSAction_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSAction_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSAction_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eSAction_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSAction_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eSAction_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eAnimEdit_Context {
    SACTCONT_ACTION = 0,
    SACTCONT_SHAPEKEY = 1,
    SACTCONT_GPENCIL = 2,
    SACTCONT_DOPESHEET = 3,
    SACTCONT_MASK = 4,
    SACTCONT_CACHEFILE = 5,
    SACTCONT_TIMELINE = 6,
}
impl Default for eAnimEdit_Context { fn default() -> Self { Self::SACTCONT_ACTION } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eAnimEdit_AutoSnap {
    SACTSNAP_STEP = 1,
    SACTSNAP_FRAME = 2,
    SACTSNAP_MARKER = 3,
    SACTSNAP_SECOND = 4,
    SACTSNAP_TSTEP = 5,
}
impl Default for eAnimEdit_AutoSnap { fn default() -> Self { Self::SACTSNAP_STEP } }

/// Flag set (originally an enum with bitwise operators); stored as `u16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eTimeline_Cache_Flag(pub u16);
impl eTimeline_Cache_Flag {
    pub const TIME_CACHE_DISPLAY: Self = Self(1);
    pub const TIME_CACHE_SOFTBODY: Self = Self(2);
    pub const TIME_CACHE_PARTICLES: Self = Self(4);
    pub const TIME_CACHE_CLOTH: Self = Self(8);
    pub const TIME_CACHE_SMOKE: Self = Self(16);
    pub const TIME_CACHE_DYNAMICPAINT: Self = Self(32);
    pub const TIME_CACHE_RIGIDBODY: Self = Self(64);
    pub const TIME_CACHE_SIMULATION_NODES: Self = Self(128);
    pub const TIME_CACHE_COMPOSITOR: Self = Self(256);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTimeline_Cache_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTimeline_Cache_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTimeline_Cache_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eTimeline_Cache_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eTimeline_Cache_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eTimeline_Cache_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bMotionPathVert {
    pub co: [f32; 3],
    pub flag: eMotionPathVert_Flag,
}
impl Default for bMotionPathVert {
    fn default() -> Self {
        Self {
            co: core::array::from_fn(|_| 0.0),
            flag: eMotionPathVert_Flag(0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bMotionPath {
    pub points: Option<Box<bMotionPathVert>>,
    pub length: i32,
    pub start_frame: i32,
    pub end_frame: i32,
    pub color: [f32; 3],
    pub color_post: [f32; 3],
    pub line_thickness: i32,
    pub flag: eMotionPath_Flag,
    pub _pad2: [u8; 4],
    pub points_vbo: Option<Box<VertBuf>>,
    pub batch_line: Option<Box<Batch>>,
    pub batch_points: Option<Box<Batch>>,
    pub runtime: Option<Box<Runtime>>,
}
impl Default for bMotionPath {
    fn default() -> Self {
        Self {
            points: None,
            length: 0,
            start_frame: 0,
            end_frame: 0,
            color: core::array::from_fn(|_| 0.0),
            color_post: core::array::from_fn(|_| 0.0),
            line_thickness: 0,
            flag: eMotionPath_Flag(0),
            _pad2: core::array::from_fn(|_| 0),
            points_vbo: None,
            batch_line: None,
            batch_points: None,
            runtime: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bAnimVizSettings {
    pub recalc: eAnimViz_RecalcFlags,
    pub path_type: eMotionPaths_Types,
    pub path_step: i16,
    pub path_range: eMotionPath_Ranges,
    pub path_viewflag: eMotionPaths_ViewFlag,
    pub path_bakeflag: eMotionPath_BakeFlag,
    pub _pad: [u8; 4],
    pub path_sf: i32,
    pub path_ef: i32,
    pub path_bc: i32,
    pub path_ac: i32,
}
impl Default for bAnimVizSettings {
    fn default() -> Self {
        Self {
            recalc: eAnimViz_RecalcFlags(0),
            path_type: eMotionPaths_Types::MOTIONPATH_TYPE_RANGE,
            path_step: 0,
            path_range: eMotionPath_Ranges::MOTIONPATH_RANGE_SCENE,
            path_viewflag: eMotionPaths_ViewFlag::MOTIONPATH_VIEW_KFRAS | eMotionPaths_ViewFlag::MOTIONPATH_VIEW_KFNOS,
            path_bakeflag: eMotionPath_BakeFlag(0),
            _pad: core::array::from_fn(|_| 0),
            path_sf: 1,
            path_ef: 250,
            path_bc: 10,
            path_ac: 10,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bPoseChannelDrawData {
    pub solid_color: [f32; 4],
    pub wire_color: [f32; 4],
    pub bbone_matrix_len: i32,
    pub bbone_matrix: [[[f32; 4]; 4]; 0],
}
impl Default for bPoseChannelDrawData {
    fn default() -> Self {
        Self {
            solid_color: core::array::from_fn(|_| 0.0),
            wire_color: core::array::from_fn(|_| 0.0),
            bbone_matrix_len: 0,
            bbone_matrix: core::array::from_fn(|_| core::array::from_fn(|_| core::array::from_fn(|_| 0.0))),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bPoseChannel_BBoneSegmentBoundary {
    pub point: [f32; 3],
    pub plane_normal: [f32; 3],
    pub plane_offset: f32,
    pub depth_scale: f32,
}
impl Default for bPoseChannel_BBoneSegmentBoundary {
    fn default() -> Self {
        Self {
            point: core::array::from_fn(|_| 0.0),
            plane_normal: core::array::from_fn(|_| 0.0),
            plane_offset: 0.0,
            depth_scale: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct bPoseChannel_Runtime {
    pub session_uid: SessionUID,
    pub bone_index: i64,
    pub deform_dual_quat: DualQuat,
    pub bbone_segments: i32,
    pub bbone_arc_length_reciprocal: f32,
    pub flag: bPoseChannelRuntimeFlag,
    pub _pad1: [u8; 3],
    pub bbone_rest_mats: Option<Box<Mat4>>,
    pub bbone_pose_mats: Option<Box<Mat4>>,
    pub bbone_deform_mats: Option<Box<Mat4>>,
    pub bbone_dual_quats: Option<Box<DualQuat>>,
    pub bbone_segment_boundaries: Option<Box<bPoseChannel_BBoneSegmentBoundary>>,
    pub _pad: *mut core::ffi::c_void,
}
impl Default for bPoseChannel_Runtime {
    fn default() -> Self {
        Self {
            session_uid: Default::default(),
            bone_index: BONE_INDEX_UNKNOWN,
            deform_dual_quat: Default::default(),
            bbone_segments: 0,
            bbone_arc_length_reciprocal: 0.0,
            flag: bPoseChannelRuntimeFlag(0),
            _pad1: core::array::from_fn(|_| 0),
            bbone_rest_mats: None,
            bbone_pose_mats: None,
            bbone_deform_mats: None,
            bbone_dual_quats: None,
            bbone_segment_boundaries: None,
            _pad: core::ptr::null_mut(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct bPoseChannel {
    pub prop: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub constraints: ListBaseT<bConstraint>,
    pub name: [u8; 64],
    pub flag: ePchan_Flag,
    pub ikflag: ePchan_IkFlag,
    pub protectflag: i16,
    pub agrp_index: i16,
    pub constflag: ePchan_ConstFlag,
    pub selectflag: i8,
    pub drawflag: ePchan_DrawFlag,
    pub bboneflag: i8,
    pub _pad0: [u8; 4],
    pub parent: Option<Box<bPoseChannel>>,
    pub child: Option<Box<bPoseChannel>>,
    pub iktree: ListBaseT<PoseTree>,
    pub siktree: ListBaseT<tSplineIK_Tree>,
    pub mpath: Option<Box<bMotionPath>>,
    pub custom: Option<Box<Object>>,
    pub custom_tx: Option<Box<bPoseChannel>>,
    pub custom_scale: f32,
    pub custom_scale_xyz: [f32; 3],
    pub custom_translation: [f32; 3],
    pub custom_rotation_euler: [f32; 3],
    pub custom_shape_wire_width: f32,
    pub loc: [f32; 3],
    pub scale: [f32; 3],
    pub eul: [f32; 3],
    pub quat: [f32; 4],
    pub rotAxis: [f32; 3],
    pub rotAngle: f32,
    pub rotmode: eRotationModes,
    pub _pad: [u8; 6],
    pub chan_mat: [[f32; 4]; 4],
    pub pose_mat: [[f32; 4]; 4],
    pub disp_mat: [[f32; 4]; 4],
    pub disp_tail_mat: [[f32; 4]; 4],
    pub constinv: [[f32; 4]; 4],
    pub pose_head: [f32; 3],
    pub pose_tail: [f32; 3],
    pub limitmin: [f32; 3],
    pub limitmax: [f32; 3],
    pub stiffness: [f32; 3],
    pub ikstretch: f32,
    pub ikrotweight: f32,
    pub iklinweight: f32,
    pub roll1: f32,
    pub roll2: f32,
    pub curve_in_x: f32,
    pub curve_in_z: f32,
    pub curve_out_x: f32,
    pub curve_out_z: f32,
    pub ease1: f32,
    pub ease2: f32,
    pub scale_in_x: f32,
    pub scale_in_z: f32,
    pub scale_out_x: f32,
    pub scale_out_z: f32,
    pub scale_in: [f32; 3],
    pub scale_out: [f32; 3],
    pub bbone_prev: Option<Box<bPoseChannel>>,
    pub bbone_next: Option<Box<bPoseChannel>>,
    pub temp: *mut core::ffi::c_void,
    pub draw_data: Option<Box<bPoseChannelDrawData>>,
    pub orig_pchan: Option<Box<bPoseChannel>>,
    pub color: BoneColor,
    pub runtime: bPoseChannel_Runtime,
}
impl Default for bPoseChannel {
    fn default() -> Self {
        Self {
            prop: None,
            system_properties: None,
            constraints: ListBaseT::default(),
            name: core::array::from_fn(|_| 0),
            flag: ePchan_Flag(0),
            ikflag: ePchan_IkFlag(0),
            protectflag: 0,
            agrp_index: 0,
            constflag: ePchan_ConstFlag(0),
            selectflag: 0,
            drawflag: ePchan_DrawFlag(0),
            bboneflag: 0,
            _pad0: core::array::from_fn(|_| 0),
            parent: None,
            child: None,
            iktree: ListBaseT::default(),
            siktree: ListBaseT::default(),
            mpath: None,
            custom: None,
            custom_tx: None,
            custom_scale: 0.0,
            custom_scale_xyz: [1.0, 1.0, 1.0],
            custom_translation: [0.0, 0.0, 0.0],
            custom_rotation_euler: core::array::from_fn(|_| 0.0),
            custom_shape_wire_width: 0.0,
            loc: core::array::from_fn(|_| 0.0),
            scale: [1.0, 1.0, 1.0],
            eul: core::array::from_fn(|_| 0.0),
            quat: [1.0, 0.0, 0.0, 0.0],
            rotAxis: core::array::from_fn(|_| 0.0),
            rotAngle: 0.0,
            rotmode: eRotationModes::ROT_MODE_QUAT,
            _pad: core::array::from_fn(|_| 0),
            chan_mat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            pose_mat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            disp_mat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            disp_tail_mat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            constinv: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            pose_head: core::array::from_fn(|_| 0.0),
            pose_tail: core::array::from_fn(|_| 0.0),
            limitmin: core::array::from_fn(|_| 0.0),
            limitmax: core::array::from_fn(|_| 0.0),
            stiffness: core::array::from_fn(|_| 0.0),
            ikstretch: 0.0,
            ikrotweight: 0.0,
            iklinweight: 0.0,
            roll1: 0.0,
            roll2: 0.0,
            curve_in_x: 0.0,
            curve_in_z: 0.0,
            curve_out_x: 0.0,
            curve_out_z: 0.0,
            ease1: 0.0,
            ease2: 0.0,
            scale_in_x: 0.0,
            scale_in_z: 0.0,
            scale_out_x: 0.0,
            scale_out_z: 0.0,
            scale_in: [1.0, 1.0, 1.0],
            scale_out: [1.0, 1.0, 1.0],
            bbone_prev: None,
            bbone_next: None,
            temp: core::ptr::null_mut(),
            draw_data: None,
            orig_pchan: None,
            color: Default::default(),
            runtime: Default::default(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bPose {
    pub chanbase: ListBaseT<bPoseChannel>,
    pub flag: ePose_Flags,
    pub _pad: [u8; 2],
    pub ctime: f32,
    pub stride_offset: [f32; 3],
    pub cyclic_offset: [f32; 3],
    pub agroups: ListBaseT<bActionGroup>,
    pub active_group: i32,
    pub iksolver: ePose_IKSolverType,
    pub ikparam: Option<Box<bItasc>>,
    pub avs: bAnimVizSettings,
    pub runtime: Option<Box<bPoseRuntime>>,
}
impl Default for bPose {
    fn default() -> Self {
        Self {
            chanbase: ListBaseT::default(),
            flag: ePose_Flags(0),
            _pad: core::array::from_fn(|_| 0),
            ctime: 0.0,
            stride_offset: core::array::from_fn(|_| 0.0),
            cyclic_offset: core::array::from_fn(|_| 0.0),
            agroups: ListBaseT::default(),
            active_group: 0,
            iksolver: ePose_IKSolverType::IKSOLVER_STANDARD,
            ikparam: None,
            avs: Default::default(),
            runtime: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bIKParam {
    pub iksolver: ePose_IKSolverType,
}
impl Default for bIKParam {
    fn default() -> Self {
        Self {
            iksolver: ePose_IKSolverType::IKSOLVER_STANDARD,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bItasc {
    pub iksolver: ePose_IKSolverType,
    pub precision: f32,
    pub numiter: i16,
    pub numstep: i16,
    pub minstep: f32,
    pub maxstep: f32,
    pub solver: eItasc_Solver,
    pub flag: eItasc_Flags,
    pub feedback: f32,
    pub maxvel: f32,
    pub dampmax: f32,
    pub dampeps: f32,
}
impl Default for bItasc {
    fn default() -> Self {
        Self {
            iksolver: ePose_IKSolverType::IKSOLVER_ITASC,
            precision: 0.005,
            numiter: 100,
            numstep: 4,
            minstep: 0.01,
            maxstep: 0.06,
            solver: eItasc_Solver::ITASC_SOLVER_SDLS,
            flag: eItasc_Flags::ITASC_AUTO_STEP | eItasc_Flags::ITASC_INITIAL_REITERATION,
            feedback: 20.0,
            maxvel: 50.0,
            dampmax: 0.5,
            dampeps: 0.15,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bActionGroup {
    pub next: Option<Box<bActionGroup>>,
    pub prev: Option<Box<bActionGroup>>,
    pub channels: ListBaseT<FCurve>,
    pub fcurve_range_start: i32,
    pub fcurve_range_length: i32,
    pub channelbag: Option<Box<ActionChannelbag>>,
    pub flag: eActionGroup_Flag,
    pub customCol: i32,
    pub name: [u8; 64],
    pub cs: ThemeWireColor,
}
impl Default for bActionGroup {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            channels: ListBaseT::default(),
            fcurve_range_start: 0,
            fcurve_range_length: 0,
            channelbag: None,
            flag: eActionGroup_Flag(0),
            customCol: 0,
            name: core::array::from_fn(|_| 0),
            cs: Default::default(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bAction {
    pub id: ID,
    pub layer_array: Option<Box<Option<Box<ActionLayer>>>>,
    pub layer_array_num: i32,
    pub layer_active_index: i32,
    pub slot_array: Option<Box<Option<Box<ActionSlot>>>>,
    pub slot_array_num: i32,
    pub last_slot_handle: i32,
    pub strip_keyframe_data_array: Option<Box<Option<Box<ActionStripKeyframeData>>>>,
    pub strip_keyframe_data_array_num: i32,
    pub _pad0: [u8; 4],
    pub curves: ListBaseT<FCurve>,
    pub groups: ListBaseT<bActionGroup>,
    pub markers: ListBaseT<TimeMarker>,
    pub flag: eAction_Flags,
    pub active_marker: i32,
    pub idroot: i32,
    pub _pad1: [u8; 4],
    pub frame_start: f32,
    pub frame_end: f32,
    pub preview: Option<Box<PreviewImage>>,
}
impl Default for bAction {
    fn default() -> Self {
        Self {
            id: Default::default(),
            layer_array: None,
            layer_array_num: 0,
            layer_active_index: 0,
            slot_array: None,
            slot_array_num: 0,
            last_slot_handle: DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE,
            strip_keyframe_data_array: None,
            strip_keyframe_data_array_num: 0,
            _pad0: core::array::from_fn(|_| 0),
            curves: ListBaseT::default(),
            groups: ListBaseT::default(),
            markers: ListBaseT::default(),
            flag: eAction_Flags(0),
            active_marker: 0,
            idroot: 0,
            _pad1: core::array::from_fn(|_| 0),
            frame_start: 0.0,
            frame_end: 0.0,
            preview: None,
        }
    }
}
impl bAction { pub const ID_TYPE: ID_Type = ID_Type::ID_AC; }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AnimationChannelType {
    UNKNOWN = 0,
    DATA = 1,
    SUMMARY = 2,
}
impl Default for AnimationChannelType { fn default() -> Self { Self::UNKNOWN } }

/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct AnimationChannelFlags(pub i8);
impl AnimationChannelFlags {
    pub const ANIM_CHANNEL_DIRTY_DATA: Self = Self(1);
    pub const ANIM_CHANNEL_DIRTY_SETTINGS: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for AnimationChannelFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for AnimationChannelFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for AnimationChannelFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for AnimationChannelFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for AnimationChannelFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for AnimationChannelFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bDopeSheet {
    pub source: Option<Box<ID>>,
    pub filter_grp: Option<Box<Collection>>,
    pub searchstr: [u8; 64],
    pub filterflag: eDopeSheet_FilterFlag,
    pub filterflag2: eDopeSheet_FilterFlag2,
    pub flag: eDopeSheet_Flag,
    pub renameIndex: i32,
}
impl Default for bDopeSheet {
    fn default() -> Self {
        Self {
            source: None,
            filter_grp: None,
            searchstr: core::array::from_fn(|_| Default::default()),
            filterflag: eDopeSheet_FilterFlag(0),
            filterflag2: eDopeSheet_FilterFlag2(0),
            flag: eDopeSheet_Flag(0),
            renameIndex: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct SpaceActionOverlays {
    pub flag: SpaceActionOverlays_Flag,
    pub _pad0: [u8; 4],
}
impl Default for SpaceActionOverlays {
    fn default() -> Self {
        Self {
            flag: SpaceActionOverlays_Flag(0),
            _pad0: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct SpaceChannelDNAIdentifier {
    pub channel_owner_id: Option<Box<ID>>,
    pub channel_parent_id: Option<Box<ID>>,
    pub source_rna_path: *mut core::ffi::c_char,
}
impl Default for SpaceChannelDNAIdentifier {
    fn default() -> Self {
        Self {
            channel_owner_id: None,
            channel_parent_id: None,
            source_rna_path: core::ptr::null_mut(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct SpaceChannelDNAState {
    pub next: Option<Box<SpaceChannelDNAState>>,
    pub prev: Option<Box<SpaceChannelDNAState>>,
    pub identifier: SpaceChannelDNAIdentifier,
    pub is_collapsed: u8,
    pub _pad0: [u8; 3],
    pub last_used: i32,
}
impl Default for SpaceChannelDNAState {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            identifier: Default::default(),
            is_collapsed: 0,
            _pad0: core::array::from_fn(|_| 0),
            last_used: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct SpaceAction {
    pub regionbase: ListBaseT<ARegion>,
    pub spacetype: i8,
    pub link_flag: i8,
    pub _pad0: [u8; 6],
    pub v2d: View2D,
    pub action: Option<Box<bAction>>,
    pub ads: bDopeSheet,
    pub timeslide: f32,
    pub flag: eSAction_Flag,
    pub mode: eAnimEdit_Context,
    pub mode_prev: i8,
    pub autosnap: i8,
    pub _pad1: i8,
    pub cache_display: eTimeline_Cache_Flag,
    pub _pad2: [u8; 4],
    pub overlays: SpaceActionOverlays,
    pub channel_ui_states: ListBaseT<SpaceChannelDNAState>,
    pub active_channel_identifier: SpaceChannelDNAIdentifier,
    pub runtime: Option<Box<SpaceAction_Runtime>>,
}
impl Default for SpaceAction {
    fn default() -> Self {
        Self {
            regionbase: ListBaseT::default(),
            spacetype: 0,
            link_flag: 0,
            _pad0: core::array::from_fn(|_| 0),
            v2d: Default::default(),
            action: None,
            ads: Default::default(),
            timeslide: 0.0,
            flag: eSAction_Flag(0),
            mode: eAnimEdit_Context::SACTCONT_ACTION,
            mode_prev: 0,
            autosnap: 0,
            _pad1: 0,
            cache_display: eTimeline_Cache_Flag(0),
            _pad2: core::array::from_fn(|_| 0),
            overlays: Default::default(),
            channel_ui_states: ListBaseT::default(),
            active_channel_identifier: Default::default(),
            runtime: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ActionLayer {
    pub name: [u8; 64],
    pub influence: f32,
    pub layer_flags: u8,
    pub layer_mix_mode: i8,
    pub _pad0: [u8; 2],
    pub strip_array: Option<Box<Option<Box<ActionStrip>>>>,
    pub strip_array_num: i32,
    pub _pad1: [u8; 4],
}
impl Default for ActionLayer {
    fn default() -> Self {
        Self {
            name: core::array::from_fn(|_| 0),
            influence: 1.0,
            layer_flags: 0,
            layer_mix_mode: 0,
            _pad0: core::array::from_fn(|_| 0),
            strip_array: None,
            strip_array_num: 0,
            _pad1: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ActionSlot {
    pub identifier: [u8; 258],
    pub idtype: i16,
    pub handle: i32,
    pub slot_flags: i8,
    pub _pad1: [u8; 7],
    pub runtime: Option<Box<SlotRuntime>>,
}
impl Default for ActionSlot {
    fn default() -> Self {
        Self {
            identifier: core::array::from_fn(|_| Default::default()),
            idtype: 0,
            handle: 0,
            slot_flags: 0,
            _pad1: core::array::from_fn(|_| 0),
            runtime: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ActionStrip {
    pub strip_type: i8,
    pub _pad0: [u8; 3],
    pub data_index: i32,
    pub frame_start: f32,
    pub frame_end: f32,
    pub frame_offset: f32,
    pub _pad1: [u8; 4],
}
impl Default for ActionStrip {
    fn default() -> Self {
        Self {
            strip_type: 0,
            _pad0: core::array::from_fn(|_| 0),
            data_index: -1,
            frame_start: -f32::INFINITY,
            frame_end: f32::INFINITY,
            frame_offset: 0.0,
            _pad1: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ActionStripKeyframeData {
    pub channelbag_array: Option<Box<Option<Box<ActionChannelbag>>>>,
    pub channelbag_array_num: i32,
    pub _pad: [u8; 4],
}
impl Default for ActionStripKeyframeData {
    fn default() -> Self {
        Self {
            channelbag_array: None,
            channelbag_array_num: 0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ActionChannelbag {
    pub slot_handle: i32,
    pub group_array_num: i32,
    pub group_array: Option<Box<Option<Box<bActionGroup>>>>,
    pub _pad: [u8; 4],
    pub fcurve_array_num: i32,
    pub fcurve_array: Option<Box<Option<Box<FCurve>>>>,
}
impl Default for ActionChannelbag {
    fn default() -> Self {
        Self {
            slot_handle: 0,
            group_array_num: 0,
            group_array: None,
            _pad: core::array::from_fn(|_| 0),
            fcurve_array_num: 0,
            fcurve_array: None,
        }
    }
}


/// Custom bone length rule: 1.0 when the pose channel opts out of custom
/// bone size, otherwise the bone length.
pub fn pchan_custom_bone_length(drawflag: ePchan_DrawFlag, bone_length: f32) -> f32 {
    if drawflag.contains(ePchan_DrawFlag::PCHAN_DRAW_NO_CUSTOM_BONE_SIZE) {
        1.0
    } else {
        bone_length
    }
}


// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_session_uid_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct SessionUID {
    pub uid_: u64,
}
impl Default for SessionUID {
    fn default() -> Self {
        Self {
            uid_: 0,
        }
    }
}

// From DNA_vec_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct DualQuat {
    pub quat: [f32; 4],
    pub trans: [f32; 4],
    pub scale: [[f32; 4]; 4],
    pub scale_weight: f32,
}
impl Default for DualQuat {
    fn default() -> Self {
        Self {
            quat: core::array::from_fn(|_| 0.0),
            trans: core::array::from_fn(|_| 0.0),
            scale: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            scale_weight: 0.0,
        }
    }
}

// From DNA_armature_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoneColor {
    pub palette_index: i8,
    pub _pad0: [u8; 7],
    pub custom: ThemeWireColor,
}
impl Default for BoneColor {
    fn default() -> Self {
        Self {
            palette_index: 0,
            _pad0: core::array::from_fn(|_| 0),
            custom: Default::default(),
        }
    }
}

// From DNA_theme_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ThemeWireColor {
    pub solid: [u8; 4],
    pub select: [u8; 4],
    pub active: [u8; 4],
    pub flag: i16,
    pub _pad0: [u8; 2],
}
impl Default for ThemeWireColor {
    fn default() -> Self {
        Self {
            solid: core::array::from_fn(|_| 0),
            select: core::array::from_fn(|_| 0),
            active: core::array::from_fn(|_| 0),
            flag: 0,
            _pad0: core::array::from_fn(|_| 0),
        }
    }
}

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: Option<Box<ID>>,
    pub lib: Option<Box<Library>>,
    pub asset_data: Option<Box<AssetMetaData>>,
    pub name: [u8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: Option<Box<IDOverrideLibrary>>,
    pub orig_id: Option<Box<ID>>,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: Option<Box<LibraryWeakReference>>,
    pub runtime: Option<Box<ID_Runtime>>,
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: None,
            lib: None,
            asset_data: None,
            name: core::array::from_fn(|_| 0),
            flag: 0,
            tag: 0,
            us: 0,
            icon_id: 0,
            recalc: 0,
            recalc_up_to_undo_push: 0,
            recalc_after_undo_push: 0,
            session_uid: 0,
            deep_hash: Default::default(),
            properties: None,
            system_properties: None,
            _pad1: core::ptr::null_mut(),
            override_library: None,
            orig_id: None,
            py_instance: core::ptr::null_mut(),
            library_weak_reference: None,
            runtime: None,
        }
    }
}
impl ID {
    /// Two-character type code packed from the first name bytes.
    pub fn id_type(&self) -> i16 { i16::from_le_bytes([self.name[0], self.name[1]]) }
}

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDHash {
    pub data: [u8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: Default::default(),
        }
    }
}
impl IDHash {
    pub fn hash(&self) -> u64 { u64::from_le_bytes(self.data[..8].try_into().unwrap()) }
    pub fn get_null() -> Self { Self::default() }
    pub fn is_null(&self) -> bool { *self == Self::get_null() }
}

// From DNA_view2d_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct View2D {
    pub tot: rctf,
    pub cur: rctf,
    pub vert: rcti,
    pub hor: rcti,
    pub mask: rcti,
    pub min: [f32; 2],
    pub max: [f32; 2],
    pub minzoom: f32,
    pub maxzoom: f32,
    pub scroll: eView2D_Scroll,
    pub scroll_ui: eView2D_ScrollUI,
    pub keeptot: eView2D_KeepTot,
    pub keepzoom: eView2D_KeepZoom,
    pub keepofs: eView2D_KeepOfs,
    pub flag: eView2D_Flag,
    pub align: eView2D_Align,
    pub winx: i16,
    pub winy: i16,
    pub oldwinx: i16,
    pub oldwiny: i16,
    pub around: i16,
    pub alpha_vert: i8,
    pub alpha_hor: i8,
    pub _pad: [u8; 2],
    pub page_size_y: f32,
    pub sms: Option<Box<SmoothView2DStore>>,
    pub smooth_timer: Option<Box<wmTimer>>,
}
impl Default for View2D {
    fn default() -> Self {
        Self {
            tot: Default::default(),
            cur: Default::default(),
            vert: Default::default(),
            hor: Default::default(),
            mask: Default::default(),
            min: core::array::from_fn(|_| 0.0),
            max: core::array::from_fn(|_| 0.0),
            minzoom: 0.0,
            maxzoom: 0.0,
            scroll: eView2D_Scroll(0),
            scroll_ui: eView2D_ScrollUI(0),
            keeptot: eView2D_KeepTot::V2D_KEEPTOT_FREE,
            keepzoom: eView2D_KeepZoom(0),
            keepofs: eView2D_KeepOfs(0),
            flag: eView2D_Flag(0),
            align: eView2D_Align(0),
            winx: 0,
            winy: 0,
            oldwinx: 0,
            oldwiny: 0,
            around: 0,
            alpha_vert: 0,
            alpha_hor: 0,
            _pad: core::array::from_fn(|_| 0),
            page_size_y: 0.0,
            sms: None,
            smooth_timer: None,
        }
    }
}

// From DNA_vec_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl Default for rctf {
    fn default() -> Self {
        Self {
            xmin: 0.0,
            xmax: 0.0,
            ymin: 0.0,
            ymax: 0.0,
        }
    }
}

// From DNA_vec_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl Default for rcti {
    fn default() -> Self {
        Self {
            xmin: 0,
            xmax: 0,
            ymin: 0,
            ymax: 0,
        }
    }
}

// From DNA_view2d_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eView2D_Scroll(pub i16);
impl eView2D_Scroll {
    pub const V2D_SCROLL_LEFT: Self = Self(1);
    pub const V2D_SCROLL_RIGHT: Self = Self(2);
    pub const V2D_SCROLL_VERTICAL: Self = Self(3);
    pub const V2D_SCROLL_TOP: Self = Self(4);
    pub const V2D_SCROLL_BOTTOM: Self = Self(8);
    pub const V2D_SCROLL_HORIZONTAL: Self = Self(12);
    pub const V2D_SCROLL_VERTICAL_HANDLES: Self = Self(32);
    pub const V2D_SCROLL_HORIZONTAL_HANDLES: Self = Self(64);
    pub const V2D_SCROLL_VERTICAL_HIDE: Self = Self(128);
    pub const V2D_SCROLL_HORIZONTAL_HIDE: Self = Self(256);
    pub const V2D_SCROLL_VERTICAL_FULLR: Self = Self(512);
    pub const V2D_SCROLL_HORIZONTAL_FULLR: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eView2D_Scroll { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eView2D_Scroll { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eView2D_Scroll { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eView2D_Scroll { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eView2D_Scroll { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eView2D_Scroll { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_view2d_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eView2D_ScrollUI(pub i16);
impl eView2D_ScrollUI {
    pub const V2D_SCROLL_H_ACTIVE: Self = Self(1);
    pub const V2D_SCROLL_V_ACTIVE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eView2D_ScrollUI { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eView2D_ScrollUI { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eView2D_ScrollUI { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eView2D_ScrollUI { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eView2D_ScrollUI { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eView2D_ScrollUI { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_view2d_types.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eView2D_KeepTot {
    V2D_KEEPTOT_FREE = 0,
    V2D_KEEPTOT_BOUNDS = 1,
    V2D_KEEPTOT_STRICT = 2,
}
impl Default for eView2D_KeepTot { fn default() -> Self { Self::V2D_KEEPTOT_FREE } }

// From DNA_view2d_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eView2D_KeepZoom(pub i16);
impl eView2D_KeepZoom {
    pub const V2D_LIMITZOOM: Self = Self(1);
    pub const V2D_KEEPASPECT: Self = Self(2);
    pub const V2D_KEEPZOOM: Self = Self(4);
    pub const V2D_LOCKZOOM_X: Self = Self(256);
    pub const V2D_LOCKZOOM_Y: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eView2D_KeepZoom { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eView2D_KeepZoom { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eView2D_KeepZoom { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eView2D_KeepZoom { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eView2D_KeepZoom { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eView2D_KeepZoom { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_view2d_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eView2D_KeepOfs(pub i16);
impl eView2D_KeepOfs {
    pub const V2D_LOCKOFS_X: Self = Self(2);
    pub const V2D_LOCKOFS_Y: Self = Self(4);
    pub const V2D_KEEPOFS_X: Self = Self(8);
    pub const V2D_KEEPOFS_Y: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eView2D_KeepOfs { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eView2D_KeepOfs { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eView2D_KeepOfs { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eView2D_KeepOfs { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eView2D_KeepOfs { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eView2D_KeepOfs { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_view2d_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eView2D_Flag(pub i16);
impl eView2D_Flag {
    pub const V2D_VIEWSYNC_SCREEN_TIME: Self = Self(1);
    pub const V2D_VIEWSYNC_AREA_VERTICAL: Self = Self(2);
    pub const V2D_PIXELOFS_X: Self = Self(4);
    pub const V2D_PIXELOFS_Y: Self = Self(8);
    pub const V2D_IS_NAVIGATING: Self = Self(512);
    pub const V2D_IS_INIT: Self = Self(1024);
    pub const V2D_SNAP_TO_PAGESIZE_Y: Self = Self(2048);
    pub const V2D_ZOOM_IGNORE_KEEPOFS: Self = Self(4096);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eView2D_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eView2D_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eView2D_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eView2D_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eView2D_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eView2D_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_view2d_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eView2D_Align(pub i16);
impl eView2D_Align {
    pub const V2D_ALIGN_FREE: Self = Self(0);
    pub const V2D_ALIGN_NO_POS_X: Self = Self(1);
    pub const V2D_ALIGN_NO_NEG_X: Self = Self(2);
    pub const V2D_ALIGN_NO_POS_Y: Self = Self(4);
    pub const V2D_ALIGN_NO_NEG_Y: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eView2D_Align { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eView2D_Align { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eView2D_Align { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eView2D_Align { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eView2D_Align { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eView2D_Align { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_ID_enums.h:
/// Enumeration stored as `u16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ID_Type {
    ID_SCE = 17235,
    ID_LI = 18764,
    ID_OB = 16975,
    ID_ME = 17741,
    ID_CU_LEGACY = 21827,
    ID_MB = 16973,
    ID_MA = 16717,
    ID_TE = 17748,
    ID_IM = 19785,
    ID_LT = 21580,
    ID_LA = 16716,
    ID_CA = 16707,
    ID_KE = 17739,
    ID_WO = 20311,
    ID_SCR = 21075,
    ID_VF = 18006,
    ID_TXT = 22612,
    ID_SPK = 19283,
    ID_SO = 20307,
    ID_GR = 21063,
    ID_AR = 21057,
    ID_AC = 17217,
    ID_NT = 21582,
    ID_BR = 21058,
    ID_PA = 16720,
    ID_GD_LEGACY = 17479,
    ID_WM = 19799,
    ID_MC = 17229,
    ID_MSK = 21325,
    ID_LS = 21324,
    ID_PAL = 19536,
    ID_PC = 17232,
    ID_CF = 17987,
    ID_WS = 21335,
    ID_LP = 20556,
    ID_CV = 22083,
    ID_PT = 21584,
    ID_VO = 20310,
    ID_GP = 20551,
    ID_OV = 22095,
}
impl Default for ID_Type { fn default() -> Self { Self::ID_SCE } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_emotionpathvert_flag_values() {
        assert_eq!(eMotionPathVert_Flag::MOTIONPATH_VERT_SEL.bits(), 1);
        assert_eq!(eMotionPathVert_Flag::MOTIONPATH_VERT_KEY.bits(), 2);
        assert_eq!(eMotionPathVert_Flag::MOTIONPATH_VERT_EVALUATED.bits(), 4);
    }
    #[test] fn enum_emotionpath_flag_values() {
        assert_eq!(eMotionPath_Flag::MOTIONPATH_FLAG_BHEAD.bits(), 1);
        assert_eq!(eMotionPath_Flag::MOTIONPATH_FLAG_EDIT.bits(), 2);
        assert_eq!(eMotionPath_Flag::MOTIONPATH_FLAG_CUSTOM.bits(), 4);
    }
    #[test] fn enum_eanimviz_recalcflags_values() {
        assert_eq!(eAnimViz_RecalcFlags::ANIMVIZ_RECALC_PATHS.bits(), 1);
    }
    #[test] fn enum_emotionpaths_types_values() {
        assert_eq!(eMotionPaths_Types::MOTIONPATH_TYPE_RANGE as i64, 0);
        assert_eq!(eMotionPaths_Types::MOTIONPATH_TYPE_ACFRA as i64, 1);
    }
    #[test] fn enum_emotionpath_ranges_values() {
        assert_eq!(eMotionPath_Ranges::MOTIONPATH_RANGE_SCENE as i64, 0);
        assert_eq!(eMotionPath_Ranges::MOTIONPATH_RANGE_KEYS_SELECTED as i64, 1);
        assert_eq!(eMotionPath_Ranges::MOTIONPATH_RANGE_KEYS_ALL as i64, 2);
    }
    #[test] fn enum_emotionpaths_viewflag_values() {
        assert_eq!(eMotionPaths_ViewFlag::MOTIONPATH_VIEW_FNUMS.bits(), 1);
        assert_eq!(eMotionPaths_ViewFlag::MOTIONPATH_VIEW_KFRAS.bits(), 2);
        assert_eq!(eMotionPaths_ViewFlag::MOTIONPATH_VIEW_KFNOS.bits(), 4);
    }
    #[test] fn enum_emotionpath_bakeflag_values() {
        assert_eq!(eMotionPath_BakeFlag::MOTIONPATH_BAKE_HEADS.bits(), 2);
        assert_eq!(eMotionPath_BakeFlag::MOTIONPATH_BAKE_HAS_PATHS.bits(), 4);
        assert_eq!(eMotionPath_BakeFlag::MOTIONPATH_BAKE_CAMERA_SPACE.bits(), 8);
    }
    #[test] fn enum_bposechannelruntimeflag_values() {
        assert_eq!(bPoseChannelRuntimeFlag::POSE_RUNTIME_TRANSFORM.bits(), 1);
        assert_eq!(bPoseChannelRuntimeFlag::POSE_RUNTIME_HINGE_CHILD_TRANSFORM.bits(), 2);
        assert_eq!(bPoseChannelRuntimeFlag::POSE_RUNTIME_TRANSFORM_CHILD.bits(), 4);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<bMotionPathVert>(), 16, "bMotionPathVert");
        assert_eq!(core::mem::size_of::<bMotionPath>(), 88, "bMotionPath");
        assert_eq!(core::mem::size_of::<bAnimVizSettings>(), 32, "bAnimVizSettings");
        assert_eq!(core::mem::size_of::<bPoseChannelDrawData>(), 36, "bPoseChannelDrawData");
        assert_eq!(core::mem::size_of::<bPoseChannel_BBoneSegmentBoundary>(), 32, "bPoseChannel_BBoneSegmentBoundary");
        assert_eq!(core::mem::size_of::<bPoseChannel_Runtime>(), 176, "bPoseChannel_Runtime");
        assert_eq!(core::mem::size_of::<bPoseChannel>(), 1008, "bPoseChannel");
        assert_eq!(core::mem::size_of::<bPose>(), 120, "bPose");
        assert_eq!(core::mem::size_of::<bIKParam>(), 4, "bIKParam");
        assert_eq!(core::mem::size_of::<bItasc>(), 40, "bItasc");
        assert_eq!(core::mem::size_of::<bActionGroup>(), 136, "bActionGroup");
        assert_eq!(core::mem::size_of::<bAction>(), 536, "bAction");
        assert_eq!(core::mem::size_of::<bDopeSheet>(), 96, "bDopeSheet");
        assert_eq!(core::mem::size_of::<SpaceActionOverlays>(), 8, "SpaceActionOverlays");
        assert_eq!(core::mem::size_of::<SpaceChannelDNAIdentifier>(), 24, "SpaceChannelDNAIdentifier");
        assert_eq!(core::mem::size_of::<SpaceChannelDNAState>(), 48, "SpaceChannelDNAState");
        assert_eq!(core::mem::size_of::<SpaceAction>(), 352, "SpaceAction");
        assert_eq!(core::mem::size_of::<ActionLayer>(), 88, "ActionLayer");
        assert_eq!(core::mem::size_of::<ActionSlot>(), 280, "ActionSlot");
        assert_eq!(core::mem::size_of::<ActionStrip>(), 24, "ActionStrip");
        assert_eq!(core::mem::size_of::<ActionStripKeyframeData>(), 16, "ActionStripKeyframeData");
        assert_eq!(core::mem::size_of::<ActionChannelbag>(), 32, "ActionChannelbag");
    }
    #[test] fn struct_defaults() {
        assert_eq!(bMotionPath::default().length, 0);
        assert_eq!(bAnimVizSettings::default().path_step, 0);
        assert_eq!(bPoseChannelDrawData::default().bbone_matrix_len, 0);
        assert_eq!(bPoseChannel_Runtime::default().bbone_segments, 0);
        assert_eq!(bPoseChannel::default().protectflag, 0);
        assert_eq!(bPose::default().active_group, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for bPoseChannel_Runtime {
    fn clone(&self) -> Self {
        Self { session_uid: self.session_uid.clone(), bone_index: self.bone_index.clone(), deform_dual_quat: self.deform_dual_quat.clone(), bbone_segments: self.bbone_segments.clone(), bbone_arc_length_reciprocal: self.bbone_arc_length_reciprocal.clone(), flag: self.flag.clone(), _pad1: self._pad1.clone(), bbone_rest_mats: self.bbone_rest_mats.clone(), bbone_pose_mats: self.bbone_pose_mats.clone(), bbone_deform_mats: self.bbone_deform_mats.clone(), bbone_dual_quats: self.bbone_dual_quats.clone(), bbone_segment_boundaries: self.bbone_segment_boundaries.clone(), _pad: self._pad }
    }
}
impl PartialEq for bPoseChannel_Runtime {
    fn eq(&self, other: &Self) -> bool {
        self.session_uid == other.session_uid && self.bone_index == other.bone_index && self.deform_dual_quat == other.deform_dual_quat && self.bbone_segments == other.bbone_segments && self.bbone_arc_length_reciprocal == other.bbone_arc_length_reciprocal && self.flag == other.flag && self._pad1 == other._pad1 && self.bbone_rest_mats == other.bbone_rest_mats && self.bbone_pose_mats == other.bbone_pose_mats && self.bbone_deform_mats == other.bbone_deform_mats && self.bbone_dual_quats == other.bbone_dual_quats && self.bbone_segment_boundaries == other.bbone_segment_boundaries && self._pad == other._pad
    }
}
impl Clone for bPoseChannel {
    fn clone(&self) -> Self {
        Self { prop: self.prop.clone(), system_properties: self.system_properties.clone(), constraints: self.constraints.clone(), name: self.name.clone(), flag: self.flag.clone(), ikflag: self.ikflag.clone(), protectflag: self.protectflag.clone(), agrp_index: self.agrp_index.clone(), constflag: self.constflag.clone(), selectflag: self.selectflag.clone(), drawflag: self.drawflag.clone(), bboneflag: self.bboneflag.clone(), _pad0: self._pad0.clone(), parent: self.parent.clone(), child: self.child.clone(), iktree: self.iktree.clone(), siktree: self.siktree.clone(), mpath: self.mpath.clone(), custom: self.custom.clone(), custom_tx: self.custom_tx.clone(), custom_scale: self.custom_scale.clone(), custom_scale_xyz: self.custom_scale_xyz.clone(), custom_translation: self.custom_translation.clone(), custom_rotation_euler: self.custom_rotation_euler.clone(), custom_shape_wire_width: self.custom_shape_wire_width.clone(), loc: self.loc.clone(), scale: self.scale.clone(), eul: self.eul.clone(), quat: self.quat.clone(), rotAxis: self.rotAxis.clone(), rotAngle: self.rotAngle.clone(), rotmode: self.rotmode.clone(), _pad: self._pad.clone(), chan_mat: self.chan_mat.clone(), pose_mat: self.pose_mat.clone(), disp_mat: self.disp_mat.clone(), disp_tail_mat: self.disp_tail_mat.clone(), constinv: self.constinv.clone(), pose_head: self.pose_head.clone(), pose_tail: self.pose_tail.clone(), limitmin: self.limitmin.clone(), limitmax: self.limitmax.clone(), stiffness: self.stiffness.clone(), ikstretch: self.ikstretch.clone(), ikrotweight: self.ikrotweight.clone(), iklinweight: self.iklinweight.clone(), roll1: self.roll1.clone(), roll2: self.roll2.clone(), curve_in_x: self.curve_in_x.clone(), curve_in_z: self.curve_in_z.clone(), curve_out_x: self.curve_out_x.clone(), curve_out_z: self.curve_out_z.clone(), ease1: self.ease1.clone(), ease2: self.ease2.clone(), scale_in_x: self.scale_in_x.clone(), scale_in_z: self.scale_in_z.clone(), scale_out_x: self.scale_out_x.clone(), scale_out_z: self.scale_out_z.clone(), scale_in: self.scale_in.clone(), scale_out: self.scale_out.clone(), bbone_prev: self.bbone_prev.clone(), bbone_next: self.bbone_next.clone(), temp: self.temp, draw_data: self.draw_data.clone(), orig_pchan: self.orig_pchan.clone(), color: self.color.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for bPoseChannel {
    fn eq(&self, other: &Self) -> bool {
        self.prop == other.prop && self.system_properties == other.system_properties && self.constraints == other.constraints && self.name == other.name && self.flag == other.flag && self.ikflag == other.ikflag && self.protectflag == other.protectflag && self.agrp_index == other.agrp_index && self.constflag == other.constflag && self.selectflag == other.selectflag && self.drawflag == other.drawflag && self.bboneflag == other.bboneflag && self._pad0 == other._pad0 && self.parent == other.parent && self.child == other.child && self.iktree == other.iktree && self.siktree == other.siktree && self.mpath == other.mpath && self.custom == other.custom && self.custom_tx == other.custom_tx && self.custom_scale == other.custom_scale && self.custom_scale_xyz == other.custom_scale_xyz && self.custom_translation == other.custom_translation && self.custom_rotation_euler == other.custom_rotation_euler && self.custom_shape_wire_width == other.custom_shape_wire_width && self.loc == other.loc && self.scale == other.scale && self.eul == other.eul && self.quat == other.quat && self.rotAxis == other.rotAxis && self.rotAngle == other.rotAngle && self.rotmode == other.rotmode && self._pad == other._pad && self.chan_mat == other.chan_mat && self.pose_mat == other.pose_mat && self.disp_mat == other.disp_mat && self.disp_tail_mat == other.disp_tail_mat && self.constinv == other.constinv && self.pose_head == other.pose_head && self.pose_tail == other.pose_tail && self.limitmin == other.limitmin && self.limitmax == other.limitmax && self.stiffness == other.stiffness && self.ikstretch == other.ikstretch && self.ikrotweight == other.ikrotweight && self.iklinweight == other.iklinweight && self.roll1 == other.roll1 && self.roll2 == other.roll2 && self.curve_in_x == other.curve_in_x && self.curve_in_z == other.curve_in_z && self.curve_out_x == other.curve_out_x && self.curve_out_z == other.curve_out_z && self.ease1 == other.ease1 && self.ease2 == other.ease2 && self.scale_in_x == other.scale_in_x && self.scale_in_z == other.scale_in_z && self.scale_out_x == other.scale_out_x && self.scale_out_z == other.scale_out_z && self.scale_in == other.scale_in && self.scale_out == other.scale_out && self.bbone_prev == other.bbone_prev && self.bbone_next == other.bbone_next && self.temp == other.temp && self.draw_data == other.draw_data && self.orig_pchan == other.orig_pchan && self.color == other.color && self.runtime == other.runtime
    }
}
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference && self.runtime == other.runtime
    }
}
