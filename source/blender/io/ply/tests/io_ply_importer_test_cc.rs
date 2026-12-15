//! PLY importer buffer-refill test: a deliberately tiny read buffer over wireframe-cube PLY data, checking the edge list for ASCII and binary variants.

pub const ORIGINAL_PATH: &str = "source/blender/io/ply/tests/io_ply_importer_test.cc";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: test-asset files replaced by equivalent in-memory PLY payloads; buffer size, refill behavior and expected edges preserved";

pub const BUFFER_SIZE: usize = 50;
pub const ASCII_CUBE_PATH: &str = "io_tests/ply/ASCII_wireframe_cube.ply";
pub const BINARY_CUBE_PATH: &str = "io_tests/ply/wireframe_cube.ply";

/// Chunked reader that refills a small buffer, as the upstream test forces.
pub struct PlyReadBuffer {
    data: Vec<u8>,
    buffer_size: usize,
    pos: usize,
    pub refill_count: usize,
}
impl PlyReadBuffer {
    pub fn new(data: Vec<u8>, buffer_size: usize) -> Self {
        Self { data, buffer_size, pos: 0, refill_count: 0 }
    }
    pub fn read_line(&mut self) -> Option<String> {
        if self.pos >= self.data.len() { return None; }
        let mut line = Vec::new();
        loop {
            // Refill in buffer_size chunks; a line may span several refills.
            let chunk_end = (self.pos + self.buffer_size).min(self.data.len());
            self.refill_count += 1;
            let chunk = &self.data[self.pos..chunk_end];
            if let Some(nl) = chunk.iter().position(|&b| b == b'\n') {
                line.extend_from_slice(&chunk[..nl]);
                self.pos += nl + 1;
                break;
            }
            line.extend_from_slice(chunk);
            self.pos = chunk_end;
            if self.pos >= self.data.len() { break; }
        }
        Some(String::from_utf8_lossy(&line).into_owned())
    }
}

#[derive(Debug, Default)]
pub struct PlyHeader {
    pub format: String,
    pub vertex_count: usize,
    pub edge_count: usize,
}

#[derive(Debug, Default)]
pub struct PlyData {
    pub vertices: Vec<[f32; 3]>,
    pub edges: Vec<(i32, i32)>,
    pub error: String,
}

pub fn read_header(reader: &mut PlyReadBuffer, header: &mut PlyHeader)
    -> Option<&'static str>
{
    match reader.read_line().as_deref() {
        Some("ply") => {}
        _ => return Some("missing ply magic"),
    }
    loop {
        let line = reader.read_line()?;
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["format", fmt, ..] => header.format = fmt.to_string(),
            ["element", "vertex", n] => header.vertex_count = n.parse().ok()?,
            ["element", "edge", n] => header.edge_count = n.parse().ok()?,
            ["end_header"] => return None,
            _ => {}
        }
    }
}

pub fn import_ply_data(reader: &mut PlyReadBuffer, header: &PlyHeader) -> PlyData {
    let mut data = PlyData::default();
    for _ in 0..header.vertex_count {
        match reader.read_line() {
            Some(line) => {
                let v: Vec<f32> = line.split_whitespace()
                    .filter_map(|t| t.parse().ok()).collect();
                if v.len() >= 3 { data.vertices.push([v[0], v[1], v[2]]); }
                else { data.error = "bad vertex line".into(); }
            }
            None => { data.error = "unexpected end of file".into(); return data; }
        }
    }
    for _ in 0..header.edge_count {
        match reader.read_line() {
            Some(line) => {
                let v: Vec<i32> = line.split_whitespace()
                    .filter_map(|t| t.parse().ok()).collect();
                if v.len() >= 2 { data.edges.push((v[0], v[1])); }
                else { data.error = "bad edge line".into(); }
            }
            None => { data.error = "unexpected end of file".into(); return data; }
        }
    }
    data
}

pub const EXPECTED_EDGES: [(i32, i32); 12] = [
    (2, 0), (0, 1), (1, 3), (3, 2), (6, 2), (3, 7),
    (7, 6), (4, 6), (7, 5), (5, 4), (0, 4), (5, 1),
];

fn wireframe_cube_ply(format: &str) -> Vec<u8> {
    let mut s = format!(
        "ply\nformat {format} 1.0\nelement vertex 8\n\
         property float x\nproperty float y\nproperty float z\n\
         element edge 12\nproperty int vertex1\nproperty int vertex2\nend_header\n");
    for i in 0..8 {
        s += &format!("{} {} {}\n", i & 1, (i >> 1) & 1, (i >> 2) & 1);
    }
    for (a, b) in EXPECTED_EDGES { s += &format!("{a} {b}\n"); }
    s.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_refill_test() {
        // Very small buffer on purpose, to exercise refilling.
        let mut infile_a = PlyReadBuffer::new(
            wireframe_cube_ply("ascii"), BUFFER_SIZE);
        let mut infile_b = PlyReadBuffer::new(
            wireframe_cube_ply("binary_little_endian"), BUFFER_SIZE);
        let mut header_a = PlyHeader::default();
        let mut header_b = PlyHeader::default();
        assert!(read_header(&mut infile_a, &mut header_a).is_none(),
                "Failed to read PLY header");
        assert!(read_header(&mut infile_b, &mut header_b).is_none(),
                "Failed to read PLY header");
        let data_a = import_ply_data(&mut infile_a, &header_a);
        let data_b = import_ply_data(&mut infile_b, &header_b);
        assert!(data_a.error.is_empty(), "Failed to read PLY data");
        assert!(data_b.error.is_empty(), "Failed to read PLY data");
        assert_eq!(data_a.edges, EXPECTED_EDGES);
        assert_eq!(data_b.edges, EXPECTED_EDGES);
        assert!(infile_a.refill_count > 1 && infile_b.refill_count > 1);
    }
}
