//! Rust port of the subdivision compute-shader binding slots.
//!
//! Every constant is a storage-buffer slot shared between the host
//! dispatch code and the GLSL compute shaders, grouped by pass.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_subdiv_defines.hh";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written";

/// Threads per compute workgroup for all subdivision passes.
pub const SUBDIV_GROUP_SIZE: u32 = 64;

/// Slot of the shared subdivision uniform/storage block.
pub const SHADER_DATA_BUF_SLOT: u32 = 0;
pub const SUBDIV_FACE_OFFSET_BUF_SLOT: u32 = 0;

// Lines pass.
pub const LINES_INPUT_EDGE_DRAW_FLAG_BUF_SLOT: u32 = 1;
pub const LINES_EXTRA_COARSE_FACE_DATA_BUF_SLOT: u32 = 2;
pub const LINES_OUTPUT_LINES_BUF_SLOT: u32 = 3;
pub const LINES_LINES_LOOSE_FLAGS: u32 = 4;

// Triangles pass.
pub const TRIS_EXTRA_COARSE_FACE_DATA_BUF_SLOT: u32 = 1;
pub const TRIS_OUTPUT_TRIS_BUF_SLOT: u32 = 2;
pub const TRIS_FACE_MAT_OFFSET: u32 = 3;

// Edge-factor pass.
pub const EDGE_FAC_POS_BUF_SLOT: u32 = 0;
pub const EDGE_FAC_EDGE_DRAW_FLAG_BUF_SLOT: u32 = 1;
pub const EDGE_FAC_POLY_OTHER_MAP_BUF_SLOT: u32 = 2;
pub const EDGE_FAC_EDGE_FAC_BUF_SLOT: u32 = 3;

// Patch evaluation pass. Several outputs share a slot because the
// variants that use them never run in the same dispatch.
pub const PATCH_EVALUATION_SOURCE_VERTEX_BUFFER_BUF_SLOT: u32 = 0;
pub const PATCH_EVALUATION_INPUT_PATCH_HANDLES_BUF_SLOT: u32 = 1;
pub const PATCH_EVALUATION_QUAD_NODES_BUF_SLOT: u32 = 2;
pub const PATCH_EVALUATION_PATCH_COORDS_BUF_SLOT: u32 = 3;
pub const PATCH_EVALUATION_INPUT_VERTEX_ORIG_INDEX_BUF_SLOT: u32 = 4;
pub const PATCH_EVALUATION_PATCH_ARRAY_BUFFER_BUF_SLOT: u32 = 5;
pub const PATCH_EVALUATION_PATCH_INDEX_BUFFER_BUF_SLOT: u32 = 6;
pub const PATCH_EVALUATION_PATCH_PARAM_BUFFER_BUF_SLOT: u32 = 7;
pub const PATCH_EVALUATION_OUTPUT_FVAR_BUF_SLOT: u32 = 8;
pub const PATCH_EVALUATION_OUTPUT_FDOTS_VERTEX_BUFFER_BUF_SLOT: u32 = 8;
pub const PATCH_EVALUATION_OUTPUT_NORMALS_BUF_SLOT: u32 = 9;
pub const PATCH_EVALUATION_OUTPUT_INDICES_BUF_SLOT: u32 = 10;
pub const PATCH_EVALUATION_EXTRA_COARSE_FACE_DATA_BUF_SLOT: u32 = 11;
pub const PATCH_EVALUATION_OUTPUT_POS_BUF_SLOT: u32 = 9;
pub const PATCH_EVALUATION_SOURCE_EXTRA_VERTEX_BUFFER_BUF_SLOT: u32 = 10;
pub const PATCH_EVALUATION_OUTPUT_ORCOS_BUF_SLOT: u32 = 11;

// Custom-data interpolation pass.
pub const CUSTOM_DATA_SOURCE_DATA_BUF_SLOT: u32 = 1;
pub const CUSTOM_DATA_FACE_PTEX_OFFSET_BUF_SLOT: u32 = 2;
pub const CUSTOM_DATA_PATCH_COORDS_BUF_SLOT: u32 = 3;
pub const CUSTOM_DATA_EXTRA_COARSE_FACE_DATA_BUF_SLOT: u32 = 4;
pub const CUSTOM_DATA_DESTINATION_DATA_BUF_SLOT: u32 = 5;

// Sculpt-data pass.
pub const SCULPT_DATA_SCULPT_MASK_BUF_SLOT: u32 = 0;
pub const SCULPT_DATA_SCULPT_FACE_SET_COLOR_BUF_SLOT: u32 = 1;
pub const SCULPT_DATA_SCULPT_DATA_BUF_SLOT: u32 = 2;

// UV stretch passes.
pub const STRETCH_ANGLE_POS_BUF_SLOT: u32 = 0;
pub const STRETCH_ANGLE_UVS_BUF_SLOT: u32 = 1;
pub const STRETCH_ANGLE_UV_STRETCHES_BUF_SLOT: u32 = 2;
pub const STRETCH_AREA_COARSE_STRETCH_AREA_BUF_SLOT: u32 = 1;
pub const STRETCH_AREA_SUBDIV_STRETCH_AREA_BUF_SLOT: u32 = 2;

// Normals accumulation pass.
pub const NORMALS_ACCUMULATE_POS_BUF_SLOT: u32 = 0;
pub const NORMALS_ACCUMULATE_FACE_ADJACENCY_OFFSETS_BUF_SLOT: u32 = 1;
pub const NORMALS_ACCUMULATE_FACE_ADJACENCY_LISTS_BUF_SLOT: u32 = 2;
pub const NORMALS_ACCUMULATE_VERTEX_LOOP_MAP_BUF_SLOT: u32 = 3;
pub const NORMALS_ACCUMULATE_NORMALS_BUF_SLOT: u32 = 4;

// Paint-overlay flag pass.
pub const PAINT_OVERLAY_EXTRA_COARSE_FACE_DATA_BUF_SLOT: u32 = 1;
pub const PAINT_OVERLAY_EXTRA_INPUT_VERT_ORIG_INDEX_SLOT: u32 = 2;
pub const PAINT_OVERLAY_OUTPUT_FLAG_SLOT: u32 = 3;

// Loop-normals pass.
pub const LOOP_NORMALS_POS_SLOT: u32 = 1;
pub const LOOP_NORMALS_EXTRA_COARSE_FACE_DATA_BUF_SLOT: u32 = 2;
pub const LOOP_NORMALS_VERT_NORMALS_BUF_SLOT: u32 = 3;
pub const LOOP_NORMALS_VERTEX_LOOP_MAP_BUF_SLOT: u32 = 4;
pub const LOOP_NORMALS_OUTPUT_LNOR_BUF_SLOT: u32 = 5;

/// One named binding, for building shader interface descriptors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindingSlot {
    pub name: &'static str,
    pub slot: u32,
}

/// Patch-evaluation bindings in slot order (shared slots listed once
/// per role, since each variant binds a different buffer there).
pub const PATCH_EVALUATION_BINDINGS: &[BindingSlot] = &[
    BindingSlot { name: "source_vertex_buffer", slot: PATCH_EVALUATION_SOURCE_VERTEX_BUFFER_BUF_SLOT },
    BindingSlot { name: "input_patch_handles", slot: PATCH_EVALUATION_INPUT_PATCH_HANDLES_BUF_SLOT },
    BindingSlot { name: "quad_nodes", slot: PATCH_EVALUATION_QUAD_NODES_BUF_SLOT },
    BindingSlot { name: "patch_coords", slot: PATCH_EVALUATION_PATCH_COORDS_BUF_SLOT },
    BindingSlot { name: "input_vertex_orig_index", slot: PATCH_EVALUATION_INPUT_VERTEX_ORIG_INDEX_BUF_SLOT },
    BindingSlot { name: "patch_array_buffer", slot: PATCH_EVALUATION_PATCH_ARRAY_BUFFER_BUF_SLOT },
    BindingSlot { name: "patch_index_buffer", slot: PATCH_EVALUATION_PATCH_INDEX_BUFFER_BUF_SLOT },
    BindingSlot { name: "patch_param_buffer", slot: PATCH_EVALUATION_PATCH_PARAM_BUFFER_BUF_SLOT },
    BindingSlot { name: "output_fvar", slot: PATCH_EVALUATION_OUTPUT_FVAR_BUF_SLOT },
    BindingSlot { name: "output_normals", slot: PATCH_EVALUATION_OUTPUT_NORMALS_BUF_SLOT },
    BindingSlot { name: "output_indices", slot: PATCH_EVALUATION_OUTPUT_INDICES_BUF_SLOT },
    BindingSlot { name: "extra_coarse_face_data", slot: PATCH_EVALUATION_EXTRA_COARSE_FACE_DATA_BUF_SLOT },
];

/// Workgroups needed to cover `elements` at the shared group size.
pub fn subdiv_dispatch_groups(elements: u32) -> u32 {
    elements.div_ceil(SUBDIV_GROUP_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_values_match_header() {
        assert_eq!(SUBDIV_GROUP_SIZE, 64);
        assert_eq!(LINES_OUTPUT_LINES_BUF_SLOT, 3);
        assert_eq!(PATCH_EVALUATION_OUTPUT_ORCOS_BUF_SLOT, 11);
        assert_eq!(LOOP_NORMALS_OUTPUT_LNOR_BUF_SLOT, 5);
        // Intentional aliasing between pass variants.
        assert_eq!(PATCH_EVALUATION_OUTPUT_FVAR_BUF_SLOT, PATCH_EVALUATION_OUTPUT_FDOTS_VERTEX_BUFFER_BUF_SLOT);
    }

    #[test]
    fn dispatch_rounds_up() {
        assert_eq!(subdiv_dispatch_groups(0), 0);
        assert_eq!(subdiv_dispatch_groups(1), 1);
        assert_eq!(subdiv_dispatch_groups(64), 1);
        assert_eq!(subdiv_dispatch_groups(65), 2);
    }
}
