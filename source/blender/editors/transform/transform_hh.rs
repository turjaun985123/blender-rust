//! Rust equivalent of Blender `transform.hh`: core transform types —
//! context/flag/modifier/snap/constraint/state enums with upstream bit
//! values, modal keymap items, TransData family, TransSnap, TransCon,
//! MouseInput, custom-data containers, TransDataContainer, TransInfo, and
//! the mode/convert callback tables. Pointer fields become owned stand-ins
//! or indices; callback slots are function-pointer types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform.hh";
pub const ORIGINAL_LINES: u32 = 1186;
pub const STATUS: &str = "written-partial: DNA/context pointers are stand-in ids; callback bodies live in their own modules";

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub const IDENTITY4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

macro_rules! bitflags {
    ($name:ident, $inner:ty, $(($konst:ident, $val:expr)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $name(pub $inner);
        impl $name {
            $(pub const $konst: Self = Self($val);)+
            pub const NONE: Self = Self(0);
            pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
            pub fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
            pub fn insert(&mut self, other: Self) { self.0 |= other.0; }
            pub fn remove(&mut self, other: Self) { self.0 &= !other.0; }
            pub fn is_empty(self) -> bool { self.0 == 0 }
        }
        impl std::ops::BitOr for $name {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
        }
        impl std::ops::BitAnd for $name {
            type Output = Self;
            fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
        }
        impl std::ops::Not for $name {
            type Output = Self;
            fn not(self) -> Self { Self(!self.0) }
        }
    };
}

bitflags!(TContext, u32,
    (CTX_CAMERA, 1 << 0), (CTX_CURSOR, 1 << 1), (CTX_EDGE_DATA, 1 << 2),
    (CTX_GPENCIL_STROKES, 1 << 3), (CTX_MASK, 1 << 4), (CTX_MOVIECLIP, 1 << 5),
    (CTX_OBJECT, 1 << 6), (CTX_PAINT_CURVE, 1 << 7), (CTX_POSE_BONE, 1 << 8),
    (CTX_TEXTURE_SPACE, 1 << 9), (CTX_SEQUENCER_IMAGE, 1 << 10),
    (CTX_NO_PET, 1 << 11), (CTX_AUTOCONFIRM, 1 << 12),
    (CTX_OBMODE_XFORM_OBDATA, 1 << 13), (CTX_OBMODE_XFORM_SKIP_CHILDREN, 1 << 14),
    (CTX_VIEW2D_EDGE_PAN, 1 << 15));

bitflags!(TFlag, u32,
    (T_EDIT, 1 << 0), (T_POINTS, 1 << 1), (T_NO_CONSTRAINT, 1 << 2),
    (T_NULL_ONE, 1 << 3), (T_PROP_EDIT, 1 << 4), (T_PROP_CONNECTED, 1 << 5),
    (T_PROP_PROJECTED, 1 << 6), (T_V3D_ALIGN, 1 << 7), (T_2D_EDIT, 1 << 8),
    (T_CLIP_UV, 1 << 9), (T_AUTOIK, 1 << 10), (T_NO_MIRROR, 1 << 11),
    (T_INPUT_IS_VALUES_FINAL, 1 << 12), (T_MODAL, 1 << 13),
    (T_NO_PROJECT, 1 << 14), (T_RELEASE_CONFIRM, 1 << 15),
    (T_ALT_TRANSFORM, 1 << 16), (T_OVERRIDE_CENTER, 1 << 17),
    (T_MODAL_CURSOR_SET, 1 << 18), (T_CLNOR_REBUILD, 1 << 19),
    (T_AUTOMERGE, 1 << 20), (T_AUTOSPLIT, 1 << 21),
    (T_EVENT_DRAG_START, 1 << 22), (T_NO_CURSOR_WRAP, 1 << 23),
    (T_NO_GIZMO, 1 << 24), (T_DRAW_SNAP_SOURCE, 1 << 25),
    (T_DUPLICATED_KEYFRAMES, 1 << 26), (T_ORIGIN, 1 << 27),
    (T_VIEW_NEGATIVE, 1 << 28));
pub const T_ALL_RESTRICTIONS: TFlag = TFlag(TFlag::T_NO_CONSTRAINT.0 | TFlag::T_NULL_ONE.0);
pub const T_PROP_EDIT_ALL: TFlag =
    TFlag(TFlag::T_PROP_EDIT.0 | TFlag::T_PROP_CONNECTED.0 | TFlag::T_PROP_PROJECTED.0);
pub const T_PROP_SIZE_MIN: f32 = 1e-6;
pub const T_PROP_SIZE_MAX: f32 = 1e12;
pub const TRANSFORM_SNAP_MAX_PX: f32 = 100.0;
pub const TRANSFORM_DIST_INVALID: f32 = -f32::MAX;

bitflags!(TModifier, u32,
    (MOD_CONSTRAINT_SELECT_AXIS, 1 << 0), (MOD_PRECISION, 1 << 1),
    (MOD_SNAP, 1 << 2), (MOD_SNAP_INVERT, 1 << 3),
    (MOD_CONSTRAINT_SELECT_PLANE, 1 << 4), (MOD_NODE_ATTACH, 1 << 5),
    (MOD_SNAP_FORCED, 1 << 6), (MOD_EDIT_SNAP_SOURCE, 1 << 7),
    (MOD_NODE_FRAME, 1 << 8), (MOD_STRIP_SOFT_CLAMP, 1 << 9));

bitflags!(TSnap, u32,
    (SNAP_SOURCE_FOUND, 1 << 0), (SNAP_TARGET_FOUND, 1 << 1),
    (SNAP_MULTI_POINTS, 1 << 2));
pub const SNAP_RESETTED: TSnap = TSnap(0);

bitflags!(SnapDir, u32,
    (DIR_GLOBAL_X, 1 << 0), (DIR_GLOBAL_Y, 1 << 1), (DIR_GLOBAL_Z, 1 << 2));

bitflags!(TConstraint, u32,
    (CON_APPLY, 1 << 0), (CON_AXIS0, 1 << 1), (CON_AXIS1, 1 << 2),
    (CON_AXIS2, 1 << 3), (CON_SELECT, 1 << 4), (CON_USER, 1 << 5));

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum TState {
    #[default]
    Starting = 0,
    Running = 1,
    Confirm = 2,
    Cancel = 3,
}

bitflags!(RedrawFlag, u32, (TREDRAW_SOFT, 1 << 0), (TREDRAW_HARD, (1 << 1) | (1 << 0)));
pub const TREDRAW_NOTHING: RedrawFlag = RedrawFlag(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum THelpline {
    #[default]
    None = 0,
    Spring = 1,
    Angle = 2,
    HArrow = 3,
    VArrow = 4,
    CArrow = 5,
    Trackball = 6,
    Error = 7,
    ErrorDash = 8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum TOType {
    #[default]
    Default = 0,
    Scene = 1,
    Set = 2,
}

/// Modal keymap items; values are saved in keymap files, append-only.
pub mod modal {
    pub const TFM_MODAL_CANCEL: i32 = 1;
    pub const TFM_MODAL_CONFIRM: i32 = 2;
    pub const TFM_MODAL_TRANSLATE: i32 = 3;
    pub const TFM_MODAL_ROTATE: i32 = 4;
    pub const TFM_MODAL_RESIZE: i32 = 5;
    pub const TFM_MODAL_SNAP_INV_ON: i32 = 6;
    pub const TFM_MODAL_SNAP_INV_OFF: i32 = 7;
    pub const TFM_MODAL_SNAP_TOGGLE: i32 = 8;
    pub const TFM_MODAL_AXIS_X: i32 = 9;
    pub const TFM_MODAL_AXIS_Y: i32 = 10;
    pub const TFM_MODAL_AXIS_Z: i32 = 11;
    pub const TFM_MODAL_PLANE_X: i32 = 12;
    pub const TFM_MODAL_PLANE_Y: i32 = 13;
    pub const TFM_MODAL_PLANE_Z: i32 = 14;
    pub const TFM_MODAL_CONS_OFF: i32 = 15;
    pub const TFM_MODAL_ADD_SNAP: i32 = 16;
    pub const TFM_MODAL_REMOVE_SNAP: i32 = 17;
    // 18, 19: number-input increment (ED_numinput).
    pub const TFM_MODAL_PROPSIZE_UP: i32 = 20;
    pub const TFM_MODAL_PROPSIZE_DOWN: i32 = 21;
    pub const TFM_MODAL_AUTOIK_LEN_INC: i32 = 22;
    pub const TFM_MODAL_AUTOIK_LEN_DEC: i32 = 23;
    pub const TFM_MODAL_NODE_ATTACH_ON: i32 = 24;
    pub const TFM_MODAL_NODE_ATTACH_OFF: i32 = 25;
    pub const TFM_MODAL_PROPSIZE: i32 = 26;
    pub const TFM_MODAL_INSERTOFS_TOGGLE_DIR: i32 = 27;
    pub const TFM_MODAL_AUTOCONSTRAINT: i32 = 28;
    pub const TFM_MODAL_AUTOCONSTRAINTPLANE: i32 = 29;
    pub const TFM_MODAL_PRECISION: i32 = 30;
    pub const TFM_MODAL_VERT_EDGE_SLIDE: i32 = 31;
    pub const TFM_MODAL_TRACKBALL: i32 = 32;
    pub const TFM_MODAL_ROTATE_NORMALS: i32 = 33;
    pub const TFM_MODAL_EDIT_SNAP_SOURCE_ON: i32 = 34;
    pub const TFM_MODAL_EDIT_SNAP_SOURCE_OFF: i32 = 35;
    pub const TFM_MODAL_PASSTHROUGH_NAVIGATE: i32 = 36;
    pub const TFM_MODAL_NODE_FRAME: i32 = 37;
    pub const TFM_MODAL_STRIP_CLAMP: i32 = 38;
    pub const TFM_MODAL_STRIP_OVERLAP_SHUFFLE: i32 = 39;
    pub const TFM_MODAL_STRIP_OVERLAP_RIPPLE: i32 = 40;
    pub const TFM_MODAL_STRIP_OVERLAP_OVERWRITE: i32 = 41;
    pub const TFM_MODAL_STRIP_RIPPLE_INSERT: i32 = 42;
}

bitflags!(TDFlag, u32,
    (TD_SELECTED, 1 << 0), (TD_USEQUAT, 1 << 1), (TD_SINGLE_SCALE, 1 << 3),
    (TD_INDIVIDUAL_SCALE, 1 << 4), (TD_NOCENTER, 1 << 5), (TD_NO_EXT, 1 << 6),
    (TD_SKIP, 1 << 7), (TD_BEZTRIPLE, 1 << 8), (TD_NO_LOC, 1 << 9),
    (TD_NOTIMESNAP, 1 << 10), (TD_INTVALUES, 1 << 11),
    (TD_MIRROR_X, 1 << 12), (TD_MIRROR_Y, 1 << 13), (TD_MIRROR_Z, 1 << 14),
    (TD_MOVEHANDLE1, 1 << 15), (TD_MOVEHANDLE2, 1 << 16),
    (TD_PBONE_LOCAL_MTX_P, 1 << 17), (TD_PBONE_LOCAL_MTX_C, 1 << 18),
    (TD_GREASE_PENCIL_FRAME, 1 << 19));
pub const TD_MIRROR_EDGE_AXIS_SHIFT: u32 = 12;
pub const TD_MIRROR_EDGE_X: TDFlag = TDFlag(1 << 12);
pub const TD_MIRROR_EDGE_Y: TDFlag = TDFlag(1 << 13);
pub const TD_MIRROR_EDGE_Z: TDFlag = TDFlag(1 << 14);

#[derive(Clone, Copy, Debug, Default)]
pub struct TransDataBasic {
    /// Index/id of the source element (mirrored vert, edit bone, ...).
    pub extra: Option<u64>,
    pub loc: Vec3,
    pub iloc: Vec3,
    pub center: Vec3,
    pub val: Option<f32>,
    pub ival: f32,
    pub flag: TDFlag,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TransDataMirror {
    pub basic: TransDataBasic,
    pub loc_src: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct TransDataExtension {
    pub drot: Vec3,
    pub dquat: Vec4,
    pub dscale: Vec3,
    pub rot: Option<Vec3>,
    pub irot: Vec3,
    pub quat: Option<Vec4>,
    pub iquat: Vec4,
    pub rot_angle: Option<f32>,
    pub irot_angle: f32,
    pub rot_axis: Option<Vec3>,
    pub irot_axis: Vec4,
    pub scale: Option<Vec3>,
    pub iscale: Vec3,
    pub obmat: Mat4,
    pub axismtx_gimbal: Mat3,
    pub l_smtx: Mat3,
    pub r_mtx: Mat3,
    pub r_smtx: Mat3,
    pub rot_order: i32,
    pub oloc: Vec3,
    pub orot: Vec3,
    pub oquat: Vec4,
    pub orot_axis: Vec3,
    pub orot_angle: f32,
    pub center_no_override: Vec3,
}
impl Default for TransDataExtension {
    fn default() -> Self {
        Self {
            drot: [0.0; 3],
            dquat: [1.0, 0.0, 0.0, 0.0],
            dscale: [1.0; 3],
            rot: None,
            irot: [0.0; 3],
            quat: None,
            iquat: [1.0, 0.0, 0.0, 0.0],
            rot_angle: None,
            irot_angle: 0.0,
            rot_axis: None,
            irot_axis: [0.0; 4],
            scale: None,
            iscale: [1.0; 3],
            obmat: IDENTITY4,
            axismtx_gimbal: IDENTITY3,
            l_smtx: IDENTITY3,
            r_mtx: IDENTITY3,
            r_smtx: IDENTITY3,
            rot_order: 0,
            oloc: [0.0; 3],
            orot: [0.0; 3],
            oquat: [1.0, 0.0, 0.0, 0.0],
            orot_axis: [0.0; 3],
            orot_angle: 0.0,
            center_no_override: [0.0; 3],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TransData2D {
    pub loc: Vec3,
    pub loc2d: Vec2,
    pub loc2d_is_int: bool,
    pub h1: Option<Vec2>,
    pub h2: Option<Vec2>,
    pub ih1: Vec2,
    pub ih2: Vec2,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TransDataCurveHandleFlags {
    pub ih1: i32,
    pub ih2: i32,
    pub h1: Option<i32>,
    pub h2: Option<i32>,
}

#[derive(Clone, Copy, Debug)]
pub struct TransData {
    pub basic: TransDataBasic,
    pub dist: f32,
    pub rdist: f32,
    pub factor: f32,
    pub mtx: Mat3,
    pub smtx: Mat3,
    pub axismtx: Mat3,
    pub has_constraint: bool,
    pub hdata: Option<TransDataCurveHandleFlags>,
    pub protectflag: i16,
}
impl Default for TransData {
    fn default() -> Self {
        Self {
            basic: TransDataBasic::default(),
            dist: TRANSFORM_DIST_INVALID,
            rdist: 0.0,
            factor: 1.0,
            mtx: IDENTITY3,
            smtx: IDENTITY3,
            axismtx: IDENTITY3,
            has_constraint: false,
            hdata: None,
            protectflag: 0,
        }
    }
}
impl TransData {
    pub fn selected(&self) -> bool {
        self.basic.flag.contains(TDFlag::TD_SELECTED)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TransSnapPoint {
    pub co: Vec3,
}

#[derive(Clone, Debug, Default)]
pub struct TransSnap {
    pub flag: u32,
    pub mode: u32,
    pub source_operation: i32,
    pub target_operation: i32,
    pub face_nearest_steps: i16,
    pub status: TSnap,
    pub source_type: u32,
    pub target_type: u32,
    pub direction: SnapDir,
    pub snap_source: Vec3,
    pub snap_target: Vec3,
    pub snap_normal: Vec3,
    pub points: Vec<TransSnapPoint>,
    pub selected_point: Option<usize>,
    pub last: f64,
    pub has_object_context: bool,
    pub has_seq_context: bool,
}

pub type ConApplyVecFn = fn(&TransInfo, Option<&TransDataContainer>, Option<&TransData>, Vec3) -> Vec3;
pub type ConApplySizeFn = fn(&TransInfo, Option<&TransDataContainer>, Option<&TransData>, &mut Mat3);
pub type ConApplyRotFn = fn(&TransInfo, Option<&TransDataContainer>, Option<&TransData>) -> Vec3;

#[derive(Clone, Copy, Debug)]
pub struct TransCon {
    pub text: &'static str,
    pub pmtx: Mat3,
    pub mode: TConstraint,
    pub has_draw_extra: bool,
    pub apply_vec: Option<ConApplyVecFn>,
    pub apply_size: Option<ConApplySizeFn>,
    pub apply_rot: Option<ConApplyRotFn>,
}
impl Default for TransCon {
    fn default() -> Self {
        Self {
            text: "",
            pmtx: IDENTITY3,
            mode: TConstraint::NONE,
            has_draw_extra: false,
            apply_vec: None,
            apply_size: None,
            apply_rot: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum MouseInputMode {
    #[default]
    None = 0,
    Vector,
    Spring,
    SpringFlip,
    SpringDelta,
    Angle,
    AngleSpring,
    Trackball,
    HorizontalRatio,
    HorizontalAbsolute,
    VerticalRatio,
    VerticalAbsolute,
    CustomRatio,
    CustomRatioFlip,
    Error,
    ErrorDash,
}

#[derive(Clone, Copy, Debug)]
pub struct MouseInput {
    pub mode: MouseInputMode,
    pub has_post: bool,
    pub imval: [f64; 2],
    pub center: [f64; 2],
    pub factor: f32,
    pub precision_factor: f32,
    pub precision: bool,
    pub angle: f64,
    pub angle_mval_prev: [f64; 2],
    pub custom_points: [i32; 4],
    pub use_custom_points: bool,
    pub use_virtual_mval: bool,
    pub virtual_prev: [f64; 2],
    pub virtual_accum: [f64; 2],
}
impl Default for MouseInput {
    fn default() -> Self {
        Self {
            mode: MouseInputMode::None,
            has_post: false,
            imval: [0.0; 2],
            center: [0.0; 2],
            factor: 1.0,
            precision_factor: 0.1,
            precision: false,
            angle: 0.0,
            angle_mval_prev: [0.0; 2],
            custom_points: [0; 4],
            use_custom_points: false,
            use_virtual_mval: false,
            virtual_prev: [0.0; 2],
            virtual_accum: [0.0; 2],
        }
    }
}

/// Opaque custom payload: owned bytes stand in for `void *data`.
#[derive(Clone, Debug, Default)]
pub struct TransCustomData {
    pub data: Option<Vec<u8>>,
    pub has_free_cb: bool,
    pub use_free: bool,
}
impl TransCustomData {
    pub fn free(&mut self) {
        self.data = None;
        self.use_free = false;
    }
    pub fn is_set(&self) -> bool {
        self.data.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct TransCustomDataContainer {
    /// Mode / first-element custom data (union upstream).
    pub mode: TransCustomData,
    pub type_data: TransCustomData,
}

#[derive(Clone, Debug, Default)]
pub struct TransDataContainer {
    pub data: Vec<TransData>,
    pub data_ext: Vec<TransDataExtension>,
    pub data_2d: Vec<TransData2D>,
    pub data_mirror: Vec<TransDataMirror>,
    pub data_gpf_len: usize,
    pub obedit: Option<u64>,
    pub mat: Mat4,
    pub imat: Mat4,
    pub mat3: Mat3,
    pub imat3: Mat3,
    pub mat3_unit: Mat3,
    pub poseobj: Option<u64>,
    pub center_local: Vec3,
    pub is_active: bool,
    pub use_local_mat: bool,
    pub has_mirror_clipping: bool,
    pub use_mirror_axis: [bool; 3],
    pub custom: TransCustomDataContainer,
    pub sorted_index_map: Option<Vec<usize>>,
}
impl TransDataContainer {
    pub fn new() -> Self {
        Self { mat: IDENTITY4, imat: IDENTITY4, mat3: IDENTITY3, imat3: IDENTITY3, mat3_unit: IDENTITY3, ..Default::default() }
    }
    pub fn data_len(&self) -> usize {
        self.data.len()
    }
    pub fn use_mirror_axis_any(&self) -> bool {
        self.use_mirror_axis.iter().any(|a| *a)
    }
    /// Iterate indices in sorted order when a map exists; stop early when
    /// the callback returns false (upstream `foreach_index`).
    pub fn foreach_index<F: FnMut(usize) -> bool>(&self, mut f: F) -> bool {
        match &self.sorted_index_map {
            Some(map) => {
                for &i in map.iter().take(self.data.len()) {
                    if !f(i) {
                        return false;
                    }
                }
                true
            }
            None => {
                for i in 0..self.data.len() {
                    if !f(i) {
                        return false;
                    }
                }
                true
            }
        }
    }
    pub fn foreach_index_selected<F: FnMut(usize)>(&self, mut f: F) {
        self.foreach_index(|i| {
            if self.data[i].selected() {
                f(i);
            }
            true
        });
    }
    pub fn selected_count(&self) -> usize {
        self.data.iter().filter(|d| d.selected()).count()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OrientSlot {
    pub orient_type: i16,
    pub matrix: Mat3,
}

#[derive(Clone, Debug, Default)]
pub struct NumInput {
    pub idx_max: i32,
    pub val: [f32; 3],
    pub val_inc: [f32; 3],
    pub val_flag: [u32; 3],
    pub flag: u32,
    pub unit_sys: i32,
    pub unit_type: [i32; 3],
    pub unit_use_radians: bool,
}
impl NumInput {
    pub fn has_input(&self) -> bool {
        self.flag != 0
    }
}

/// Callback table for a transform mode (`TransModeInfo`).
#[derive(Clone, Copy, Debug)]
pub struct TransModeInfo {
    pub flags: TFlag,
    pub has_init: bool,
    pub has_transform: bool,
    pub has_handle_event: bool,
    pub has_snap_distance: bool,
    pub has_snap_apply: bool,
    pub has_draw: bool,
}

/// Callback table for a data converter (`TransConvertTypeInfo`).
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub has_create: bool,
    pub has_flush: bool,
    pub has_recalc: bool,
    pub has_special_aftertrans: bool,
    pub has_free: bool,
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub data_container: Vec<TransDataContainer>,
    pub data_type: Option<TransConvertTypeInfo>,
    pub mode: i32,
    pub mode_info: Option<TransModeInfo>,
    pub options: TContext,
    pub flag: TFlag,
    pub modifiers: TModifier,
    pub state: TState,
    pub redraw: RedrawFlag,
    pub helpline: THelpline,
    pub con: TransCon,
    pub tsnap: TransSnap,
    pub num: NumInput,
    pub mouse: MouseInput,
    pub prop_size: f32,
    pub proptext: String,
    pub aspect: Vec3,
    pub center_global: Vec3,
    pub center2d: Vec2,
    pub idx_max: i16,
    pub increment: Vec3,
    pub increment_precision: f32,
    pub snap_spatial: Vec3,
    pub snap_spatial_precision: f32,
    pub frame_side: u8,
    pub viewmat: Mat4,
    pub viewinv: Mat4,
    pub persmat: Mat4,
    pub persinv: Mat4,
    pub persp: i16,
    pub around: i16,
    pub spacetype: u8,
    pub obedit_type: i16,
    pub vec: Vec3,
    pub mat: Mat3,
    pub spacemtx: Mat3,
    pub spacemtx_inv: Mat3,
    pub spacename: String,
    pub launch_event: i16,
    pub is_launch_event_drag: bool,
    pub is_orient_default_overwrite: bool,
    pub orient: [OrientSlot; 3],
    pub orient_curr: TOType,
    pub orient_type_mask: i32,
    pub prop_mode: i16,
    pub values: Vec4,
    pub values_modal_offset: Vec4,
    pub values_final: Vec4,
    pub values_inside_constraints: Vec4,
    pub orient_axis: i32,
    pub orient_axis_ortho: i32,
    pub remove_on_cancel: bool,
    pub mval: Vec2,
    pub zfac: f32,
    pub custom: TransCustomDataContainer,
    pub undo_name: Option<&'static str>,
}
impl Default for TransInfo {
    fn default() -> Self {
        Self {
            data_container: Vec::new(),
            data_type: None,
            mode: 0,
            mode_info: None,
            options: TContext::NONE,
            flag: TFlag::NONE,
            modifiers: TModifier::NONE,
            state: TState::Starting,
            redraw: TREDRAW_NOTHING,
            helpline: THelpline::None,
            con: TransCon::default(),
            tsnap: TransSnap::default(),
            num: NumInput::default(),
            mouse: MouseInput::default(),
            prop_size: 1.0,
            proptext: String::new(),
            aspect: [1.0; 3],
            center_global: [0.0; 3],
            center2d: [0.0; 2],
            idx_max: 0,
            increment: [0.1; 3],
            increment_precision: 0.1,
            snap_spatial: [0.0; 3],
            snap_spatial_precision: 0.1,
            frame_side: 0,
            viewmat: IDENTITY4,
            viewinv: IDENTITY4,
            persmat: IDENTITY4,
            persinv: IDENTITY4,
            persp: 0,
            around: 0,
            spacetype: 0,
            obedit_type: 0,
            vec: [0.0; 3],
            mat: IDENTITY3,
            spacemtx: IDENTITY3,
            spacemtx_inv: IDENTITY3,
            spacename: String::new(),
            launch_event: 0,
            is_launch_event_drag: false,
            is_orient_default_overwrite: false,
            orient: [OrientSlot { orient_type: 0, matrix: IDENTITY3 }; 3],
            orient_curr: TOType::Default,
            orient_type_mask: 0,
            prop_mode: 0,
            values: [0.0; 4],
            values_modal_offset: [0.0; 4],
            values_final: [0.0; 4],
            values_inside_constraints: [0.0; 4],
            orient_axis: 0,
            orient_axis_ortho: 0,
            remove_on_cancel: false,
            mval: [0.0; 2],
            zfac: 1.0,
            custom: TransCustomDataContainer::default(),
            undo_name: None,
        }
    }
}
impl TransInfo {
    pub fn data_len_all(&self) -> usize {
        self.data_container.iter().map(|c| c.data_len()).sum()
    }
    pub fn prop_edit_enabled(&self) -> bool {
        self.flag.intersects(T_PROP_EDIT_ALL)
    }
    pub fn clamp_prop_size(&mut self) {
        self.prop_size = self.prop_size.clamp(T_PROP_SIZE_MIN, T_PROP_SIZE_MAX);
    }
    pub fn update_orient_type_mask(&mut self) {
        self.orient_type_mask = self.orient.iter().fold(0, |acc, slot| acc | (1 << slot.orient_type.max(0)));
    }
}

/// Aspect helpers from the public API declarations.
pub fn apply_aspect_ratio(aspect: Vec3, vec: &mut Vec2) {
    vec[0] *= aspect[0];
    vec[1] *= aspect[1];
}
pub fn remove_aspect_ratio(aspect: Vec3, vec: &mut Vec2) {
    if aspect[0] != 0.0 {
        vec[0] /= aspect[0];
    }
    if aspect[1] != 0.0 {
        vec[1] /= aspect[1];
    }
}
pub fn transform_final_value_get(t: &TransInfo, value_num: usize) -> f32 {
    t.values_final.get(value_num).copied().unwrap_or(0.0)
}
pub fn check_use_axis_matrix(t: &TransInfo) -> bool {
    t.options.intersects(TContext::CTX_OBJECT | TContext::CTX_POSE_BONE)
        || t.flag.contains(TFlag::T_EDIT)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_values_match_upstream() {
        assert_eq!(TFlag::T_NO_GIZMO.0, 1 << 24);
        assert_eq!(TContext::CTX_SEQUENCER_IMAGE.0, 1 << 10);
        assert_eq!(TDFlag::TD_SKIP.0, 1 << 7);
        assert_eq!(modal::TFM_MODAL_STRIP_RIPPLE_INSERT, 42);
        assert!(T_PROP_EDIT_ALL.contains(TFlag::T_PROP_CONNECTED));
    }
    #[test]
    fn container_foreach_sorted_and_selected() {
        let mut tc = TransDataContainer::new();
        tc.data = vec![TransData::default(); 3];
        tc.data[2].basic.flag = TDFlag::TD_SELECTED;
        tc.sorted_index_map = Some(vec![2, 1, 0]);
        let mut order = Vec::new();
        tc.foreach_index(|i| {
            order.push(i);
            true
        });
        assert_eq!(order, vec![2, 1, 0]);
        assert_eq!(tc.selected_count(), 1);
    }
    #[test]
    fn aspect_round_trip_and_prop_clamp() {
        let mut v = [2.0, 3.0];
        apply_aspect_ratio([2.0, 0.5, 1.0], &mut v);
        assert_eq!(v, [4.0, 1.5]);
        remove_aspect_ratio([2.0, 0.5, 1.0], &mut v);
        assert_eq!(v, [2.0, 3.0]);
        let mut t = TransInfo { prop_size: 1e20, ..Default::default() };
        t.clamp_prop_size();
        assert_eq!(t.prop_size, T_PROP_SIZE_MAX);
    }
}
