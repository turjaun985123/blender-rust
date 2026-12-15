//! ASCII STL reader interface with the format grammar.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/importer/stl_import_ascii_reader.hh";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: Mesh modeled as a stand-in record";

/// ASCII STL grammar:
/// solid name
///   facet normal ni nj nk
///     outer loop
///       vertex v1x v1y v1z
///       vertex v2x v2y v2z
///       vertex v3x v3y v3z
///     endloop
///   endfacet
/// endsolid name
pub const ASCII_GRAMMAR_TOKENS: &[&str] = &[
    "solid", "facet", "normal", "outer", "loop", "vertex",
    "endloop", "endfacet", "endsolid",
];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub face_offsets: Vec<i32>,
    pub loop_normals: Vec<[f32; 3]>,
}
