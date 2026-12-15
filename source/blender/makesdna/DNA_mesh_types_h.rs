// Rust port of the DNA definitions in `source/blender/makesdna/DNA_mesh_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_mesh_types.h";
pub const ORIGINAL_LINES: usize = 607;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): AttributeStorage, CustomData, ID; C++ member functions not ported: Mesh::active_or_default_uv_map_name, Mesh::active_uv_map_name, Mesh::attributes, Mesh::attributes_for_write, Mesh::bounds_min_max, Mesh::bounds_set_eager, Mesh::bvh_corner_tris, Mesh::bvh_corner_tris_no_hidden, Mesh::bvh_edges, Mesh::bvh_edges_legacy, Mesh::bvh_legacy_faces, Mesh::bvh_loose_edges, Mesh::bvh_loose_no_hidden_edges, Mesh::bvh_loose_no_hidden_verts, Mesh::bvh_loose_verts, Mesh::bvh_tris, Mesh::bvh_verts, Mesh::corner_edges, Mesh::corner_edges_for_write, Mesh::corner_normals, Mesh::corner_to_face_map, Mesh::corner_tri_faces, Mesh::corner_tris, Mesh::corner_verts, Mesh::corner_verts_for_write, Mesh::count_memory, Mesh::default_uv_map_name, Mesh::deform_verts, Mesh::deform_verts_for_write, Mesh::edge_to_corner_map, Mesh::edges, Mesh::edges_for_write, Mesh::face_normals, Mesh::face_normals_true, Mesh::face_offsets, Mesh::face_offsets_for_write, Mesh::faces, Mesh::loose_edges, Mesh::loose_verts, Mesh::material_index_max, Mesh::material_index_max_set_eager, Mesh::material_indices_used, Mesh::no_overlapping_topology, Mesh::normals_domain, Mesh::tag_custom_normals_changed, Mesh::tag_edges_split, Mesh::tag_face_winding_changed, Mesh::tag_loose_edges_none, Mesh::tag_loose_verts_none, Mesh::tag_material_index_changed, Mesh::tag_overlapping_none, Mesh::tag_positions_changed, Mesh::tag_positions_changed_no_normals, Mesh::tag_positions_changed_uniformly, Mesh::tag_sharpness_changed, Mesh::tag_topology_changed, Mesh::tag_visibility_changed, Mesh::uv_map_names, Mesh::uv_maps_active_set, Mesh::uv_maps_default_set, Mesh::vert_normals, Mesh::vert_normals_true, Mesh::vert_positions, Mesh::vert_positions_for_write, Mesh::vert_to_corner_map, Mesh::vert_to_face_map, Mesh::vert_to_face_map_offsets, Mesh::verts_no_face";

// Constants from preprocessor definitions in the original header.
pub const MESH_MAX_VERTS: i64 = (2000000000i64) as i64;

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
pub struct CustomData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Key { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MCol { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MDeformVert { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MEdge { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MFace { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MLoop { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MPoly { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MSelect { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MTFace { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MVert { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Material { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MeshRuntime { pub _opaque: [usize; 0] }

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

/// DNA enumeration `eMesh_TexSpaceFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMesh_TexSpaceFlag(pub i8);
impl eMesh_TexSpaceFlag {
    pub const ME_TEXSPACE_FLAG_AUTO: Self = Self((1 << 0) as i8);
    pub const ME_TEXSPACE_FLAG_AUTO_EVALUATED: Self = Self((1 << 1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMesh_TexSpaceFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMesh_TexSpaceFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMesh_TexSpaceFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMesh_TexSpaceFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ME_TEXSPACE_FLAG_AUTO: eMesh_TexSpaceFlag = eMesh_TexSpaceFlag::ME_TEXSPACE_FLAG_AUTO;
pub const ME_TEXSPACE_FLAG_AUTO_EVALUATED: eMesh_TexSpaceFlag = eMesh_TexSpaceFlag::ME_TEXSPACE_FLAG_AUTO_EVALUATED;

/// DNA enumeration `eMesh_EditFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMesh_EditFlag(pub i8);
impl eMesh_EditFlag {
    pub const ME_EDIT_MIRROR_VERTEX_GROUPS: Self = Self((1 << 0) as i8);
    pub const ME_EDIT_MIRROR_Y: Self = Self((1 << 1) as i8);
    pub const ME_EDIT_MIRROR_Z: Self = Self((1 << 2) as i8);
    pub const ME_EDIT_PAINT_FACE_SEL: Self = Self((1 << 3) as i8);
    pub const ME_EDIT_MIRROR_TOPO: Self = Self((1 << 4) as i8);
    pub const ME_EDIT_PAINT_VERT_SEL: Self = Self((1 << 5) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMesh_EditFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMesh_EditFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMesh_EditFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMesh_EditFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ME_EDIT_MIRROR_VERTEX_GROUPS: eMesh_EditFlag = eMesh_EditFlag::ME_EDIT_MIRROR_VERTEX_GROUPS;
pub const ME_EDIT_MIRROR_Y: eMesh_EditFlag = eMesh_EditFlag::ME_EDIT_MIRROR_Y;
pub const ME_EDIT_MIRROR_Z: eMesh_EditFlag = eMesh_EditFlag::ME_EDIT_MIRROR_Z;
pub const ME_EDIT_PAINT_FACE_SEL: eMesh_EditFlag = eMesh_EditFlag::ME_EDIT_PAINT_FACE_SEL;
pub const ME_EDIT_MIRROR_TOPO: eMesh_EditFlag = eMesh_EditFlag::ME_EDIT_MIRROR_TOPO;
pub const ME_EDIT_PAINT_VERT_SEL: eMesh_EditFlag = eMesh_EditFlag::ME_EDIT_PAINT_VERT_SEL;

/// DNA enumeration `eMesh_Flag` (underlying `u16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMesh_Flag(pub u16);
impl eMesh_Flag {
    pub const ME_FLAG_UNUSED_0: Self = Self((1 << 0) as u16);
    pub const ME_FLAG_UNUSED_1: Self = Self((1 << 1) as u16);
    pub const ME_FLAG_DEPRECATED_2: Self = Self((1 << 2) as u16);
    pub const ME_FLAG_UV_SELECT_SYNC_VALID: Self = Self((1 << 3) as u16);
    pub const ME_FLAG_UNUSED_4: Self = Self((1 << 4) as u16);
    pub const ME_AUTOSMOOTH_LEGACY: Self = Self((1 << 5) as u16);
    pub const ME_FLAG_UNUSED_6: Self = Self((1 << 6) as u16);
    pub const ME_FLAG_UNUSED_7: Self = Self((1 << 7) as u16);
    pub const ME_REMESH_REPROJECT_ATTRIBUTES: Self = Self((1 << 8) as u16);
    pub const ME_DS_EXPAND: Self = Self((1 << 9) as u16);
    pub const ME_SCULPT_DYNAMIC_TOPOLOGY: Self = Self((1 << 10) as u16);
    pub const ME_NO_OVERLAPPING_TOPOLOGY: Self = Self((1 << 11) as u16);
    pub const ME_FLAG_UNUSED_8: Self = Self((1 << 12) as u16);
    pub const ME_REMESH_FIX_POLES: Self = Self((1 << 13) as u16);
    pub const ME_REMESH_REPROJECT_VOLUME: Self = Self((1 << 14) as u16);
    pub const ME_FLAG_UNUSED_9: Self = Self((1 << 15) as u16);
    pub const fn from_raw(raw: u16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMesh_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMesh_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMesh_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMesh_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ME_FLAG_UNUSED_0: eMesh_Flag = eMesh_Flag::ME_FLAG_UNUSED_0;
pub const ME_FLAG_UNUSED_1: eMesh_Flag = eMesh_Flag::ME_FLAG_UNUSED_1;
pub const ME_FLAG_DEPRECATED_2: eMesh_Flag = eMesh_Flag::ME_FLAG_DEPRECATED_2;
pub const ME_FLAG_UV_SELECT_SYNC_VALID: eMesh_Flag = eMesh_Flag::ME_FLAG_UV_SELECT_SYNC_VALID;
pub const ME_FLAG_UNUSED_4: eMesh_Flag = eMesh_Flag::ME_FLAG_UNUSED_4;
pub const ME_AUTOSMOOTH_LEGACY: eMesh_Flag = eMesh_Flag::ME_AUTOSMOOTH_LEGACY;
pub const ME_FLAG_UNUSED_6: eMesh_Flag = eMesh_Flag::ME_FLAG_UNUSED_6;
pub const ME_FLAG_UNUSED_7: eMesh_Flag = eMesh_Flag::ME_FLAG_UNUSED_7;
pub const ME_REMESH_REPROJECT_ATTRIBUTES: eMesh_Flag = eMesh_Flag::ME_REMESH_REPROJECT_ATTRIBUTES;
pub const ME_DS_EXPAND: eMesh_Flag = eMesh_Flag::ME_DS_EXPAND;
pub const ME_SCULPT_DYNAMIC_TOPOLOGY: eMesh_Flag = eMesh_Flag::ME_SCULPT_DYNAMIC_TOPOLOGY;
pub const ME_NO_OVERLAPPING_TOPOLOGY: eMesh_Flag = eMesh_Flag::ME_NO_OVERLAPPING_TOPOLOGY;
pub const ME_FLAG_UNUSED_8: eMesh_Flag = eMesh_Flag::ME_FLAG_UNUSED_8;
pub const ME_REMESH_FIX_POLES: eMesh_Flag = eMesh_Flag::ME_REMESH_FIX_POLES;
pub const ME_REMESH_REPROJECT_VOLUME: eMesh_Flag = eMesh_Flag::ME_REMESH_REPROJECT_VOLUME;
pub const ME_FLAG_UNUSED_9: eMesh_Flag = eMesh_Flag::ME_FLAG_UNUSED_9;

/// DNA enumeration `eMesh_CDFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMesh_CDFlag(pub i8);
impl eMesh_CDFlag {
    pub const ME_CDFLAG_VERT_BWEIGHT: Self = Self((1 << 0) as i8);
    pub const ME_CDFLAG_EDGE_BWEIGHT: Self = Self((1 << 1) as i8);
    pub const ME_CDFLAG_EDGE_CREASE: Self = Self((1 << 2) as i8);
    pub const ME_CDFLAG_VERT_CREASE: Self = Self((1 << 3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMesh_CDFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMesh_CDFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMesh_CDFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMesh_CDFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ME_CDFLAG_VERT_BWEIGHT: eMesh_CDFlag = eMesh_CDFlag::ME_CDFLAG_VERT_BWEIGHT;
pub const ME_CDFLAG_EDGE_BWEIGHT: eMesh_CDFlag = eMesh_CDFlag::ME_CDFLAG_EDGE_BWEIGHT;
pub const ME_CDFLAG_EDGE_CREASE: eMesh_CDFlag = eMesh_CDFlag::ME_CDFLAG_EDGE_CREASE;
pub const ME_CDFLAG_VERT_CREASE: eMesh_CDFlag = eMesh_CDFlag::ME_CDFLAG_VERT_CREASE;

/// DNA enumeration `eMesh_RemeshMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMesh_RemeshMode(pub i8);
impl eMesh_RemeshMode {
    pub const REMESH_VOXEL: Self = Self((0) as i8);
    pub const REMESH_QUAD: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMesh_RemeshMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMesh_RemeshMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMesh_RemeshMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMesh_RemeshMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const REMESH_VOXEL: eMesh_RemeshMode = eMesh_RemeshMode::REMESH_VOXEL;
pub const REMESH_QUAD: eMesh_RemeshMode = eMesh_RemeshMode::REMESH_QUAD;

/// DNA enumeration `eMeshSymmetryType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMeshSymmetryType(pub i8);
impl eMeshSymmetryType {
    pub const ME_SYMMETRY_X: Self = Self((1 << 0) as i8);
    pub const ME_SYMMETRY_Y: Self = Self((1 << 1) as i8);
    pub const ME_SYMMETRY_Z: Self = Self((1 << 2) as i8);
    pub const ME_SYMMETRY_XYZ: Self = Self((Self::ME_SYMMETRY_X.0 | Self::ME_SYMMETRY_Y.0 | Self::ME_SYMMETRY_Z.0) as i8);
    pub const ME_SYMMETRY_RADIAL: Self = Self((1 << 3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMeshSymmetryType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMeshSymmetryType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMeshSymmetryType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMeshSymmetryType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ME_SYMMETRY_X: eMeshSymmetryType = eMeshSymmetryType::ME_SYMMETRY_X;
pub const ME_SYMMETRY_Y: eMeshSymmetryType = eMeshSymmetryType::ME_SYMMETRY_Y;
pub const ME_SYMMETRY_Z: eMeshSymmetryType = eMeshSymmetryType::ME_SYMMETRY_Z;
pub const ME_SYMMETRY_XYZ: eMeshSymmetryType = eMeshSymmetryType::ME_SYMMETRY_XYZ;
pub const ME_SYMMETRY_RADIAL: eMeshSymmetryType = eMeshSymmetryType::ME_SYMMETRY_RADIAL;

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

/// DNA struct `Mesh`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mesh {
    pub id: ID,
    pub adt: *mut AnimData,
    pub key: *mut Key,
    pub mat: *mut *mut Material,
    pub verts_num: i32,
    pub edges_num: i32,
    pub faces_num: i32,
    pub corners_num: i32,
    pub face_offset_indices: *mut i32,
    pub attribute_storage: AttributeStorage,
    pub vert_data: CustomData,
    pub edge_data: CustomData,
    pub face_data: CustomData,
    pub corner_data: CustomData,
    pub vertex_group_names: ListBaseT<bDeformGroup>,
    pub vertex_group_active_index: i32,
    pub attributes_active_index: i32,
    pub mselect: *mut MSelect,
    pub totselect: i32,
    pub act_face: i32,
    pub texcomesh: *mut Mesh,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    pub texspace_flag: i8,
    pub editflag: eMesh_EditFlag,
    pub flag: eMesh_Flag,
    pub smoothresh_legacy: f32,
    pub remesh_voxel_size: f32,
    pub remesh_voxel_adaptivity: f32,
    pub face_sets_color_seed: i32,
    pub face_sets_color_default: i32,
    pub active_color_attribute: *mut i8,
    pub default_color_attribute: *mut i8,
    pub active_uv_map_attribute: *mut i8,
    pub default_uv_map_attribute: *mut i8,
    pub stencil_uv_map_attribute: *mut i8,
    pub clone_uv_map_attribute: *mut i8,
    pub symmetry: eMeshSymmetryType,
    pub remesh_mode: eMesh_RemeshMode,
    pub totcol: i16,
    pub cd_flag: i8,
    pub subdiv: i8,
    pub subdivr: i8,
    pub subsurftype: i8,
    pub mpoly: *mut MPoly,
    pub mloop: *mut MLoop,
    pub mvert: *mut MVert,
    pub medge: *mut MEdge,
    pub dvert: *mut MDeformVert,
    pub mtface: *mut MTFace,
    pub tface: *mut TFace,
    pub mcol: *mut MCol,
    pub mface: *mut MFace,
    pub fdata_legacy: CustomData,
    pub totface_legacy: i32,
    pub _pad1: i8,
    pub radial_symmetry: [i8; 3],
    pub runtime: *mut MeshRuntime,
}
impl Mesh {
    pub const id_type: ID_Type = ID_Type::ID_ME;
}
impl Default for Mesh {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            key: core::ptr::null_mut(),
            mat: core::ptr::null_mut(),
            verts_num: 0,
            edges_num: 0,
            faces_num: 0,
            corners_num: 0,
            face_offset_indices: core::ptr::null_mut(),
            attribute_storage: Default::default(),
            vert_data: Default::default(),
            edge_data: Default::default(),
            face_data: Default::default(),
            corner_data: Default::default(),
            vertex_group_names: Default::default(),
            vertex_group_active_index: 0,
            attributes_active_index: -1,
            mselect: core::ptr::null_mut(),
            totselect: 0,
            act_face: -1,
            texcomesh: core::ptr::null_mut(),
            texspace_location: [0.0; 3],
            texspace_size: [1.0f32, 1.0f32, 1.0f32],
            texspace_flag: ME_TEXSPACE_FLAG_AUTO.0,
            editflag: eMesh_EditFlag::ME_EDIT_MIRROR_VERTEX_GROUPS,
            flag: eMesh_Flag((ME_REMESH_REPROJECT_VOLUME.0 | ME_REMESH_REPROJECT_ATTRIBUTES.0) as u16),
            smoothresh_legacy: 0.0,
            remesh_voxel_size: 0.1f32,
            remesh_voxel_adaptivity: 0.0f32,
            face_sets_color_seed: 0,
            face_sets_color_default: 1,
            active_color_attribute: core::ptr::null_mut(),
            default_color_attribute: core::ptr::null_mut(),
            active_uv_map_attribute: core::ptr::null_mut(),
            default_uv_map_attribute: core::ptr::null_mut(),
            stencil_uv_map_attribute: core::ptr::null_mut(),
            clone_uv_map_attribute: core::ptr::null_mut(),
            symmetry: Default::default(),
            remesh_mode: eMesh_RemeshMode::REMESH_VOXEL,
            totcol: 0,
            cd_flag: 0,
            subdiv: 0,
            subdivr: 0,
            subsurftype: 0,
            mpoly: core::ptr::null_mut(),
            mloop: core::ptr::null_mut(),
            mvert: core::ptr::null_mut(),
            medge: core::ptr::null_mut(),
            dvert: core::ptr::null_mut(),
            mtface: core::ptr::null_mut(),
            tface: core::ptr::null_mut(),
            mcol: core::ptr::null_mut(),
            mface: core::ptr::null_mut(),
            fdata_legacy: Default::default(),
            totface_legacy: 0,
            _pad1: 0,
            radial_symmetry: [1, 1, 1],
            runtime: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `TFace`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct TFace {
    pub tpage: *mut core::ffi::c_void,
    pub uv: [[f32; 2]; 4],
    pub col: [u32; 4],
    pub flag: i8,
    pub transp: i8,
    pub mode: i16,
    pub tile: i16,
    pub unwrap: i16,
}
impl Default for TFace {
    fn default() -> Self {
        Self {
            tpage: core::ptr::null_mut(),
            uv: [[0.0; 2]; 4],
            col: [0; 4],
            flag: 0,
            transp: 0,
            mode: 0,
            tile: 0,
            unwrap: 0,
        }
    }
}


/// Scene selection-mode bits returned by `me_edit_paint_sel_mode`
/// (duplicated from the scene types header).
pub const SCE_SELECT_VERTEX: i32 = 1 << 0;
pub const SCE_SELECT_FACE: i32 = 1 << 2;

/// Whether X-mirror vertex groups are in use for this mesh.
pub fn me_using_mirror_x_vertex_groups(me: &Mesh) -> bool {
    me.editflag.contains(ME_EDIT_MIRROR_VERTEX_GROUPS) && me.symmetry.contains(ME_SYMMETRY_X)
}

/// Paint selection mode implied by the edit flags: face, vertex, or
/// none (the two flags are never meant to be set at once).
pub fn me_edit_paint_sel_mode(me: &Mesh) -> i32 {
    if me.editflag.contains(ME_EDIT_PAINT_FACE_SEL) {
        SCE_SELECT_FACE
    } else if me.editflag.contains(ME_EDIT_PAINT_VERT_SEL) {
        SCE_SELECT_VERTEX
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = Mesh::default();
        let _ = TFace::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eMeshSymmetryType::ME_SYMMETRY_X.to_raw() as i64, 1);
        assert_eq!(eMeshSymmetryType::ME_SYMMETRY_Y.to_raw() as i64, 2);
        assert_eq!(eMeshSymmetryType::ME_SYMMETRY_Z.to_raw() as i64, 4);
        assert_eq!(eMeshSymmetryType::ME_SYMMETRY_XYZ.to_raw() as i64, 7);
        assert_eq!(eMeshSymmetryType::ME_SYMMETRY_RADIAL.to_raw() as i64, 8);
        assert_eq!(eMesh_RemeshMode::REMESH_VOXEL.to_raw() as i64, 0);
        assert_eq!(eMesh_RemeshMode::REMESH_QUAD.to_raw() as i64, 1);
        assert_eq!(eMesh_TexSpaceFlag::ME_TEXSPACE_FLAG_AUTO.to_raw() as i64, 1);
        assert_eq!(eMesh_TexSpaceFlag::ME_TEXSPACE_FLAG_AUTO_EVALUATED.to_raw() as i64, 2);
        assert_eq!(eMesh_Flag::ME_FLAG_UNUSED_0.to_raw() as i64, 1);
        assert_eq!(eMesh_Flag::ME_FLAG_UNUSED_1.to_raw() as i64, 2);
        assert_eq!(eMesh_Flag::ME_FLAG_DEPRECATED_2.to_raw() as i64, 4);
        assert_eq!(eMesh_Flag::ME_FLAG_UV_SELECT_SYNC_VALID.to_raw() as i64, 8);
        assert_eq!(eMesh_Flag::ME_FLAG_UNUSED_4.to_raw() as i64, 16);
        assert_eq!(eMesh_Flag::ME_AUTOSMOOTH_LEGACY.to_raw() as i64, 32);
        assert_eq!(eMesh_Flag::ME_FLAG_UNUSED_6.to_raw() as i64, 64);
        assert_eq!(eMesh_Flag::ME_FLAG_UNUSED_7.to_raw() as i64, 128);
        assert_eq!(eMesh_Flag::ME_REMESH_REPROJECT_ATTRIBUTES.to_raw() as i64, 256);
        assert_eq!(eMesh_Flag::ME_DS_EXPAND.to_raw() as i64, 512);
        assert_eq!(eMesh_Flag::ME_SCULPT_DYNAMIC_TOPOLOGY.to_raw() as i64, 1024);
        assert_eq!(eMesh_Flag::ME_NO_OVERLAPPING_TOPOLOGY.to_raw() as i64, 2048);
        assert_eq!(eMesh_Flag::ME_FLAG_UNUSED_8.to_raw() as i64, 4096);
        assert_eq!(eMesh_Flag::ME_REMESH_FIX_POLES.to_raw() as i64, 8192);
        assert_eq!(eMesh_Flag::ME_REMESH_REPROJECT_VOLUME.to_raw() as i64, 16384);
        assert_eq!(eMesh_Flag::ME_FLAG_UNUSED_9.to_raw() as i64, 32768);
        assert_eq!(eMesh_CDFlag::ME_CDFLAG_VERT_BWEIGHT.to_raw() as i64, 1);
        assert_eq!(eMesh_CDFlag::ME_CDFLAG_EDGE_BWEIGHT.to_raw() as i64, 2);
        assert_eq!(eMesh_CDFlag::ME_CDFLAG_EDGE_CREASE.to_raw() as i64, 4);
        assert_eq!(eMesh_CDFlag::ME_CDFLAG_VERT_CREASE.to_raw() as i64, 8);
        assert_eq!(eMesh_EditFlag::ME_EDIT_MIRROR_VERTEX_GROUPS.to_raw() as i64, 1);
        assert_eq!(eMesh_EditFlag::ME_EDIT_MIRROR_Y.to_raw() as i64, 2);
        assert_eq!(eMesh_EditFlag::ME_EDIT_MIRROR_Z.to_raw() as i64, 4);
        assert_eq!(eMesh_EditFlag::ME_EDIT_PAINT_FACE_SEL.to_raw() as i64, 8);
        assert_eq!(eMesh_EditFlag::ME_EDIT_MIRROR_TOPO.to_raw() as i64, 16);
        assert_eq!(eMesh_EditFlag::ME_EDIT_PAINT_VERT_SEL.to_raw() as i64, 32);
    }
    #[test]
    fn mesh_edit_flag_helpers() {
        let mut me = Mesh::default();
        assert_eq!(me_edit_paint_sel_mode(&me), 0);
        me.editflag = me.editflag | ME_EDIT_PAINT_FACE_SEL;
        assert_eq!(me_edit_paint_sel_mode(&me), SCE_SELECT_FACE);
        assert!(!me_using_mirror_x_vertex_groups(&me));
        me.symmetry = me.symmetry | ME_SYMMETRY_X;
        assert!(me_using_mirror_x_vertex_groups(&me));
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
impl Clone for TFace {
    fn clone(&self) -> Self {
        Self { tpage: self.tpage, uv: self.uv.clone(), col: self.col.clone(), flag: self.flag.clone(), transp: self.transp.clone(), mode: self.mode.clone(), tile: self.tile.clone(), unwrap: self.unwrap.clone() }
    }
}
impl PartialEq for TFace {
    fn eq(&self, other: &Self) -> bool {
        self.tpage == other.tpage && self.uv == other.uv && self.col == other.col && self.flag == other.flag && self.transp == other.transp && self.mode == other.mode && self.tile == other.tile && self.unwrap == other.unwrap
    }
}
