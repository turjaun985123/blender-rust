// Rust port of `source/blender/makesdna/DNA_brush_enums.h` (Blender makesdna DNA definitions).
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_brush_enums.h";
pub const ORIGINAL_LINES: usize = 642;
pub const STATUS: &str = "written";


pub const BRUSH_OVERLAY_OVERRIDE_MASK: i32 = 56;
pub const MAX_BRUSH_PIXEL_RADIUS: i32 = 500;
pub const MAX_BRUSH_PIXEL_DIAMETER: i32 = 1000;

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGPDbrush_Flag(pub i32);
impl eGPDbrush_Flag {
    pub const GP_BRUSH_USE_PRESSURE: Self = Self(1);
    pub const GP_BRUSH_USE_STRENGTH_PRESSURE: Self = Self(2);
    pub const GP_BRUSH_USE_JITTER_PRESSURE: Self = Self(4);
    pub const GP_BRUSH_FILL_FIT_DISABLE: Self = Self(8);
    pub const GP_BRUSH_FILL_SHOW_EXTENDLINES: Self = Self(16);
    pub const GP_BRUSH_FILL_HIDE: Self = Self(64);
    pub const GP_BRUSH_FILL_SHOW_HELPLINES: Self = Self(128);
    pub const GP_BRUSH_STABILIZE_MOUSE: Self = Self(256);
    pub const GP_BRUSH_STABILIZE_MOUSE_TEMP: Self = Self(512);
    pub const GP_BRUSH_UNUSED_1: Self = Self(1024);
    pub const GP_BRUSH_GROUP_SETTINGS: Self = Self(2048);
    pub const GP_BRUSH_GROUP_RANDOM: Self = Self(4096);
    pub const GP_BRUSH_MATERIAL_PINNED: Self = Self(8192);
    pub const GP_BRUSH_DISSABLE_LASSO: Self = Self(16384);
    pub const GP_BRUSH_OCCLUDE_ERASER: Self = Self(32768);
    pub const GP_BRUSH_TRIM_STROKE: Self = Self(65536);
    pub const GP_BRUSH_OUTLINE_STROKE: Self = Self(131072);
    pub const GP_BRUSH_FILL_STROKE_COLLIDE: Self = Self(262144);
    pub const GP_BRUSH_ERASER_KEEP_CAPS: Self = Self(524288);
    pub const GP_BRUSH_ACTIVE_LAYER_ONLY: Self = Self(1048576);
    pub const GP_BRUSH_FILL_AUTO_REMOVE_FILL_GUIDES: Self = Self(2097152);
    pub const GP_BRUSH_FILL_INTERNAL_GAPS: Self = Self(4194304);
    pub const GP_BRUSH_USE_CYCLIC_STROKE: Self = Self(8388608);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDbrush_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDbrush_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDbrush_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGPDbrush_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGPDbrush_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGPDbrush_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGPDbrush_Flag2(pub i32);
impl eGPDbrush_Flag2 {
    pub const GP_BRUSH_UNUSED_2: Self = Self(1);
    pub const GP_BRUSH_UNUSED_3: Self = Self(2);
    pub const GP_BRUSH_UNUSED_4: Self = Self(4);
    pub const GP_BRUSH_USE_PRESS_AT_STROKE: Self = Self(8);
    pub const GP_BRUSH_USE_STRENGTH_AT_STROKE: Self = Self(16);
    pub const GP_BRUSH_USE_UV_AT_STROKE: Self = Self(32);
    pub const GP_BRUSH_UNUSED_5: Self = Self(64);
    pub const GP_BRUSH_UNUSED_6: Self = Self(128);
    pub const GP_BRUSH_UNUSED_7: Self = Self(256);
    pub const GP_BRUSH_USE_PRESSURE_RAND_PRESS: Self = Self(512);
    pub const GP_BRUSH_USE_STRENGTH_RAND_PRESS: Self = Self(1024);
    pub const GP_BRUSH_USE_UV_RAND_PRESS: Self = Self(2048);
    pub const GP_BRUSH_USE_STROKE: Self = Self(4096);
    pub const GP_BRUSH_USE_FILL: Self = Self(8192);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDbrush_Flag2 { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDbrush_Flag2 { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDbrush_Flag2 { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGPDbrush_Flag2 { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGPDbrush_Flag2 { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGPDbrush_Flag2 { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGP_FillDrawModes {
    GP_FILL_DMODE_BOTH = 0,
    GP_FILL_DMODE_STROKE = 1,
    GP_FILL_DMODE_CONTROL = 2,
}
impl Default for eGP_FillDrawModes { fn default() -> Self { Self::GP_FILL_DMODE_BOTH } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGP_FillExtendModes {
    GP_FILL_EMODE_EXTEND = 0,
    GP_FILL_EMODE_RADIUS = 1,
}
impl Default for eGP_FillExtendModes { fn default() -> Self { Self::GP_FILL_EMODE_EXTEND } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eGP_FillLayerModes {
    GP_FILL_GPLMODE_VISIBLE = 0,
    GP_FILL_GPLMODE_ACTIVE = 1,
    GP_FILL_GPLMODE_ALL_ABOVE = 2,
    GP_FILL_GPLMODE_ALL_BELOW = 3,
    GP_FILL_GPLMODE_ABOVE = 4,
    GP_FILL_GPLMODE_BELOW = 5,
}
impl Default for eGP_FillLayerModes { fn default() -> Self { Self::GP_FILL_GPLMODE_VISIBLE } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGP_FillSolver {
    GP_FILL_SOLVER_DELAUNAY = 0,
    GP_FILL_SOLVER_PIXEL = 1,
}
impl Default for eGP_FillSolver { fn default() -> Self { Self::GP_FILL_SOLVER_DELAUNAY } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGP_BrushEraserMode {
    GP_BRUSH_ERASER_SOFT = 0,
    GP_BRUSH_ERASER_HARD = 1,
    GP_BRUSH_ERASER_STROKE = 2,
}
impl Default for eGP_BrushEraserMode { fn default() -> Self { Self::GP_BRUSH_ERASER_SOFT } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eGP_BrushMode {
    GP_BRUSH_MODE_ACTIVE = 0,
    GP_BRUSH_MODE_MATERIAL = 1,
    GP_BRUSH_MODE_VERTEXCOLOR = 2,
}
impl Default for eGP_BrushMode { fn default() -> Self { Self::GP_BRUSH_MODE_ACTIVE } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushCurvePreset {
    BRUSH_CURVE_CUSTOM = 0,
    BRUSH_CURVE_SMOOTH = 1,
    BRUSH_CURVE_SPHERE = 2,
    BRUSH_CURVE_ROOT = 3,
    BRUSH_CURVE_SHARP = 4,
    BRUSH_CURVE_LIN = 5,
    BRUSH_CURVE_POW4 = 6,
    BRUSH_CURVE_INVSQUARE = 7,
    BRUSH_CURVE_CONSTANT = 8,
    BRUSH_CURVE_SMOOTHER = 9,
}
impl Default for eBrushCurvePreset { fn default() -> Self { Self::BRUSH_CURVE_CUSTOM } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushDeformTarget {
    BRUSH_DEFORM_TARGET_GEOMETRY = 0,
    BRUSH_DEFORM_TARGET_CLOTH_SIM = 1,
}
impl Default for eBrushDeformTarget { fn default() -> Self { Self::BRUSH_DEFORM_TARGET_GEOMETRY } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushElasticDeformType {
    BRUSH_ELASTIC_DEFORM_GRAB = 0,
    BRUSH_ELASTIC_DEFORM_GRAB_BISCALE = 1,
    BRUSH_ELASTIC_DEFORM_GRAB_TRISCALE = 2,
    BRUSH_ELASTIC_DEFORM_SCALE = 3,
    BRUSH_ELASTIC_DEFORM_TWIST = 4,
}
impl Default for eBrushElasticDeformType { fn default() -> Self { Self::BRUSH_ELASTIC_DEFORM_GRAB } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushClothDeformType {
    BRUSH_CLOTH_DEFORM_DRAG = 0,
    BRUSH_CLOTH_DEFORM_PUSH = 1,
    BRUSH_CLOTH_DEFORM_GRAB = 2,
    BRUSH_CLOTH_DEFORM_PINCH_POINT = 3,
    BRUSH_CLOTH_DEFORM_PINCH_PERPENDICULAR = 4,
    BRUSH_CLOTH_DEFORM_INFLATE = 5,
    BRUSH_CLOTH_DEFORM_EXPAND = 6,
    BRUSH_CLOTH_DEFORM_SNAKE_HOOK = 7,
}
impl Default for eBrushClothDeformType { fn default() -> Self { Self::BRUSH_CLOTH_DEFORM_DRAG } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSmoothDeformType {
    BRUSH_SMOOTH_DEFORM_LAPLACIAN = 0,
    BRUSH_SMOOTH_DEFORM_SURFACE = 1,
}
impl Default for eBrushSmoothDeformType { fn default() -> Self { Self::BRUSH_SMOOTH_DEFORM_LAPLACIAN } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushClothForceFalloffType {
    BRUSH_CLOTH_FORCE_FALLOFF_RADIAL = 0,
    BRUSH_CLOTH_FORCE_FALLOFF_PLANE = 1,
}
impl Default for eBrushClothForceFalloffType { fn default() -> Self { Self::BRUSH_CLOTH_FORCE_FALLOFF_RADIAL } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushClothSimulationAreaType {
    BRUSH_CLOTH_SIMULATION_AREA_LOCAL = 0,
    BRUSH_CLOTH_SIMULATION_AREA_GLOBAL = 1,
    BRUSH_CLOTH_SIMULATION_AREA_DYNAMIC = 2,
}
impl Default for eBrushClothSimulationAreaType { fn default() -> Self { Self::BRUSH_CLOTH_SIMULATION_AREA_LOCAL } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushPoseDeformType {
    BRUSH_POSE_DEFORM_ROTATE_TWIST = 0,
    BRUSH_POSE_DEFORM_SCALE_TRANSLATE = 1,
    BRUSH_POSE_DEFORM_SQUASH_STRETCH = 2,
}
impl Default for eBrushPoseDeformType { fn default() -> Self { Self::BRUSH_POSE_DEFORM_ROTATE_TWIST } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushPoseOriginType {
    BRUSH_POSE_ORIGIN_TOPOLOGY = 0,
    BRUSH_POSE_ORIGIN_FACE_SETS = 1,
    BRUSH_POSE_ORIGIN_FACE_SETS_FK = 2,
}
impl Default for eBrushPoseOriginType { fn default() -> Self { Self::BRUSH_POSE_ORIGIN_TOPOLOGY } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSmearDeformType {
    BRUSH_SMEAR_DEFORM_DRAG = 0,
    BRUSH_SMEAR_DEFORM_PINCH = 1,
    BRUSH_SMEAR_DEFORM_EXPAND = 2,
}
impl Default for eBrushSmearDeformType { fn default() -> Self { Self::BRUSH_SMEAR_DEFORM_DRAG } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSlideDeformType {
    BRUSH_SLIDE_DEFORM_DRAG = 0,
    BRUSH_SLIDE_DEFORM_PINCH = 1,
    BRUSH_SLIDE_DEFORM_EXPAND = 2,
}
impl Default for eBrushSlideDeformType { fn default() -> Self { Self::BRUSH_SLIDE_DEFORM_DRAG } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushBoundaryDeformType {
    BRUSH_BOUNDARY_DEFORM_BEND = 0,
    BRUSH_BOUNDARY_DEFORM_EXPAND = 1,
    BRUSH_BOUNDARY_DEFORM_INFLATE = 2,
    BRUSH_BOUNDARY_DEFORM_GRAB = 3,
    BRUSH_BOUNDARY_DEFORM_TWIST = 4,
    BRUSH_BOUNDARY_DEFORM_SMOOTH = 5,
}
impl Default for eBrushBoundaryDeformType { fn default() -> Self { Self::BRUSH_BOUNDARY_DEFORM_BEND } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushBoundaryFalloffType {
    BRUSH_BOUNDARY_FALLOFF_CONSTANT = 0,
    BRUSH_BOUNDARY_FALLOFF_RADIUS = 1,
    BRUSH_BOUNDARY_FALLOFF_LOOP = 2,
    BRUSH_BOUNDARY_FALLOFF_LOOP_INVERT = 3,
}
impl Default for eBrushBoundaryFalloffType { fn default() -> Self { Self::BRUSH_BOUNDARY_FALLOFF_CONSTANT } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSnakeHookDeformType {
    BRUSH_SNAKE_HOOK_DEFORM_FALLOFF = 0,
    BRUSH_SNAKE_HOOK_DEFORM_ELASTIC = 1,
}
impl Default for eBrushSnakeHookDeformType { fn default() -> Self { Self::BRUSH_SNAKE_HOOK_DEFORM_FALLOFF } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushPlaneInversionMode {
    BRUSH_PLANE_INVERT_DISPLACEMENT = 0,
    BRUSH_PLANE_SWAP_HEIGHT_AND_DEPTH = 1,
}
impl Default for eBrushPlaneInversionMode { fn default() -> Self { Self::BRUSH_PLANE_INVERT_DISPLACEMENT } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushProjectRayDirection {
    BRUSH_PROJECT_RAY_DIRECTION_VIEW_NORMAL = 0,
    BRUSH_PROJECT_RAY_DIRECTION_PLANE_NORMAL = 1,
}
impl Default for eBrushProjectRayDirection { fn default() -> Self { Self::BRUSH_PROJECT_RAY_DIRECTION_VIEW_NORMAL } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGp_Vertex_Mode {
    GPPAINT_MODE_STROKE = 0,
    GPPAINT_MODE_FILL = 1,
    GPPAINT_MODE_BOTH = 2,
}
impl Default for eGp_Vertex_Mode { fn default() -> Self { Self::GPPAINT_MODE_STROKE } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGP_Sculpt_Flag(pub i32);
impl eGP_Sculpt_Flag {
    pub const GP_SCULPT_FLAG_INVERT: Self = Self(1);
    pub const GP_SCULPT_FLAG_TMP_INVERT: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGP_Sculpt_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGP_Sculpt_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGP_Sculpt_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGP_Sculpt_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGP_Sculpt_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGP_Sculpt_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGP_Sculpt_Mode_Flag(pub i32);
impl eGP_Sculpt_Mode_Flag {
    pub const GP_SCULPT_FLAGMODE_APPLY_POSITION: Self = Self(1);
    pub const GP_SCULPT_FLAGMODE_APPLY_STRENGTH: Self = Self(2);
    pub const GP_SCULPT_FLAGMODE_APPLY_THICKNESS: Self = Self(4);
    pub const GP_SCULPT_FLAGMODE_APPLY_UV: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGP_Sculpt_Mode_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGP_Sculpt_Mode_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGP_Sculpt_Mode_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGP_Sculpt_Mode_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGP_Sculpt_Mode_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGP_Sculpt_Mode_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eAutomasking_flag(pub i32);
impl eAutomasking_flag {
    pub const BRUSH_AUTOMASKING_TOPOLOGY: Self = Self(1);
    pub const BRUSH_AUTOMASKING_FACE_SETS: Self = Self(2);
    pub const BRUSH_AUTOMASKING_BOUNDARY_EDGES: Self = Self(4);
    pub const BRUSH_AUTOMASKING_BOUNDARY_FACE_SETS: Self = Self(8);
    pub const BRUSH_AUTOMASKING_CAVITY_NORMAL: Self = Self(16);
    pub const BRUSH_AUTOMASKING_CAVITY_INVERTED: Self = Self(32);
    pub const BRUSH_AUTOMASKING_CAVITY_ALL: Self = Self(48);
    pub const BRUSH_AUTOMASKING_CAVITY_USE_CURVE: Self = Self(64);
    pub const BRUSH_AUTOMASKING_BRUSH_NORMAL: Self = Self(256);
    pub const BRUSH_AUTOMASKING_VIEW_NORMAL: Self = Self(512);
    pub const BRUSH_AUTOMASKING_VIEW_OCCLUSION: Self = Self(1024);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eAutomasking_flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eAutomasking_flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eAutomasking_flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eAutomasking_flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eAutomasking_flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eAutomasking_flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePaintBrush_flag(pub i32);
impl ePaintBrush_flag {
    pub const BRUSH_PAINT_UNUSED_1: Self = Self(1);
    pub const BRUSH_PAINT_UNUSED_2: Self = Self(2);
    pub const BRUSH_PAINT_FLOW_PRESSURE: Self = Self(4);
    pub const BRUSH_PAINT_UNUSED_3: Self = Self(8);
    pub const BRUSH_PAINT_WET_MIX_PRESSURE: Self = Self(16);
    pub const BRUSH_PAINT_UNUSED_4: Self = Self(32);
    pub const BRUSH_PAINT_WET_PERSISTENCE_PRESSURE: Self = Self(64);
    pub const BRUSH_PAINT_UNUSED_5: Self = Self(128);
    pub const BRUSH_PAINT_DENSITY_PRESSURE: Self = Self(256);
    pub const BRUSH_PAINT_UNUSED_6: Self = Self(512);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePaintBrush_flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePaintBrush_flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePaintBrush_flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePaintBrush_flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePaintBrush_flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePaintBrush_flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGradientSourceStroke {
    BRUSH_GRADIENT_PRESSURE = 0,
    BRUSH_GRADIENT_SPACING_REPEAT = 1,
    BRUSH_GRADIENT_SPACING_CLAMP = 2,
}
impl Default for eBrushGradientSourceStroke { fn default() -> Self { Self::BRUSH_GRADIENT_PRESSURE } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGradientSourceFill {
    BRUSH_GRADIENT_LINEAR = 0,
    BRUSH_GRADIENT_RADIAL = 1,
}
impl Default for eBrushGradientSourceFill { fn default() -> Self { Self::BRUSH_GRADIENT_LINEAR } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushStrokeType {
    BRUSH_STROKE_DOTS = 0,
    BRUSH_STROKE_AIRBRUSH = 1,
    BRUSH_STROKE_ANCHORED = 2,
    BRUSH_STROKE_SPACE = 3,
    BRUSH_STROKE_DRAG_DOT = 4,
    BRUSH_STROKE_LINE = 5,
    BRUSH_STROKE_CURVE = 6,
}
impl Default for eBrushStrokeType { fn default() -> Self { Self::BRUSH_STROKE_DOTS } }

/// Flag set (originally an enum with bitwise operators); stored as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushFlags(pub u32);
impl eBrushFlags {
    pub const BRUSH_HARDNESS_PRESSURE: Self = Self(1);
    pub const BRUSH_INVERT_TO_SCRAPE_FILL: Self = Self(2);
    pub const BRUSH_ALPHA_PRESSURE: Self = Self(4);
    pub const BRUSH_SIZE_PRESSURE: Self = Self(8);
    pub const BRUSH_JITTER_PRESSURE: Self = Self(16);
    pub const BRUSH_SPACING_PRESSURE: Self = Self(32);
    pub const BRUSH_ORIGINAL_PLANE: Self = Self(64);
    pub const BRUSH_GRAB_ACTIVE_VERTEX: Self = Self(128);
    pub const BRUSH_UNUSED_2: Self = Self(256);
    pub const BRUSH_DIR_IN: Self = Self(512);
    pub const BRUSH_UNUSED_3: Self = Self(1024);
    pub const BRUSH_SMOOTH_STROKE: Self = Self(2048);
    pub const BRUSH_PERSISTENT: Self = Self(4096);
    pub const BRUSH_ACCUMULATE: Self = Self(8192);
    pub const BRUSH_LOCK_ALPHA: Self = Self(16384);
    pub const BRUSH_ORIGINAL_NORMAL: Self = Self(32768);
    pub const BRUSH_OFFSET_PRESSURE: Self = Self(65536);
    pub const BRUSH_SCENE_SPACING: Self = Self(131072);
    pub const BRUSH_SPACE_ATTEN: Self = Self(262144);
    pub const BRUSH_ADAPTIVE_SPACE: Self = Self(524288);
    pub const BRUSH_LOCK_SIZE: Self = Self(1048576);
    pub const BRUSH_USE_GRADIENT: Self = Self(2097152);
    pub const BRUSH_EDGE_TO_EDGE: Self = Self(4194304);
    pub const BRUSH_UNUSED_4: Self = Self(8388608);
    pub const BRUSH_SMOOTH_PRESSURE: Self = Self(16777216);
    pub const BRUSH_UNUSED_7: Self = Self(33554432);
    pub const BRUSH_PLANE_TRIM: Self = Self(67108864);
    pub const BRUSH_FRONTFACE: Self = Self(134217728);
    pub const BRUSH_UNUSED_8: Self = Self(268435456);
    pub const BRUSH_UNUSED_5: Self = Self(536870912);
    pub const BRUSH_ABSOLUTE_JITTER: Self = Self(1073741824);
    pub const BRUSH_UNUSED_6: Self = Self(2147483648);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushSamplingFlags(pub i32);
impl eBrushSamplingFlags {
    pub const BRUSH_PAINT_ANTIALIASING: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushSamplingFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushSamplingFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushSamplingFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushSamplingFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushSamplingFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushSamplingFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushFlags2(pub i32);
impl eBrushFlags2 {
    pub const BRUSH_MULTIPLANE_SCRAPE_DYNAMIC: Self = Self(1);
    pub const BRUSH_MULTIPLANE_SCRAPE_PLANES_PREVIEW: Self = Self(2);
    pub const BRUSH_POSE_IK_ANCHORED: Self = Self(4);
    pub const BRUSH_USE_CONNECTED_ONLY: Self = Self(8);
    pub const BRUSH_CLOTH_PIN_SIMULATION_BOUNDARY: Self = Self(16);
    pub const BRUSH_POSE_USE_LOCK_ROTATION: Self = Self(32);
    pub const BRUSH_CLOTH_USE_COLLISION: Self = Self(64);
    pub const BRUSH_AREA_RADIUS_PRESSURE: Self = Self(128);
    pub const BRUSH_GRAB_SILHOUETTE: Self = Self(256);
    pub const BRUSH_USE_COLOR_AS_DISPLACEMENT: Self = Self(512);
    pub const BRUSH_JITTER_COLOR: Self = Self(1024);
    pub const BRUSH_PROJECT_USE_BIDIRECTIONAL: Self = Self(2048);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushFlags2 { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushFlags2 { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushFlags2 { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushFlags2 { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushFlags2 { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushFlags2 { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushUnifiedPaintFlags(pub i32);
impl eBrushUnifiedPaintFlags {
    pub const BRUSH_USE_UNIFIED_PAINT_SIZE: Self = Self(1);
    pub const BRUSH_USE_UNIFIED_PAINT_ALPHA: Self = Self(2);
    pub const BRUSH_USE_UNIFIED_PAINT_WEIGHT: Self = Self(4);
    pub const BRUSH_USE_UNIFIED_PAINT_COLOR: Self = Self(8);
    pub const BRUSH_USE_UNIFIED_PAINT_INPUT_SAMPLES: Self = Self(16);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushUnifiedPaintFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushUnifiedPaintFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushUnifiedPaintFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushUnifiedPaintFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushUnifiedPaintFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushUnifiedPaintFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushTipFlags(pub i8);
impl eBrushTipFlags {
    pub const BRUSH_TIP_RAKE: Self = Self(1);
    pub const BRUSH_TIP_RANDOM_ANGLE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushTipFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushTipFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushTipFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushTipFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushTipFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushTipFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct BrushMaskPressureFlags(pub i32);
impl BrushMaskPressureFlags {
    pub const BRUSH_MASK_PRESSURE_RAMP: Self = Self(2);
    pub const BRUSH_MASK_PRESSURE_CUTOFF: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for BrushMaskPressureFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BrushMaskPressureFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BrushMaskPressureFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for BrushMaskPressureFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BrushMaskPressureFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for BrushMaskPressureFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eOverlayFlags(pub i32);
impl eOverlayFlags {
    pub const BRUSH_OVERLAY_CURSOR: Self = Self(1);
    pub const BRUSH_OVERLAY_PRIMARY: Self = Self(2);
    pub const BRUSH_OVERLAY_SECONDARY: Self = Self(4);
    pub const BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE: Self = Self(8);
    pub const BRUSH_OVERLAY_PRIMARY_OVERRIDE_ON_STROKE: Self = Self(16);
    pub const BRUSH_OVERLAY_SECONDARY_OVERRIDE_ON_STROKE: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eOverlayFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eOverlayFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eOverlayFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eOverlayFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eOverlayFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eOverlayFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushSculptType {
    SCULPT_BRUSH_TYPE_DRAW = 1,
    SCULPT_BRUSH_TYPE_SMOOTH = 2,
    SCULPT_BRUSH_TYPE_PINCH = 3,
    SCULPT_BRUSH_TYPE_INFLATE = 4,
    SCULPT_BRUSH_TYPE_GRAB = 5,
    SCULPT_BRUSH_TYPE_LAYER = 6,
    SCULPT_BRUSH_TYPE_FLATTEN = 7,
    SCULPT_BRUSH_TYPE_CLAY = 8,
    SCULPT_BRUSH_TYPE_FILL = 9,
    SCULPT_BRUSH_TYPE_SCRAPE = 10,
    SCULPT_BRUSH_TYPE_NUDGE = 11,
    SCULPT_BRUSH_TYPE_THUMB = 12,
    SCULPT_BRUSH_TYPE_SNAKE_HOOK = 13,
    SCULPT_BRUSH_TYPE_ROTATE = 14,
    SCULPT_BRUSH_TYPE_SIMPLIFY = 15,
    SCULPT_BRUSH_TYPE_CREASE = 16,
    SCULPT_BRUSH_TYPE_BLOB = 17,
    SCULPT_BRUSH_TYPE_CLAY_STRIPS = 18,
    SCULPT_BRUSH_TYPE_MASK = 19,
    SCULPT_BRUSH_TYPE_DRAW_SHARP = 20,
    SCULPT_BRUSH_TYPE_ELASTIC_DEFORM = 21,
    SCULPT_BRUSH_TYPE_POSE = 22,
    SCULPT_BRUSH_TYPE_MULTIPLANE_SCRAPE = 23,
    SCULPT_BRUSH_TYPE_SLIDE_RELAX = 24,
    SCULPT_BRUSH_TYPE_CLAY_THUMB = 25,
    SCULPT_BRUSH_TYPE_CLOTH = 26,
    SCULPT_BRUSH_TYPE_DRAW_FACE_SETS = 27,
    SCULPT_BRUSH_TYPE_PAINT = 28,
    SCULPT_BRUSH_TYPE_SMEAR = 29,
    SCULPT_BRUSH_TYPE_BOUNDARY = 30,
    SCULPT_BRUSH_TYPE_DISPLACEMENT_ERASER = 31,
    SCULPT_BRUSH_TYPE_DISPLACEMENT_SMEAR = 32,
    SCULPT_BRUSH_TYPE_PLANE = 33,
    SCULPT_BRUSH_TYPE_BLUR = 34,
    SCULPT_BRUSH_TYPE_SCENE_PROJECT = 35,
}
impl Default for eBrushSculptType { fn default() -> Self { Self::SCULPT_BRUSH_TYPE_DRAW } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushCurvesSculptType {
    CURVES_SCULPT_BRUSH_TYPE_COMB = 0,
    CURVES_SCULPT_BRUSH_TYPE_DELETE = 1,
    CURVES_SCULPT_BRUSH_TYPE_SNAKE_HOOK = 2,
    CURVES_SCULPT_BRUSH_TYPE_ADD = 3,
    CURVES_SCULPT_BRUSH_TYPE_GROW_SHRINK = 4,
    CURVES_SCULPT_BRUSH_TYPE_SELECTION_PAINT = 5,
    CURVES_SCULPT_BRUSH_TYPE_PINCH = 6,
    CURVES_SCULPT_BRUSH_TYPE_SMOOTH = 7,
    CURVES_SCULPT_BRUSH_TYPE_PUFF = 8,
    CURVES_SCULPT_BRUSH_TYPE_DENSITY = 9,
    CURVES_SCULPT_BRUSH_TYPE_SLIDE = 10,
    CURVES_SCULPT_BRUSH_TYPE_CUT = 11,
}
impl Default for eBrushCurvesSculptType { fn default() -> Self { Self::CURVES_SCULPT_BRUSH_TYPE_COMB } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushImagePaintType {
    IMAGE_PAINT_BRUSH_TYPE_DRAW = 0,
    IMAGE_PAINT_BRUSH_TYPE_SOFTEN = 1,
    IMAGE_PAINT_BRUSH_TYPE_SMEAR = 2,
    IMAGE_PAINT_BRUSH_TYPE_CLONE = 3,
    IMAGE_PAINT_BRUSH_TYPE_FILL = 4,
    IMAGE_PAINT_BRUSH_TYPE_MASK = 5,
}
impl Default for eBrushImagePaintType { fn default() -> Self { Self::IMAGE_PAINT_BRUSH_TYPE_DRAW } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushVertexPaintType {
    VPAINT_BRUSH_TYPE_DRAW = 0,
    VPAINT_BRUSH_TYPE_BLUR = 1,
    VPAINT_BRUSH_TYPE_AVERAGE = 2,
    VPAINT_BRUSH_TYPE_SMEAR = 3,
}
impl Default for eBrushVertexPaintType { fn default() -> Self { Self::VPAINT_BRUSH_TYPE_DRAW } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushWeightPaintType {
    WPAINT_BRUSH_TYPE_DRAW = 0,
    WPAINT_BRUSH_TYPE_BLUR = 1,
    WPAINT_BRUSH_TYPE_AVERAGE = 2,
    WPAINT_BRUSH_TYPE_SMEAR = 3,
}
impl Default for eBrushWeightPaintType { fn default() -> Self { Self::WPAINT_BRUSH_TYPE_DRAW } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGPaintType {
    GPAINT_BRUSH_TYPE_DRAW = 0,
    GPAINT_BRUSH_TYPE_FILL = 1,
    GPAINT_BRUSH_TYPE_ERASE = 2,
    GPAINT_BRUSH_TYPE_TINT = 3,
}
impl Default for eBrushGPaintType { fn default() -> Self { Self::GPAINT_BRUSH_TYPE_DRAW } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGPVertexType {
    GPVERTEX_BRUSH_TYPE_DRAW = 0,
    GPVERTEX_BRUSH_TYPE_BLUR = 1,
    GPVERTEX_BRUSH_TYPE_AVERAGE = 2,
    GPVERTEX_BRUSH_TYPE_TINT = 3,
    GPVERTEX_BRUSH_TYPE_SMEAR = 4,
    GPVERTEX_BRUSH_TYPE_REPLACE = 5,
}
impl Default for eBrushGPVertexType { fn default() -> Self { Self::GPVERTEX_BRUSH_TYPE_DRAW } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGPSculptType {
    GPSCULPT_BRUSH_TYPE_SMOOTH = 0,
    GPSCULPT_BRUSH_TYPE_THICKNESS = 1,
    GPSCULPT_BRUSH_TYPE_STRENGTH = 2,
    GPSCULPT_BRUSH_TYPE_GRAB = 3,
    GPSCULPT_BRUSH_TYPE_PUSH = 4,
    GPSCULPT_BRUSH_TYPE_TWIST = 5,
    GPSCULPT_BRUSH_TYPE_PINCH = 6,
    GPSCULPT_BRUSH_TYPE_RANDOMIZE = 7,
    GPSCULPT_BRUSH_TYPE_CLONE = 8,
}
impl Default for eBrushGPSculptType { fn default() -> Self { Self::GPSCULPT_BRUSH_TYPE_SMOOTH } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGPWeightType {
    GPWEIGHT_BRUSH_TYPE_DRAW = 0,
    GPWEIGHT_BRUSH_TYPE_BLUR = 1,
    GPWEIGHT_BRUSH_TYPE_AVERAGE = 2,
    GPWEIGHT_BRUSH_TYPE_SMEAR = 3,
}
impl Default for eBrushGPWeightType { fn default() -> Self { Self::GPWEIGHT_BRUSH_TYPE_DRAW } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSculpt_DispDir {
    SCULPT_DISP_DIR_AREA = 0,
    SCULPT_DISP_DIR_VIEW = 1,
    SCULPT_DISP_DIR_X = 2,
    SCULPT_DISP_DIR_Y = 3,
    SCULPT_DISP_DIR_Z = 4,
}
impl Default for eBrushSculpt_DispDir { fn default() -> Self { Self::SCULPT_DISP_DIR_AREA } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum BrushMaskTool {
    BRUSH_MASK_DRAW = 0,
    BRUSH_MASK_SMOOTH = 1,
}
impl Default for BrushMaskTool { fn default() -> Self { Self::BRUSH_MASK_DRAW } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBlurKernelType {
    KERNEL_GAUSSIAN = 0,
    KERNEL_BOX = 1,
}
impl Default for eBlurKernelType { fn default() -> Self { Self::KERNEL_GAUSSIAN } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushFalloffShape {
    PAINT_FALLOFF_SHAPE_SPHERE = 0,
    PAINT_FALLOFF_SHAPE_TUBE = 1,
}
impl Default for eBrushFalloffShape { fn default() -> Self { Self::PAINT_FALLOFF_SHAPE_SPHERE } }

/// Flag set (originally an enum with bitwise operators); stored as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushCurvesSculptFlag(pub u32);
impl eBrushCurvesSculptFlag {
    pub const BRUSH_CURVES_SCULPT_FLAG_SCALE_UNIFORM: Self = Self(1);
    pub const BRUSH_CURVES_SCULPT_FLAG_GROW_SHRINK_INVERT: Self = Self(2);
    pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_LENGTH: Self = Self(4);
    pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_SHAPE: Self = Self(8);
    pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_POINT_COUNT: Self = Self(16);
    pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_RADIUS: Self = Self(32);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushCurvesSculptFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushCurvesSculptFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushCurvesSculptFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushCurvesSculptFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushCurvesSculptFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushCurvesSculptFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `u8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum eBrushCurvesSculptDensityMode {
    BRUSH_CURVES_SCULPT_DENSITY_MODE_AUTO = 0,
    BRUSH_CURVES_SCULPT_DENSITY_MODE_ADD = 1,
    BRUSH_CURVES_SCULPT_DENSITY_MODE_REMOVE = 2,
}
impl Default for eBrushCurvesSculptDensityMode { fn default() -> Self { Self::BRUSH_CURVES_SCULPT_DENSITY_MODE_AUTO } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushColorJitterSettings_Flag(pub i32);
impl eBrushColorJitterSettings_Flag {
    pub const BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE: Self = Self(1);
    pub const BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE: Self = Self(2);
    pub const BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE: Self = Self(4);
    pub const BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS: Self = Self(8);
    pub const BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS: Self = Self(16);
    pub const BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushColorJitterSettings_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushColorJitterSettings_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushColorJitterSettings_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushColorJitterSettings_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushColorJitterSettings_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushColorJitterSettings_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_egpdbrush_flag_values() {
        assert_eq!(eGPDbrush_Flag::GP_BRUSH_USE_PRESSURE.bits(), 1);
        assert_eq!(eGPDbrush_Flag::GP_BRUSH_USE_STRENGTH_PRESSURE.bits(), 2);
        assert_eq!(eGPDbrush_Flag::GP_BRUSH_USE_JITTER_PRESSURE.bits(), 4);
    }
    #[test] fn enum_egpdbrush_flag2_values() {
        assert_eq!(eGPDbrush_Flag2::GP_BRUSH_UNUSED_2.bits(), 1);
        assert_eq!(eGPDbrush_Flag2::GP_BRUSH_UNUSED_3.bits(), 2);
        assert_eq!(eGPDbrush_Flag2::GP_BRUSH_UNUSED_4.bits(), 4);
    }
    #[test] fn enum_egp_filldrawmodes_values() {
        assert_eq!(eGP_FillDrawModes::GP_FILL_DMODE_BOTH as i64, 0);
        assert_eq!(eGP_FillDrawModes::GP_FILL_DMODE_STROKE as i64, 1);
        assert_eq!(eGP_FillDrawModes::GP_FILL_DMODE_CONTROL as i64, 2);
    }
    #[test] fn enum_egp_fillextendmodes_values() {
        assert_eq!(eGP_FillExtendModes::GP_FILL_EMODE_EXTEND as i64, 0);
        assert_eq!(eGP_FillExtendModes::GP_FILL_EMODE_RADIUS as i64, 1);
    }
    #[test] fn enum_egp_filllayermodes_values() {
        assert_eq!(eGP_FillLayerModes::GP_FILL_GPLMODE_VISIBLE as i64, 0);
        assert_eq!(eGP_FillLayerModes::GP_FILL_GPLMODE_ACTIVE as i64, 1);
        assert_eq!(eGP_FillLayerModes::GP_FILL_GPLMODE_ALL_ABOVE as i64, 2);
    }
    #[test] fn enum_egp_fillsolver_values() {
        assert_eq!(eGP_FillSolver::GP_FILL_SOLVER_DELAUNAY as i64, 0);
        assert_eq!(eGP_FillSolver::GP_FILL_SOLVER_PIXEL as i64, 1);
    }
    #[test] fn enum_egp_brusherasermode_values() {
        assert_eq!(eGP_BrushEraserMode::GP_BRUSH_ERASER_SOFT as i64, 0);
        assert_eq!(eGP_BrushEraserMode::GP_BRUSH_ERASER_HARD as i64, 1);
        assert_eq!(eGP_BrushEraserMode::GP_BRUSH_ERASER_STROKE as i64, 2);
    }
    #[test] fn enum_egp_brushmode_values() {
        assert_eq!(eGP_BrushMode::GP_BRUSH_MODE_ACTIVE as i64, 0);
        assert_eq!(eGP_BrushMode::GP_BRUSH_MODE_MATERIAL as i64, 1);
        assert_eq!(eGP_BrushMode::GP_BRUSH_MODE_VERTEXCOLOR as i64, 2);
    }
}
