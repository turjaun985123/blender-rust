//! STL file writer interface: ASCII or binary triangle sink.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/exporter/stl_export_writer.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: FILE modeled as an in-memory byte buffer";

/// One binary STL triangle record: normal, three vertices, attribute count.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PackedTriangle {
    pub normal: [f32; 3],
    pub vertices: [[f32; 3]; 3],
    pub attribute_byte_count: u16,
}
pub const BINARY_HEADER_SIZE: usize = 80;
pub const BINARY_STRIDE: usize = 50; // 12 + 12*3 + 2

impl PackedTriangle {
    pub fn to_bytes(&self) -> [u8; BINARY_STRIDE] {
        let mut out = [0u8; BINARY_STRIDE];
        let mut offset = 0;
        let mut put = |out: &mut [u8; BINARY_STRIDE], v: [f32; 3]| {
            for c in v {
                out[offset..offset + 4].copy_from_slice(&c.to_le_bytes());
                offset += 4;
            }
        };
        put(&mut out, self.normal);
        for v in self.vertices { put(&mut out, v); }
        out[48..50].copy_from_slice(&self.attribute_byte_count.to_le_bytes());
        out
    }
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < BINARY_STRIDE { return None; }
        let f32_at = |o: usize| f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
        let vec_at = |o: usize| [f32_at(o), f32_at(o + 4), f32_at(o + 8)];
        Some(Self {
            normal: vec_at(0),
            vertices: [vec_at(12), vec_at(24), vec_at(36)],
            attribute_byte_count: u16::from_le_bytes(bytes[48..50].try_into().unwrap()),
        })
    }
}

#[derive(Debug, Clone)]
pub struct FileWriter {
    pub filepath: String,
    pub ascii: bool,
    pub tris_num: u32,
    pub buffer: Vec<u8>,
}
