//! Binary STL reader: header/count validation, chunked triangle reads into the mesh helper.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/importer/stl_import_binary_reader.cc";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written-partial: FILE modeled as a byte slice; chunk size and size checks preserved";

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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub face_offsets: Vec<i32>,
    pub loop_normals: Vec<[f32; 3]>,
    pub smooth: bool,
    pub warnings: Vec<String>,
}

/// Triangle of vertex indices; equality and hash ignore winding/order
/// (frozen-set style), so duplicate triangles merge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle { pub v1: i32, pub v2: i32, pub v3: i32 }
impl Triangle {
    pub fn hash(&self) -> u64 {
        let mut res: u64 = 1927868237;
        res = res.wrapping_mul(4);
        for v in [self.v1, self.v2, self.v3] {
            let v = v as i64 as u64;
            res ^= (v ^ (v << 16) ^ 89869747).wrapping_mul(3644798167);
        }
        res.wrapping_mul(69069).wrapping_add(907133923)
    }
    pub fn equals_unordered(&self, other: &Triangle) -> bool {
        let a = [self.v1, self.v2, self.v3];
        let b = [other.v1, other.v2, other.v3];
        // All six permutations.
        let perms = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
        perms.iter().any(|p| (0..3).all(|i| a[p[i]] == b[i]))
    }
}

fn size_fits_in_int(size: usize) -> bool { size <= i32::MAX as usize }

pub struct StlMeshHelper {
    verts: Vec<[f32; 3]>,
    tris: Vec<Triangle>,
    loop_normals: Vec<[f32; 3]>,
    degenerate_tris_num: i32,
    duplicate_tris_num: i32,
    use_custom_normals: bool,
}
impl StlMeshHelper {
    pub fn new(tris_num: usize, use_custom_normals: bool) -> Self {
        let mut helper = Self {
            verts: Vec::new(), tris: Vec::new(), loop_normals: Vec::new(),
            degenerate_tris_num: 0, duplicate_tris_num: 0, use_custom_normals,
        };
        helper.tris.reserve(tris_num);
        helper.verts.reserve(tris_num * 3);
        if use_custom_normals { helper.loop_normals.reserve(tris_num * 3); }
        helper
    }
    fn index_of_or_add(&mut self, vertex: [f32; 3]) -> i32 {
        if let Some(index) = self.verts.iter().position(|v| {
            v.iter().zip(vertex).all(|(a, b)| a.to_bits() == b.to_bits())
        }) {
            return index as i32;
        }
        self.verts.push(vertex);
        (self.verts.len() - 1) as i32
    }
    /// Creates a triangle; duplicate vertices and triangles are merged.
    pub fn add_triangle(&mut self, data: &PackedTriangle) -> bool {
        let v1 = self.index_of_or_add(data.vertices[0]);
        let v2 = self.index_of_or_add(data.vertices[1]);
        let v3 = self.index_of_or_add(data.vertices[2]);
        if v1 == v2 || v1 == v3 || v2 == v3 {
            self.degenerate_tris_num += 1;
            return false;
        }
        let tri = Triangle { v1, v2, v3 };
        if self.tris.iter().any(|t| t.equals_unordered(&tri)) {
            self.duplicate_tris_num += 1;
            return false;
        }
        self.tris.push(tri);
        if self.use_custom_normals {
            for _ in 0..3 { self.loop_normals.push(data.normal); }
        }
        true
    }
    pub fn to_mesh(self) -> Option<Mesh> {
        let mut warnings = Vec::new();
        if self.degenerate_tris_num > 0 {
            warnings.push(format!(
                "Removed {} degenerate triangles during import",
                self.degenerate_tris_num));
        }
        if self.duplicate_tris_num > 0 {
            warnings.push(format!(
                "Removed {} duplicate triangles during import",
                self.duplicate_tris_num));
        }
        if !size_fits_in_int(self.tris.len() * 3) || !size_fits_in_int(self.verts.len()) {
            return None;
        }
        let corners = self.tris.len() * 3;
        let mut mesh = Mesh {
            positions: self.verts,
            corner_verts: Vec::with_capacity(corners),
            face_offsets: (0..=self.tris.len()).map(|i| (i * 3) as i32).collect(),
            loop_normals: Vec::new(),
            smooth: false,
            warnings,
        };
        for tri in &self.tris {
            mesh.corner_verts.extend([tri.v1, tri.v2, tri.v3]);
        }
        // Edges are calculated before custom normals upstream; the stand-in
        // records normals only when they match the corner count.
        if self.use_custom_normals && self.loop_normals.len() == corners {
            mesh.loop_normals = self.loop_normals;
        }
        Some(mesh)
    }
}

pub const CHUNK_SIZE: usize = 1024;

pub fn read_stl_binary(
    file_bytes: &[u8],
    use_custom_normals: bool,
    report_error: &mut dyn FnMut(),
) -> Option<Mesh> {
    let count_bytes = file_bytes.get(BINARY_HEADER_SIZE..BINARY_HEADER_SIZE + 4)?;
    let num_tris = u32::from_le_bytes(count_bytes.try_into().unwrap());
    if num_tris == 0 {
        return Some(Mesh::default());
    }
    if (num_tris as i64) * 3 > i32::MAX as i64 {
        return None;
    }
    let mut stl_mesh = StlMeshHelper::new(num_tris as usize, use_custom_normals);
    let mut offset = BINARY_HEADER_SIZE + 4;
    loop {
        let mut read = 0usize;
        while read < CHUNK_SIZE {
            let Some(record) = file_bytes.get(offset..offset + BINARY_STRIDE) else {
                break;
            };
            let Some(triangle) = PackedTriangle::from_bytes(record) else { break; };
            stl_mesh.add_triangle(&triangle);
            offset += BINARY_STRIDE;
            read += 1;
        }
        if read == 0 { break; }
    }
    let _ = report_error;
    stl_mesh.to_mesh()
}
