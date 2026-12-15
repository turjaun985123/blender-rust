// Rust port of the host/shader shared subdivision records.
//
// Layouts follow the `[[host_shared]]` structs: `bool32` fields are
// 32-bit, and padding fields are kept so sizes match the GPU blocks.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_subdiv_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written";

/// Uniform block driving every subdivision compute pass.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct DrwSubdivUboStorage {
    /// Where source and destination data start inside their buffers.
    pub src_offset: i32,
    pub dst_offset: i32,
    /// Patch-map parameters.
    pub min_patch_face: i32,
    pub max_patch_face: i32,
    pub max_depth: i32,
    pub patches_are_triangular: u32,
    /// Coarse topology.
    pub coarse_face_count: i32,
    pub edge_loose_offset: u32,
    /// Refined topology.
    pub num_subdiv_loops: u32,
    /// The sculpt mask layer may be absent.
    pub has_sculpt_mask: u32,
    /// Bit masks selecting fields of the extra coarse-face data.
    pub coarse_face_select_mask: u32,
    pub coarse_face_smooth_mask: u32,
    pub coarse_face_active_mask: u32,
    pub coarse_face_hidden_mask: u32,
    pub coarse_face_loopstart_mask: u32,
    /// Elements to process; dispatches are fixed-size, so shaders
    /// early-out past this count.
    pub total_dispatch_size: u32,
    pub is_edit_mode: u32,
    pub use_hide: u32,
    pub _pad3: i32,
    pub _pad4: i32,
}

impl DrwSubdivUboStorage {
    pub fn patches_are_triangular(&self) -> bool {
        self.patches_are_triangular != 0
    }
    pub fn set_patches_are_triangular(&mut self, value: bool) {
        self.patches_are_triangular = u32::from(value);
    }
    pub fn has_sculpt_mask(&self) -> bool {
        self.has_sculpt_mask != 0
    }
    pub fn is_edit_mode(&self) -> bool {
        self.is_edit_mode != 0
    }
    pub fn use_hide(&self) -> bool {
        self.use_hide != 0
    }
    /// Whether a dispatch thread index is inside the work range.
    pub fn thread_in_range(&self, index: u32) -> bool {
        index < self.total_dispatch_size
    }
}

/// Per-vertex sculpt data written by the sculpt-data pass.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SculptData {
    pub face_set_color: u32,
    pub mask: f32,
}

/// Per-corner UV stretch angles for the edit-UV overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct UvStretchAngle {
    pub angle: f32,
    pub uv_angle0: f32,
    pub uv_angle1: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Normal {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Normal {
    pub fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn normalized(&self) -> Self {
        let len = self.length();
        if len == 0.0 {
            return *self;
        }
        Self { x: self.x / len, y: self.y / len, z: self.z / len }
    }
}

/// Patch coordinate with the UV packed into one word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct BlenderPatchCoord {
    pub patch_index: i32,
    pub encoded_uv: u32,
}

/// Address of one patch inside the OpenSubdiv patch tables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct PatchHandle {
    pub array_index: i32,
    pub patch_index: i32,
    pub vertex_index: i32,
}

/// Patch address plus parametric coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct PatchCoord {
    pub array_index: i32,
    pub patch_index: i32,
    pub vertex_index: i32,
    pub u: f32,
    pub v: f32,
}

/// One quadtree node of the patch map: four child indices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct QuadNode {
    pub child: [u32; 4],
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn shared_layout_sizes() {
        // Upstream `DRWSubdivUboStorage` has exactly 20 32-bit fields
        // (src_offset through _pad4), so 20 * 4 = 80 bytes.
        assert_eq!(size_of::<DrwSubdivUboStorage>(), 20 * 4);
        assert_eq!(size_of::<SculptData>(), 8);
        assert_eq!(size_of::<UvStretchAngle>(), 12);
        assert_eq!(size_of::<Position>(), 12);
        assert_eq!(size_of::<BlenderPatchCoord>(), 8);
        assert_eq!(size_of::<PatchHandle>(), 12);
        assert_eq!(size_of::<PatchCoord>(), 20);
        assert_eq!(size_of::<QuadNode>(), 16);
    }

    #[test]
    fn bool32_accessors_and_range() {
        let mut ubo = DrwSubdivUboStorage { total_dispatch_size: 10, ..Default::default() };
        assert!(!ubo.patches_are_triangular());
        ubo.set_patches_are_triangular(true);
        assert!(ubo.patches_are_triangular());
        assert!(ubo.thread_in_range(9));
        assert!(!ubo.thread_in_range(10));
    }
}
