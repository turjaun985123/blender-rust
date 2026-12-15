//! Binary STL reader interface with the 80+4+50n byte layout.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/importer/stl_import_binary_reader.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: FILE/Mesh modeled as byte slices and a stand-in record";

/// Binary STL layout:
/// - UINT8[80] header, UINT32 triangle count, then per triangle (50 bytes):
/// - REAL32[3] normal, REAL32[3] x3 vertices, UINT16 attribute byte count.
pub const BINARY_HEADER_SIZE: usize = 80;
pub const BINARY_COUNT_SIZE: usize = 4;
pub const BINARY_TRIANGLE_SIZE: usize = 50;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub face_offsets: Vec<i32>,
    pub loop_normals: Vec<[f32; 3]>,
}
