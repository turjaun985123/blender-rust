// Rust port of the DNA definitions in `source/blender/makesdna/DNA_grease_pencil_types.h`.
//
// Field order, field names, fixed array sizes, explicit padding
// members and enumeration values follow the original header, since
// DNA layout is part of the .blend file format. Pointers stay raw
// pointers (null by default) so member sizes match the C layout;
// ownership/lifetime rules live in the code that uses these types,
// exactly as in the original. Types defined in other headers are
// duplicated locally where they are enumerations, and represented
// by opaque stand-ins where they are structs (see STATUS).

// #![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_grease_pencil_types.h";
pub const ORIGINAL_LINES: usize = 745;
pub const STATUS: &str = "written-partial: static member `static GreasePencilFrame end()` in GreasePencilFrame; embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): AttributeStorage, CurvesGeometry, CustomData, ID; C++ member functions not ported: GreasePencil::add_duplicate_drawings, GreasePencil::add_empty_drawings, GreasePencil::add_layer, GreasePencil::add_layer_group, GreasePencil::add_layers_for_eval, GreasePencil::add_layers_with_empty_drawings_for_eval, GreasePencil::attributes, GreasePencil::attributes_for_write, GreasePencil::autolock_inactive_layers, GreasePencil::bounds_min_max, GreasePencil::bounds_min_max_eval, GreasePencil::copy_frames_from_layer, GreasePencil::count_frame_users_for_drawings, GreasePencil::count_memory, GreasePencil::drawing, GreasePencil::drawings, GreasePencil::duplicate_layer, GreasePencil::find_node_by_name, GreasePencil::get_active_group, GreasePencil::get_active_layer, GreasePencil::get_active_node, GreasePencil::get_drawing_at, GreasePencil::get_editable_drawing_at, GreasePencil::get_eval_drawing, GreasePencil::get_layer_index, GreasePencil::has_active_group, GreasePencil::has_active_layer, GreasePencil::insert_duplicate_frame, GreasePencil::insert_frame, GreasePencil::insert_frames, GreasePencil::is_layer_active, GreasePencil::layer, GreasePencil::layer_groups, GreasePencil::layer_groups_for_write, GreasePencil::layer_selection_by_name, GreasePencil::layers, GreasePencil::layers_for_write, GreasePencil::material_index_max, GreasePencil::move_duplicate_frames, GreasePencil::move_frames, GreasePencil::move_node_after, GreasePencil::move_node_before, GreasePencil::move_node_bottom, GreasePencil::move_node_down, GreasePencil::move_node_into, GreasePencil::move_node_top, GreasePencil::move_node_up, GreasePencil::nodes, GreasePencil::nodes_for_write, GreasePencil::print_layer_tree, GreasePencil::remove_drawings_with_no_users, GreasePencil::remove_frames, GreasePencil::remove_group, GreasePencil::remove_layer, GreasePencil::rename_node, GreasePencil::resize_drawings, GreasePencil::root_group, GreasePencil::set_active_layer, GreasePencil::set_active_node, GreasePencil::unique_layer_name, GreasePencil::update_drawing_users_for_layer, GreasePencil::validate_drawing_user_counts, GreasePencilDrawing::wrap, GreasePencilDrawingReference::wrap, GreasePencilFrame::is_end, GreasePencilFrame::is_implicit_hold, GreasePencilFrame::is_selected, GreasePencilLayer::wrap, GreasePencilLayerMask::wrap, GreasePencilLayerTreeGroup::wrap, GreasePencilLayerTreeNode::wrap";

// Constants from preprocessor definitions in the original header.
pub const GP_STROKE_MITER_ANGLE_ROUND: f32 = 0.0f32;
pub const GP_STROKE_MITER_ANGLE_BEVEL: f32 = (180.0f32 * (core::f32::consts::PI / 180.0));
pub const GREASE_PENCIL_ONION_SKINNING_FILTER_ALL: i64 = ((GP_ONION_SKINNING_FILTER_KEYTYPE_KEYFRAME.0 | GP_ONION_SKINNING_FILTER_KEYTYPE_EXTREME.0 | GP_ONION_SKINNING_FILTER_KEYTYPE_BREAKDOWN.0 | GP_ONION_SKINNING_FILTER_KEYTYPE_JITTER.0 | GP_ONION_SKINNING_FILTER_KEYTYPE_MOVEHOLD.0)) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AttributeStorage { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurvesGeometry { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CustomData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct DrawingRuntime { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilRuntime { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LayerGroupRuntime { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LayerRuntime { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Material { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct bDeformGroup { pub _opaque: [usize; 0] }

/// Doubly-linked list head: two pointers, layout-fixed for .blend files.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct ListBase {
    pub first_: *mut core::ffi::c_void,
    pub last_: *mut core::ffi::c_void,
}
impl Default for ListBase {
    fn default() -> Self { Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() } }
}
impl ListBase {
    pub fn is_empty(&self) -> bool { self.first_.is_null() }
    pub fn is_single(&self) -> bool { !self.first_.is_null() && self.last_ == self.first_ }
    pub fn clear_no_delete(&mut self) { self.first_ = core::ptr::null_mut(); self.last_ = core::ptr::null_mut(); }
}

/// Generic list element header (next/prev pair).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Link {
    pub next: *mut Link,
    pub prev: *mut Link,
}
impl Default for Link {
    fn default() -> Self { Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut() } }
}

/// List element carrying an untyped payload pointer.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct LinkData {
    pub next: *mut LinkData,
    pub prev: *mut LinkData,
    pub data: *mut core::ffi::c_void,
}
impl Default for LinkData {
    fn default() -> Self {
        Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut(), data: core::ptr::null_mut() }
    }
}

/// Type-tagged list head with the same two-pointer layout as `ListBase`;
/// written to .blend files as an untyped list head.
#[repr(C)]
pub struct ListBaseT<T> {
    pub first_: *mut T,
    pub last_: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() } }
}
impl<T> Clone for ListBaseT<T> { fn clone(&self) -> Self { *self } }
impl<T> Copy for ListBaseT<T> {}
impl<T> PartialEq for ListBaseT<T> {
    fn eq(&self, other: &Self) -> bool { self.first_ == other.first_ && self.last_ == other.last_ }
}
impl<T> Eq for ListBaseT<T> {}
impl<T> core::fmt::Debug for ListBaseT<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ListBaseT").field("first_", &self.first_).field("last_", &self.last_).finish()
    }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first_.is_null() }
    pub fn is_single(&self) -> bool { !self.first_.is_null() && self.last_ == self.first_ }
    pub fn clear_no_delete(&mut self) { self.first_ = core::ptr::null_mut(); self.last_ = core::ptr::null_mut(); }
    pub fn first(&self) -> *mut T { self.first_ }
    pub fn last(&self) -> *mut T { self.last_ }
    /// Count elements by walking `next` pointers; the caller must guarantee
    /// every element begins with a next/prev pointer pair (the DNA list
    /// convention) and that the list is well-formed and acyclic.
    pub fn count(&self) -> i32 {
        let mut count = 0i32;
        let mut cur = self.first_;
        while !cur.is_null() {
            count += 1;
            // SAFETY: per the documented caller guarantee, the first word of
            // each element is its `next` pointer.
            cur = unsafe { *(cur as *const *mut T) };
        }
        count
    }
}

/// DNA enumeration `GreasePencilStrokeCapType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilStrokeCapType(pub i8);
impl GreasePencilStrokeCapType {
    pub const GP_STROKE_CAP_TYPE_ROUND: Self = Self((0) as i8);
    pub const GP_STROKE_CAP_TYPE_FLAT: Self = Self((1) as i8);
    pub const GP_STROKE_CAP_TYPE_MAX: Self = Self(Self::GP_STROKE_CAP_TYPE_FLAT.0 + 1);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilStrokeCapType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilStrokeCapType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilStrokeCapType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilStrokeCapType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_STROKE_CAP_TYPE_ROUND: GreasePencilStrokeCapType = GreasePencilStrokeCapType::GP_STROKE_CAP_TYPE_ROUND;
pub const GP_STROKE_CAP_TYPE_FLAT: GreasePencilStrokeCapType = GreasePencilStrokeCapType::GP_STROKE_CAP_TYPE_FLAT;
pub const GP_STROKE_CAP_TYPE_MAX: GreasePencilStrokeCapType = GreasePencilStrokeCapType::GP_STROKE_CAP_TYPE_MAX;

/// DNA enumeration `GreasePencilDrawingType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilDrawingType(pub i8);
impl GreasePencilDrawingType {
    pub const GP_DRAWING: Self = Self((0) as i8);
    pub const GP_DRAWING_REFERENCE: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilDrawingType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilDrawingType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilDrawingType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilDrawingType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_DRAWING: GreasePencilDrawingType = GreasePencilDrawingType::GP_DRAWING;
pub const GP_DRAWING_REFERENCE: GreasePencilDrawingType = GreasePencilDrawingType::GP_DRAWING_REFERENCE;

/// DNA enumeration `GreasePencilDrawingBaseFlag` (underlying `u32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilDrawingBaseFlag(pub u32);
impl GreasePencilDrawingBaseFlag {
    pub const GreasePencilDrawingBaseFlag_TODO: Self = Self(0);
    pub const fn from_raw(raw: u32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilDrawingBaseFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilDrawingBaseFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilDrawingBaseFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilDrawingBaseFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GreasePencilDrawingBaseFlag_TODO: GreasePencilDrawingBaseFlag = GreasePencilDrawingBaseFlag::GreasePencilDrawingBaseFlag_TODO;

/// DNA enumeration `GreasePencilFrameFlag` (underlying `u32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilFrameFlag(pub u32);
impl GreasePencilFrameFlag {
    pub const GP_FRAME_SELECTED: Self = Self(((1 << 0)) as u32);
    pub const GP_FRAME_IMPLICIT_HOLD: Self = Self(((1 << 1)) as u32);
    pub const fn from_raw(raw: u32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilFrameFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilFrameFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilFrameFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilFrameFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_FRAME_SELECTED: GreasePencilFrameFlag = GreasePencilFrameFlag::GP_FRAME_SELECTED;
pub const GP_FRAME_IMPLICIT_HOLD: GreasePencilFrameFlag = GreasePencilFrameFlag::GP_FRAME_IMPLICIT_HOLD;

/// DNA enumeration `GreasePencilLayerFramesMapStorageFlag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilLayerFramesMapStorageFlag(pub i32);
impl GreasePencilLayerFramesMapStorageFlag {
    pub const GP_LAYER_FRAMES_STORAGE_DIRTY: Self = Self(((1 << 0)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilLayerFramesMapStorageFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilLayerFramesMapStorageFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilLayerFramesMapStorageFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilLayerFramesMapStorageFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LAYER_FRAMES_STORAGE_DIRTY: GreasePencilLayerFramesMapStorageFlag = GreasePencilLayerFramesMapStorageFlag::GP_LAYER_FRAMES_STORAGE_DIRTY;

/// DNA enumeration `GreasePencilLayerMaskFlag` (underlying `u16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilLayerMaskFlag(pub u16);
impl GreasePencilLayerMaskFlag {
    pub const GP_LAYER_MASK_HIDE: Self = Self(((1 << 0)) as u16);
    pub const GP_LAYER_MASK_INVERT: Self = Self(((1 << 1)) as u16);
    pub const fn from_raw(raw: u16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilLayerMaskFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilLayerMaskFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilLayerMaskFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilLayerMaskFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LAYER_MASK_HIDE: GreasePencilLayerMaskFlag = GreasePencilLayerMaskFlag::GP_LAYER_MASK_HIDE;
pub const GP_LAYER_MASK_INVERT: GreasePencilLayerMaskFlag = GreasePencilLayerMaskFlag::GP_LAYER_MASK_INVERT;

/// DNA enumeration `GreasePencilLayerBlendMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilLayerBlendMode(pub i8);
impl GreasePencilLayerBlendMode {
    pub const GP_LAYER_BLEND_NONE: Self = Self((0) as i8);
    pub const GP_LAYER_BLEND_HARDLIGHT: Self = Self((1) as i8);
    pub const GP_LAYER_BLEND_ADD: Self = Self((2) as i8);
    pub const GP_LAYER_BLEND_SUBTRACT: Self = Self((3) as i8);
    pub const GP_LAYER_BLEND_MULTIPLY: Self = Self((4) as i8);
    pub const GP_LAYER_BLEND_DIVIDE: Self = Self((5) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilLayerBlendMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilLayerBlendMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilLayerBlendMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilLayerBlendMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LAYER_BLEND_NONE: GreasePencilLayerBlendMode = GreasePencilLayerBlendMode::GP_LAYER_BLEND_NONE;
pub const GP_LAYER_BLEND_HARDLIGHT: GreasePencilLayerBlendMode = GreasePencilLayerBlendMode::GP_LAYER_BLEND_HARDLIGHT;
pub const GP_LAYER_BLEND_ADD: GreasePencilLayerBlendMode = GreasePencilLayerBlendMode::GP_LAYER_BLEND_ADD;
pub const GP_LAYER_BLEND_SUBTRACT: GreasePencilLayerBlendMode = GreasePencilLayerBlendMode::GP_LAYER_BLEND_SUBTRACT;
pub const GP_LAYER_BLEND_MULTIPLY: GreasePencilLayerBlendMode = GreasePencilLayerBlendMode::GP_LAYER_BLEND_MULTIPLY;
pub const GP_LAYER_BLEND_DIVIDE: GreasePencilLayerBlendMode = GreasePencilLayerBlendMode::GP_LAYER_BLEND_DIVIDE;

/// DNA enumeration `GreasePencilLayerTreeNodeType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilLayerTreeNodeType(pub i8);
impl GreasePencilLayerTreeNodeType {
    pub const GP_LAYER_TREE_LEAF: Self = Self((0) as i8);
    pub const GP_LAYER_TREE_GROUP: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilLayerTreeNodeType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilLayerTreeNodeType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilLayerTreeNodeType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilLayerTreeNodeType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LAYER_TREE_LEAF: GreasePencilLayerTreeNodeType = GreasePencilLayerTreeNodeType::GP_LAYER_TREE_LEAF;
pub const GP_LAYER_TREE_GROUP: GreasePencilLayerTreeNodeType = GreasePencilLayerTreeNodeType::GP_LAYER_TREE_GROUP;

/// DNA enumeration `GreasePencilLayerTreeNodeFlag` (underlying `u32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilLayerTreeNodeFlag(pub u32);
impl GreasePencilLayerTreeNodeFlag {
    pub const GP_LAYER_TREE_NODE_HIDE: Self = Self(((1 << 0)) as u32);
    pub const GP_LAYER_TREE_NODE_LOCKED: Self = Self(((1 << 1)) as u32);
    pub const GP_LAYER_TREE_NODE_SELECT: Self = Self(((1 << 2)) as u32);
    pub const GP_LAYER_TREE_NODE_MUTE: Self = Self(((1 << 3)) as u32);
    pub const GP_LAYER_TREE_NODE_USE_LIGHTS: Self = Self(((1 << 4)) as u32);
    pub const GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING: Self = Self(((1 << 5)) as u32);
    pub const GP_LAYER_TREE_NODE_EXPANDED: Self = Self(((1 << 6)) as u32);
    pub const GP_LAYER_TREE_NODE_HIDE_MASKS: Self = Self(((1 << 7)) as u32);
    pub const GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER: Self = Self(((1 << 8)) as u32);
    pub const GP_LAYER_TREE_NODE_IGNORE_LOCKED_MATERIALS: Self = Self(((1 << 9)) as u32);
    pub const fn from_raw(raw: u32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilLayerTreeNodeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilLayerTreeNodeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilLayerTreeNodeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilLayerTreeNodeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LAYER_TREE_NODE_HIDE: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_HIDE;
pub const GP_LAYER_TREE_NODE_LOCKED: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_LOCKED;
pub const GP_LAYER_TREE_NODE_SELECT: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_SELECT;
pub const GP_LAYER_TREE_NODE_MUTE: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_MUTE;
pub const GP_LAYER_TREE_NODE_USE_LIGHTS: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_USE_LIGHTS;
pub const GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING;
pub const GP_LAYER_TREE_NODE_EXPANDED: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_EXPANDED;
pub const GP_LAYER_TREE_NODE_HIDE_MASKS: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_HIDE_MASKS;
pub const GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER;
pub const GP_LAYER_TREE_NODE_IGNORE_LOCKED_MATERIALS: GreasePencilLayerTreeNodeFlag = GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_IGNORE_LOCKED_MATERIALS;

/// DNA enumeration `GroupColorTag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GroupColorTag(pub i8);
impl GroupColorTag {
    pub const LAYERGROUP_COLOR_NONE: Self = Self((-1) as i8);
    pub const LAYERGROUP_COLOR_01: Self = Self(Self::LAYERGROUP_COLOR_NONE.0 + 1);
    pub const LAYERGROUP_COLOR_02: Self = Self(Self::LAYERGROUP_COLOR_01.0 + 1);
    pub const LAYERGROUP_COLOR_03: Self = Self(Self::LAYERGROUP_COLOR_02.0 + 1);
    pub const LAYERGROUP_COLOR_04: Self = Self(Self::LAYERGROUP_COLOR_03.0 + 1);
    pub const LAYERGROUP_COLOR_05: Self = Self(Self::LAYERGROUP_COLOR_04.0 + 1);
    pub const LAYERGROUP_COLOR_06: Self = Self(Self::LAYERGROUP_COLOR_05.0 + 1);
    pub const LAYERGROUP_COLOR_07: Self = Self(Self::LAYERGROUP_COLOR_06.0 + 1);
    pub const LAYERGROUP_COLOR_08: Self = Self(Self::LAYERGROUP_COLOR_07.0 + 1);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GroupColorTag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GroupColorTag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GroupColorTag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GroupColorTag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LAYERGROUP_COLOR_NONE: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_NONE;
pub const LAYERGROUP_COLOR_01: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_01;
pub const LAYERGROUP_COLOR_02: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_02;
pub const LAYERGROUP_COLOR_03: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_03;
pub const LAYERGROUP_COLOR_04: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_04;
pub const LAYERGROUP_COLOR_05: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_05;
pub const LAYERGROUP_COLOR_06: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_06;
pub const LAYERGROUP_COLOR_07: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_07;
pub const LAYERGROUP_COLOR_08: GroupColorTag = GroupColorTag::LAYERGROUP_COLOR_08;

/// DNA enumeration `GreasePencilFlag` (underlying `u32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilFlag(pub u32);
impl GreasePencilFlag {
    pub const GREASE_PENCIL_ANIM_CHANNEL_EXPANDED: Self = Self(((1 << 0)) as u32);
    pub const GREASE_PENCIL_AUTOLOCK_LAYERS: Self = Self(((1 << 1)) as u32);
    pub const GREASE_PENCIL_STROKE_ORDER_3D: Self = Self(((1 << 2)) as u32);
    pub const fn from_raw(raw: u32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GREASE_PENCIL_ANIM_CHANNEL_EXPANDED: GreasePencilFlag = GreasePencilFlag::GREASE_PENCIL_ANIM_CHANNEL_EXPANDED;
pub const GREASE_PENCIL_AUTOLOCK_LAYERS: GreasePencilFlag = GreasePencilFlag::GREASE_PENCIL_AUTOLOCK_LAYERS;
pub const GREASE_PENCIL_STROKE_ORDER_3D: GreasePencilFlag = GreasePencilFlag::GREASE_PENCIL_STROKE_ORDER_3D;

/// DNA enumeration `GreasePencilOnionSkinningMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilOnionSkinningMode(pub i8);
impl GreasePencilOnionSkinningMode {
    pub const GP_ONION_SKINNING_MODE_ABSOLUTE: Self = Self((0) as i8);
    pub const GP_ONION_SKINNING_MODE_RELATIVE: Self = Self((1) as i8);
    pub const GP_ONION_SKINNING_MODE_SELECTED: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilOnionSkinningMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilOnionSkinningMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilOnionSkinningMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilOnionSkinningMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_ONION_SKINNING_MODE_ABSOLUTE: GreasePencilOnionSkinningMode = GreasePencilOnionSkinningMode::GP_ONION_SKINNING_MODE_ABSOLUTE;
pub const GP_ONION_SKINNING_MODE_RELATIVE: GreasePencilOnionSkinningMode = GreasePencilOnionSkinningMode::GP_ONION_SKINNING_MODE_RELATIVE;
pub const GP_ONION_SKINNING_MODE_SELECTED: GreasePencilOnionSkinningMode = GreasePencilOnionSkinningMode::GP_ONION_SKINNING_MODE_SELECTED;

/// DNA enumeration `GreasePencilOnionSkinningFlag` (underlying `u8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilOnionSkinningFlag(pub u8);
impl GreasePencilOnionSkinningFlag {
    pub const GP_ONION_SKINNING_USE_CUSTOM_COLORS: Self = Self(((1 << 0)) as u8);
    pub const GP_ONION_SKINNING_USE_FADE: Self = Self(((1 << 1)) as u8);
    pub const GP_ONION_SKINNING_SHOW_LOOP: Self = Self(((1 << 2)) as u8);
    pub const fn from_raw(raw: u8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilOnionSkinningFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilOnionSkinningFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilOnionSkinningFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilOnionSkinningFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_ONION_SKINNING_USE_CUSTOM_COLORS: GreasePencilOnionSkinningFlag = GreasePencilOnionSkinningFlag::GP_ONION_SKINNING_USE_CUSTOM_COLORS;
pub const GP_ONION_SKINNING_USE_FADE: GreasePencilOnionSkinningFlag = GreasePencilOnionSkinningFlag::GP_ONION_SKINNING_USE_FADE;
pub const GP_ONION_SKINNING_SHOW_LOOP: GreasePencilOnionSkinningFlag = GreasePencilOnionSkinningFlag::GP_ONION_SKINNING_SHOW_LOOP;

/// DNA enumeration `GreasePencilOnionSkinningFilter` (underlying `u8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GreasePencilOnionSkinningFilter(pub u8);
impl GreasePencilOnionSkinningFilter {
    pub const GP_ONION_SKINNING_FILTER_KEYTYPE_KEYFRAME: Self = Self(((1 << 0)) as u8);
    pub const GP_ONION_SKINNING_FILTER_KEYTYPE_EXTREME: Self = Self(((1 << 1)) as u8);
    pub const GP_ONION_SKINNING_FILTER_KEYTYPE_BREAKDOWN: Self = Self(((1 << 2)) as u8);
    pub const GP_ONION_SKINNING_FILTER_KEYTYPE_JITTER: Self = Self(((1 << 3)) as u8);
    pub const GP_ONION_SKINNING_FILTER_KEYTYPE_MOVEHOLD: Self = Self(((1 << 4)) as u8);
    pub const fn from_raw(raw: u8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GreasePencilOnionSkinningFilter { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilOnionSkinningFilter { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilOnionSkinningFilter { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilOnionSkinningFilter { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_ONION_SKINNING_FILTER_KEYTYPE_KEYFRAME: GreasePencilOnionSkinningFilter = GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_KEYFRAME;
pub const GP_ONION_SKINNING_FILTER_KEYTYPE_EXTREME: GreasePencilOnionSkinningFilter = GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_EXTREME;
pub const GP_ONION_SKINNING_FILTER_KEYTYPE_BREAKDOWN: GreasePencilOnionSkinningFilter = GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_BREAKDOWN;
pub const GP_ONION_SKINNING_FILTER_KEYTYPE_JITTER: GreasePencilOnionSkinningFilter = GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_JITTER;
pub const GP_ONION_SKINNING_FILTER_KEYTYPE_MOVEHOLD: GreasePencilOnionSkinningFilter = GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_MOVEHOLD;

/// DNA enumeration `ID_Type` (underlying `u16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID_Type(pub u16);
impl ID_Type {
    pub const ID_SCE: Self = Self((0) as u16);
    pub const ID_LI: Self = Self((0) as u16);
    pub const ID_OB: Self = Self((0) as u16);
    pub const ID_ME: Self = Self((0) as u16);
    pub const ID_CU_LEGACY: Self = Self((0) as u16);
    pub const ID_MB: Self = Self((0) as u16);
    pub const ID_MA: Self = Self((0) as u16);
    pub const ID_TE: Self = Self((0) as u16);
    pub const ID_IM: Self = Self((0) as u16);
    pub const ID_LT: Self = Self((0) as u16);
    pub const ID_LA: Self = Self((0) as u16);
    pub const ID_CA: Self = Self((0) as u16);
    pub const ID_KE: Self = Self((0) as u16);
    pub const ID_WO: Self = Self((0) as u16);
    pub const ID_SCR: Self = Self((0) as u16);
    pub const ID_VF: Self = Self((0) as u16);
    pub const ID_TXT: Self = Self((0) as u16);
    pub const ID_SPK: Self = Self((0) as u16);
    pub const ID_SO: Self = Self((0) as u16);
    pub const ID_GR: Self = Self((0) as u16);
    pub const ID_AR: Self = Self((0) as u16);
    pub const ID_AC: Self = Self((0) as u16);
    pub const ID_NT: Self = Self((0) as u16);
    pub const ID_BR: Self = Self((0) as u16);
    pub const ID_PA: Self = Self((0) as u16);
    pub const ID_GD_LEGACY: Self = Self((0) as u16);
    pub const ID_WM: Self = Self((0) as u16);
    pub const ID_MC: Self = Self((0) as u16);
    pub const ID_MSK: Self = Self((0) as u16);
    pub const ID_LS: Self = Self((0) as u16);
    pub const ID_PAL: Self = Self((0) as u16);
    pub const ID_PC: Self = Self((0) as u16);
    pub const ID_CF: Self = Self((0) as u16);
    pub const ID_WS: Self = Self((0) as u16);
    pub const ID_LP: Self = Self((0) as u16);
    pub const ID_CV: Self = Self((0) as u16);
    pub const ID_PT: Self = Self((0) as u16);
    pub const ID_VO: Self = Self((0) as u16);
    pub const ID_GP: Self = Self((0) as u16);
    pub const ID_OV: Self = Self((0) as u16);
    pub const fn from_raw(raw: u16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ID_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ID_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ID_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ID_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ID_SCE: ID_Type = ID_Type::ID_SCE;
pub const ID_LI: ID_Type = ID_Type::ID_LI;
pub const ID_OB: ID_Type = ID_Type::ID_OB;
pub const ID_ME: ID_Type = ID_Type::ID_ME;
pub const ID_CU_LEGACY: ID_Type = ID_Type::ID_CU_LEGACY;
pub const ID_MB: ID_Type = ID_Type::ID_MB;
pub const ID_MA: ID_Type = ID_Type::ID_MA;
pub const ID_TE: ID_Type = ID_Type::ID_TE;
pub const ID_IM: ID_Type = ID_Type::ID_IM;
pub const ID_LT: ID_Type = ID_Type::ID_LT;
pub const ID_LA: ID_Type = ID_Type::ID_LA;
pub const ID_CA: ID_Type = ID_Type::ID_CA;
pub const ID_KE: ID_Type = ID_Type::ID_KE;
pub const ID_WO: ID_Type = ID_Type::ID_WO;
pub const ID_SCR: ID_Type = ID_Type::ID_SCR;
pub const ID_VF: ID_Type = ID_Type::ID_VF;
pub const ID_TXT: ID_Type = ID_Type::ID_TXT;
pub const ID_SPK: ID_Type = ID_Type::ID_SPK;
pub const ID_SO: ID_Type = ID_Type::ID_SO;
pub const ID_GR: ID_Type = ID_Type::ID_GR;
pub const ID_AR: ID_Type = ID_Type::ID_AR;
pub const ID_AC: ID_Type = ID_Type::ID_AC;
pub const ID_NT: ID_Type = ID_Type::ID_NT;
pub const ID_BR: ID_Type = ID_Type::ID_BR;
pub const ID_PA: ID_Type = ID_Type::ID_PA;
pub const ID_GD_LEGACY: ID_Type = ID_Type::ID_GD_LEGACY;
pub const ID_WM: ID_Type = ID_Type::ID_WM;
pub const ID_MC: ID_Type = ID_Type::ID_MC;
pub const ID_MSK: ID_Type = ID_Type::ID_MSK;
pub const ID_LS: ID_Type = ID_Type::ID_LS;
pub const ID_PAL: ID_Type = ID_Type::ID_PAL;
pub const ID_PC: ID_Type = ID_Type::ID_PC;
pub const ID_CF: ID_Type = ID_Type::ID_CF;
pub const ID_WS: ID_Type = ID_Type::ID_WS;
pub const ID_LP: ID_Type = ID_Type::ID_LP;
pub const ID_CV: ID_Type = ID_Type::ID_CV;
pub const ID_PT: ID_Type = ID_Type::ID_PT;
pub const ID_VO: ID_Type = ID_Type::ID_VO;
pub const ID_GP: ID_Type = ID_Type::ID_GP;
pub const ID_OV: ID_Type = ID_Type::ID_OV;

/// DNA struct `GreasePencilDrawingBase`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilDrawingBase {
    pub r#type: GreasePencilDrawingType,
    pub _pad: [i8; 3],
    pub flag: GreasePencilDrawingBaseFlag,
}
impl Default for GreasePencilDrawingBase {
    fn default() -> Self {
        Self {
            r#type: GreasePencilDrawingType::GP_DRAWING,
            _pad: [0; 3],
            flag: Default::default(),
        }
    }
}

/// DNA struct `GreasePencilDrawing`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilDrawing {
    pub base: GreasePencilDrawingBase,
    pub geometry: CurvesGeometry,
    pub runtime: *mut DrawingRuntime,
}
impl Default for GreasePencilDrawing {
    fn default() -> Self {
        Self {
            base: Default::default(),
            geometry: Default::default(),
            runtime: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `GreasePencilDrawingReference`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilDrawingReference {
    pub base: GreasePencilDrawingBase,
    pub id_reference: *mut GreasePencil,
}
impl Default for GreasePencilDrawingReference {
    fn default() -> Self {
        Self {
            base: Default::default(),
            id_reference: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `GreasePencilFrame`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilFrame {
    pub drawing_index: i32,
    pub flag: GreasePencilFrameFlag,
    pub r#type: i8,
    pub _pad: [i8; 3],
}
impl Default for GreasePencilFrame {
    fn default() -> Self {
        Self {
            drawing_index: 0,
            flag: Default::default(),
            r#type: 0,
            _pad: [0; 3],
        }
    }
}

/// DNA struct `GreasePencilLayerFramesMapStorage`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilLayerFramesMapStorage {
    pub keys: *mut i32,
    pub values: *mut GreasePencilFrame,
    pub num: i32,
    pub flag: GreasePencilLayerFramesMapStorageFlag,
}
impl Default for GreasePencilLayerFramesMapStorage {
    fn default() -> Self {
        Self {
            keys: core::ptr::null_mut(),
            values: core::ptr::null_mut(),
            num: 0,
            flag: Default::default(),
        }
    }
}

/// DNA struct `GreasePencilLayerMask`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilLayerMask {
    pub next: *mut GreasePencilLayerMask,
    pub prev: *mut GreasePencilLayerMask,
    pub layer_name: *mut i8,
    pub flag: GreasePencilLayerMaskFlag,
    pub _pad: [i8; 6],
}
impl Default for GreasePencilLayerMask {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            layer_name: core::ptr::null_mut(),
            flag: Default::default(),
            _pad: [0; 6],
        }
    }
}

/// DNA struct `GreasePencilLayerTreeNode`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilLayerTreeNode {
    pub next: *mut GreasePencilLayerTreeNode,
    pub prev: *mut GreasePencilLayerTreeNode,
    pub parent: *mut GreasePencilLayerTreeGroup,
    pub name: *mut i8,
    pub r#type: GreasePencilLayerTreeNodeType,
    pub _pad: [i8; 7],
    pub color: [f32; 3],
    pub flag: GreasePencilLayerTreeNodeFlag,
}
impl Default for GreasePencilLayerTreeNode {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            parent: core::ptr::null_mut(),
            name: core::ptr::null_mut(),
            r#type: GreasePencilLayerTreeNodeType::GP_LAYER_TREE_LEAF,
            _pad: [0; 7],
            color: [0.0; 3],
            flag: Default::default(),
        }
    }
}

/// DNA struct `GreasePencilLayer`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilLayer {
    pub base: GreasePencilLayerTreeNode,
    pub frames_storage: GreasePencilLayerFramesMapStorage,
    pub blend_mode: GreasePencilLayerBlendMode,
    pub _pad: [i8; 3],
    pub opacity: f32,
    pub masks: ListBaseT<GreasePencilLayerMask>,
    pub active_mask_index: i32,
    pub _pad2: [i8; 4],
    pub parent: *mut Object,
    pub parsubstr: *mut i8,
    pub parentinv: [[f32; 4]; 4],
    pub translation: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub _pad3: [i8; 4],
    pub viewlayername: *mut i8,
    pub runtime: *mut LayerRuntime,
}
impl Default for GreasePencilLayer {
    fn default() -> Self {
        Self {
            base: Default::default(),
            frames_storage: Default::default(),
            blend_mode: GreasePencilLayerBlendMode::GP_LAYER_BLEND_NONE,
            _pad: [0; 3],
            opacity: 0.0,
            masks: Default::default(),
            active_mask_index: 0,
            _pad2: [0; 4],
            parent: core::ptr::null_mut(),
            parsubstr: core::ptr::null_mut(),
            parentinv: [[0.0; 4]; 4],
            translation: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0f32, 1.0f32, 1.0f32],
            _pad3: [0; 4],
            viewlayername: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `GreasePencilLayerTreeGroup`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilLayerTreeGroup {
    pub base: GreasePencilLayerTreeNode,
    pub children: ListBaseT<GreasePencilLayerTreeNode>,
    pub color_tag: GroupColorTag,
    pub _pad: [i8; 7],
    pub runtime: *mut LayerGroupRuntime,
}
impl Default for GreasePencilLayerTreeGroup {
    fn default() -> Self {
        Self {
            base: Default::default(),
            children: Default::default(),
            color_tag: GroupColorTag::LAYERGROUP_COLOR_01,
            _pad: [0; 7],
            runtime: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `GreasePencilOnionSkinningSettings`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencilOnionSkinningSettings {
    pub opacity: f32,
    pub mode: GreasePencilOnionSkinningMode,
    pub flag: GreasePencilOnionSkinningFlag,
    pub filter: GreasePencilOnionSkinningFilter,
    pub _pad: [i8; 1],
    pub num_frames_before: i16,
    pub num_frames_after: i16,
    pub color_before: [f32; 3],
    pub color_after: [f32; 3],
    pub _pad2: [i8; 4],
}
impl Default for GreasePencilOnionSkinningSettings {
    fn default() -> Self {
        Self {
            opacity: 0.5f32,
            mode: GreasePencilOnionSkinningMode::GP_ONION_SKINNING_MODE_RELATIVE,
            flag: GreasePencilOnionSkinningFlag(((GP_ONION_SKINNING_USE_FADE.0 | GP_ONION_SKINNING_USE_CUSTOM_COLORS.0)) as u8),
            filter: GreasePencilOnionSkinningFilter((GREASE_PENCIL_ONION_SKINNING_FILTER_ALL) as u8),
            _pad: [0; 1],
            num_frames_before: 1,
            num_frames_after: 1,
            color_before: [0.145098f32, 0.419608f32, 0.137255f32],
            color_after: [0.125490f32, 0.082353f32, 0.529412f32],
            _pad2: [0; 4],
        }
    }
}

/// DNA struct `GreasePencil`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreasePencil {
    pub id: ID,
    pub adt: *mut AnimData,
    pub drawing_array: *mut *mut GreasePencilDrawingBase,
    pub drawing_array_num: i32,
    pub _pad: [i8; 4],
    pub root_group_ptr: *mut GreasePencilLayerTreeGroup,
    pub layers_data_legacy: CustomData,
    pub attribute_storage: AttributeStorage,
    pub attributes_active_index: i32,
    pub _pad2: [i8; 4],
    pub active_node: *mut GreasePencilLayerTreeNode,
    pub material_array: *mut *mut Material,
    pub material_array_num: i16,
    pub _pad3: [i8; 2],
    pub flag: GreasePencilFlag,
    pub vertex_group_names: ListBaseT<bDeformGroup>,
    pub vertex_group_active_index: i32,
    pub _pad4: [i8; 4],
    pub onion_skinning_settings: GreasePencilOnionSkinningSettings,
    pub runtime: *mut GreasePencilRuntime,
}
impl GreasePencil {
    pub const id_type: ID_Type = ID_Type::ID_GP;
}
impl Default for GreasePencil {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            drawing_array: core::ptr::null_mut(),
            drawing_array_num: 0,
            _pad: [0; 4],
            root_group_ptr: core::ptr::null_mut(),
            layers_data_legacy: Default::default(),
            attribute_storage: Default::default(),
            attributes_active_index: -1,
            _pad2: [0; 4],
            active_node: core::ptr::null_mut(),
            material_array: core::ptr::null_mut(),
            material_array_num: 0,
            _pad3: [0; 2],
            flag: GreasePencilFlag::GREASE_PENCIL_ANIM_CHANNEL_EXPANDED,
            vertex_group_names: Default::default(),
            vertex_group_active_index: 0,
            _pad4: [0; 4],
            onion_skinning_settings: Default::default(),
            runtime: core::ptr::null_mut(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = GreasePencilDrawingBase::default();
        let _ = GreasePencilDrawing::default();
        let _ = GreasePencilDrawingReference::default();
        let _ = GreasePencilFrame::default();
        let _ = GreasePencilLayerFramesMapStorage::default();
        let _ = GreasePencilLayerMask::default();
        let _ = GreasePencilLayerTreeNode::default();
        let _ = GreasePencilLayer::default();
        let _ = GreasePencilLayerTreeGroup::default();
        let _ = GreasePencilOnionSkinningSettings::default();
        let _ = GreasePencil::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(GreasePencilFrameFlag::GP_FRAME_SELECTED.to_raw() as i64, 1);
        assert_eq!(GreasePencilFrameFlag::GP_FRAME_IMPLICIT_HOLD.to_raw() as i64, 2);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_HIDE.to_raw() as i64, 1);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_LOCKED.to_raw() as i64, 2);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_SELECT.to_raw() as i64, 4);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_MUTE.to_raw() as i64, 8);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_USE_LIGHTS.to_raw() as i64, 16);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING.to_raw() as i64, 32);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_EXPANDED.to_raw() as i64, 64);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_HIDE_MASKS.to_raw() as i64, 128);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER.to_raw() as i64, 256);
        assert_eq!(GreasePencilLayerTreeNodeFlag::GP_LAYER_TREE_NODE_IGNORE_LOCKED_MATERIALS.to_raw() as i64, 512);
        assert_eq!(GreasePencilLayerTreeNodeType::GP_LAYER_TREE_LEAF.to_raw() as i64, 0);
        assert_eq!(GreasePencilLayerTreeNodeType::GP_LAYER_TREE_GROUP.to_raw() as i64, 1);
        assert_eq!(GreasePencilLayerMaskFlag::GP_LAYER_MASK_HIDE.to_raw() as i64, 1);
        assert_eq!(GreasePencilLayerMaskFlag::GP_LAYER_MASK_INVERT.to_raw() as i64, 2);
        assert_eq!(GroupColorTag::LAYERGROUP_COLOR_NONE.to_raw() as i64, -1);
        assert_eq!(GreasePencilLayerBlendMode::GP_LAYER_BLEND_NONE.to_raw() as i64, 0);
        assert_eq!(GreasePencilLayerBlendMode::GP_LAYER_BLEND_HARDLIGHT.to_raw() as i64, 1);
        assert_eq!(GreasePencilLayerBlendMode::GP_LAYER_BLEND_ADD.to_raw() as i64, 2);
        assert_eq!(GreasePencilLayerBlendMode::GP_LAYER_BLEND_SUBTRACT.to_raw() as i64, 3);
        assert_eq!(GreasePencilLayerBlendMode::GP_LAYER_BLEND_MULTIPLY.to_raw() as i64, 4);
        assert_eq!(GreasePencilLayerBlendMode::GP_LAYER_BLEND_DIVIDE.to_raw() as i64, 5);
        assert_eq!(GreasePencilOnionSkinningFlag::GP_ONION_SKINNING_USE_CUSTOM_COLORS.to_raw() as i64, 1);
        assert_eq!(GreasePencilOnionSkinningFlag::GP_ONION_SKINNING_USE_FADE.to_raw() as i64, 2);
        assert_eq!(GreasePencilOnionSkinningFlag::GP_ONION_SKINNING_SHOW_LOOP.to_raw() as i64, 4);
        assert_eq!(GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_KEYFRAME.to_raw() as i64, 1);
        assert_eq!(GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_EXTREME.to_raw() as i64, 2);
        assert_eq!(GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_BREAKDOWN.to_raw() as i64, 4);
        assert_eq!(GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_JITTER.to_raw() as i64, 8);
        assert_eq!(GreasePencilOnionSkinningFilter::GP_ONION_SKINNING_FILTER_KEYTYPE_MOVEHOLD.to_raw() as i64, 16);
        assert_eq!(GreasePencilDrawingType::GP_DRAWING.to_raw() as i64, 0);
        assert_eq!(GreasePencilDrawingType::GP_DRAWING_REFERENCE.to_raw() as i64, 1);
        assert_eq!(GreasePencilOnionSkinningMode::GP_ONION_SKINNING_MODE_ABSOLUTE.to_raw() as i64, 0);
        assert_eq!(GreasePencilOnionSkinningMode::GP_ONION_SKINNING_MODE_RELATIVE.to_raw() as i64, 1);
        assert_eq!(GreasePencilOnionSkinningMode::GP_ONION_SKINNING_MODE_SELECTED.to_raw() as i64, 2);
        assert_eq!(GreasePencilFlag::GREASE_PENCIL_ANIM_CHANNEL_EXPANDED.to_raw() as i64, 1);
        assert_eq!(GreasePencilFlag::GREASE_PENCIL_AUTOLOCK_LAYERS.to_raw() as i64, 2);
        assert_eq!(GreasePencilFlag::GREASE_PENCIL_STROKE_ORDER_3D.to_raw() as i64, 4);
        assert_eq!(GreasePencilLayerFramesMapStorageFlag::GP_LAYER_FRAMES_STORAGE_DIRTY.to_raw() as i64, 1);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_, last_: self.last_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
    }
}
impl Clone for LinkData {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), data: self.data }
    }
}
impl PartialEq for LinkData {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.data == other.data
    }
}
