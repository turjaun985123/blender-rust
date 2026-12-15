// STL writer: solid/endsolid ASCII framing, binary header with placeholder triangle count patched on close.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/exporter/stl_export_writer.cc";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written-partial: file I/O modeled over an in-memory buffer with identical bytes";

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
    filepath: String,
    ascii: bool,
    tris_num: u32,
    buffer: Vec<u8>,
    closed: bool,
}
impl FileWriter {
    pub fn new(filepath: &str, ascii: bool) -> Result<Self, String> {
        if filepath.is_empty() {
            return Err("STL export: failed to open file".to_string());
        }
        let mut writer = Self { filepath: filepath.to_string(), ascii,
                                tris_num: 0, buffer: Vec::new(), closed: false };
        if ascii {
            writer.buffer.extend_from_slice(b"solid \n");
        } else {
            writer.buffer.extend([0u8; BINARY_HEADER_SIZE]);
            // Placeholder triangle count, patched on close.
            writer.buffer.extend(0u32.to_le_bytes());
        }
        Ok(writer)
    }
    pub fn write_triangle(&mut self, data: &PackedTriangle) {
        self.tris_num += 1;
        if self.ascii {
            let fmt = |v: [f32; 3]| format!("{} {} {}", v[0], v[1], v[2]);
            let text = format!(
                "facet normal {}\n outer loop\n  vertex {}\n  vertex {}\n  vertex {}\n endloop\nendfacet\n",
                fmt(data.normal), fmt(data.vertices[0]),
                fmt(data.vertices[1]), fmt(data.vertices[2]));
            self.buffer.extend_from_slice(text.as_bytes());
        } else {
            self.buffer.extend(data.to_bytes());
        }
    }
    pub fn close(&mut self) {
        if self.closed { return; }
        self.closed = true;
        if self.ascii {
            self.buffer.extend_from_slice(b"endsolid \n");
        } else {
            let count = self.tris_num.to_le_bytes();
            self.buffer[BINARY_HEADER_SIZE..BINARY_HEADER_SIZE + 4]
                .copy_from_slice(&count);
        }
    }
    pub fn into_bytes(mut self) -> Vec<u8> {
        self.close();
        std::mem::take(&mut self.buffer)
    }
    pub fn tris_num(&self) -> u32 { self.tris_num }
    pub fn filepath(&self) -> &str { &self.filepath }
}
impl Drop for FileWriter {
    fn drop(&mut self) { self.close(); }
}
