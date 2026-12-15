//! Mesh file IO (`fileio/iomeshes.cpp`): .obj/.bobj mesh read/write and
//! mesh-data .uni payloads (`UniMeshHeader`, mdataConvertWrite /
//! mdataReadConvert). Payloads are byte/text buffers; the gzip
//! container layer is named in STATUS.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fileio/iomeshes.cpp";
pub const ORIGINAL_LINES: u32 = 523;
pub const STATUS: &str =
    "written-partial: zlib gzip container unported; obj/bobj and mdata \
     header/payload codecs ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 { pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
/// Triangle mesh (upstream `Mesh` data shape): vertices, triangle
/// indices, optional per-vertex normals.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<[i32; 3]>,
    pub normals: Vec<Vec3>,
}
impl Mesh {
    pub fn new() -> Self { Self::default() }
    pub fn add_vertex(&mut self, v: Vec3) -> i32 {
        self.vertices.push(v);
        self.vertices.len() as i32 - 1
    }
    pub fn add_triangle(&mut self, a: i32, b: i32, c: i32) {
        self.triangles.push([a, b, c]);
    }
    pub fn append(&mut self, other: &Mesh) {
        let base = self.vertices.len() as i32;
        self.vertices.extend_from_slice(&other.vertices);
        self.normals.extend_from_slice(&other.normals);
        for t in &other.triangles {
            self.triangles.push([t[0] + base, t[1] + base, t[2] + base]);
        }
    }
}
/// Upstream `writeObjFile`: Wavefront OBJ text.
pub fn write_obj_file(mesh: &Mesh) -> String {
    let mut out = String::new();
    for v in &mesh.vertices {
        out.push_str(&format!("v {} {} {}\n", v.x, v.y, v.z));
    }
    for n in &mesh.normals {
        out.push_str(&format!("vn {} {} {}\n", n.x, n.y, n.z));
    }
    for t in &mesh.triangles {
        out.push_str(&format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1));
    }
    out
}
/// Upstream `readObjFile(name, mesh, append)`: parse v/vn/f records;
/// face tokens may carry /uv/normal suffixes, quads fan-triangulate,
/// negative indices are relative.
pub fn read_obj_file(text: &str, mesh: &mut Mesh, append: bool) -> i32 {
    let mut parsed = Mesh::new();
    let resolve = |tok: &str, count: usize| -> Option<i32> {
        let head = tok.split('/').next()?;
        let raw: i32 = head.parse().ok()?;
        if raw > 0 { Some(raw - 1) }
        else if raw < 0 { Some(count as i32 + raw) }
        else { None }
    };
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let c: Vec<Real> = parts.filter_map(|t| t.parse().ok())
                    .collect();
                if c.len() >= 3 {
                    parsed.vertices.push(Vec3::new(c[0], c[1], c[2]));
                }
            }
            Some("vn") => {
                let c: Vec<Real> = parts.filter_map(|t| t.parse().ok())
                    .collect();
                if c.len() >= 3 {
                    parsed.normals.push(Vec3::new(c[0], c[1], c[2]));
                }
            }
            Some("f") => {
                let idx: Vec<i32> = parts
                    .filter_map(|t| resolve(t, parsed.vertices.len()))
                    .collect();
                if idx.len() >= 3 {
                    for i in 1..idx.len() - 1 {
                        parsed.triangles.push([idx[0], idx[i], idx[i + 1]]);
                    }
                }
            }
            _ => {}
        }
    }
    if parsed.vertices.is_empty() { return 0; }
    if append { mesh.append(&parsed); } else { *mesh = parsed; }
    1
}
/// Upstream `writeBobjFile` / `readBobjFile`: binary OBJ — vertex and
/// triangle counts followed by f32 vertices and i32 indices.
pub fn write_bobj_file(mesh: &Mesh) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(mesh.vertices.len() as i32).to_le_bytes());
    out.extend_from_slice(&(mesh.triangles.len() as i32).to_le_bytes());
    for v in &mesh.vertices {
        for c in [v.x, v.y, v.z] {
            out.extend_from_slice(&c.to_le_bytes());
        }
    }
    for t in &mesh.triangles {
        for i in t { out.extend_from_slice(&i.to_le_bytes()); }
    }
    out
}
pub fn read_bobj_file(bytes: &[u8], mesh: &mut Mesh, append: bool) -> i32 {
    let ri = |o: usize| -> Option<i32> {
        Some(i32::from_le_bytes(bytes.get(o..o + 4)?.try_into().ok()?))
    };
    let rf = |o: usize| -> Option<Real> {
        Some(f32::from_le_bytes(bytes.get(o..o + 4)?.try_into().ok()?))
    };
    let (nv, nt) = match (ri(0), ri(4)) {
        (Some(a), Some(b)) if a >= 0 && b >= 0 => (a as usize, b as usize),
        _ => return 0,
    };
    if bytes.len() < 8 + nv * 12 + nt * 12 { return 0; }
    let mut parsed = Mesh::new();
    for i in 0..nv {
        let o = 8 + i * 12;
        parsed.vertices.push(Vec3::new(
            rf(o).unwrap_or(0.0), rf(o + 4).unwrap_or(0.0),
            rf(o + 8).unwrap_or(0.0)));
    }
    let base = 8 + nv * 12;
    for i in 0..nt {
        let o = base + i * 12;
        parsed.triangles.push([
            ri(o).unwrap_or(0), ri(o + 4).unwrap_or(0),
            ri(o + 8).unwrap_or(0)]);
    }
    if append { mesh.append(&parsed); } else { *mesh = parsed; }
    1
}
pub const STR_LEN_PDATA: usize = 256;
/// Upstream `UniMeshHeader` (v3): vertex count, solver resolution,
/// element type info, build-info string, timestamp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniMeshHeader {
    pub dim: i32,
    pub solver_dim: Vec3i,
    pub element_type: i32,
    pub bytes_per_element: i32,
    pub info: String,
    pub timestamp: u64,
}
impl UniMeshHeader {
    pub const SERIALIZED_LEN: usize = 4 * 6 + STR_LEN_PDATA + 8;
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::SERIALIZED_LEN);
        for v in [self.dim, self.solver_dim.x, self.solver_dim.y,
                  self.solver_dim.z, self.element_type,
                  self.bytes_per_element] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        let mut info = [0u8; STR_LEN_PDATA];
        let src = self.info.as_bytes();
        let n = src.len().min(STR_LEN_PDATA - 1);
        info[..n].copy_from_slice(&src[..n]);
        out.extend_from_slice(&info);
        out.extend_from_slice(&self.timestamp.to_le_bytes());
        out
    }
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < Self::SERIALIZED_LEN { return None; }
        let rd = |off: usize| i32::from_le_bytes(
            data[off..off + 4].try_into().ok()?);
        let info_raw = &data[24..24 + STR_LEN_PDATA];
        let end = info_raw.iter().position(|&b| b == 0)
            .unwrap_or(STR_LEN_PDATA);
        Some(Self {
            dim: rd(0)?,
            solver_dim: Vec3i { x: rd(4)?, y: rd(8)?, z: rd(12)? },
            element_type: rd(16)?,
            bytes_per_element: rd(20)?,
            info: String::from_utf8_lossy(&info_raw[..end]).into_owned(),
            timestamp: u64::from_le_bytes(
                data[24 + STR_LEN_PDATA..32 + STR_LEN_PDATA]
                    .try_into().ok()?),
        })
    }
}
/// Mesh-data element codecs (upstream mdataConvertWrite /
/// mdataReadConvert): .uni stores single precision.
pub trait MdataElem: Sized {
    fn bytes_per_element() -> i32;
    fn write_all(data: &[Self], out: &mut Vec<u8>);
    fn read_all(bytes: &[u8], count: usize) -> Option<Vec<Self>>;
}
impl MdataElem for i32 {
    fn bytes_per_element() -> i32 { 4 }
    fn write_all(data: &[Self], out: &mut Vec<u8>) {
        for v in data { out.extend_from_slice(&v.to_le_bytes()); }
    }
    fn read_all(bytes: &[u8], count: usize) -> Option<Vec<Self>> {
        if bytes.len() < count * 4 { return None; }
        Some((0..count).map(|i| i32::from_le_bytes(
            bytes[i * 4..i * 4 + 4].try_into().unwrap())).collect())
    }
}
impl MdataElem for Real {
    fn bytes_per_element() -> i32 { 4 }
    fn write_all(data: &[Self], out: &mut Vec<u8>) {
        for v in data { out.extend_from_slice(&v.to_le_bytes()); }
    }
    fn read_all(bytes: &[u8], count: usize) -> Option<Vec<Self>> {
        if bytes.len() < count * 4 { return None; }
        Some((0..count).map(|i| f32::from_le_bytes(
            bytes[i * 4..i * 4 + 4].try_into().unwrap())).collect())
    }
}
impl MdataElem for Vec3 {
    fn bytes_per_element() -> i32 { 12 }
    fn write_all(data: &[Self], out: &mut Vec<u8>) {
        for v in data {
            for c in [v.x, v.y, v.z] {
                out.extend_from_slice(&c.to_le_bytes());
            }
        }
    }
    fn read_all(bytes: &[u8], count: usize) -> Option<Vec<Self>> {
        let flat = Real::read_all(bytes, count * 3)?;
        Some(flat.chunks_exact(3)
            .map(|c| Vec3::new(c[0], c[1], c[2])).collect())
    }
}
/// Upstream `writeMdataUni` / `readMdataUni` payload assembly.
pub fn write_mdata_uni<T: MdataElem>(solver_dim: Vec3i,
                                     element_type: i32,
                                     data: &[T]) -> Vec<u8> {
    let head = UniMeshHeader {
        dim: data.len() as i32,
        solver_dim,
        element_type,
        bytes_per_element: T::bytes_per_element(),
        info: String::new(),
        timestamp: 0,
    };
    let mut out = head.to_bytes();
    T::write_all(data, &mut out);
    out
}
pub fn read_mdata_uni<T: MdataElem>(bytes: &[u8])
    -> Option<(UniMeshHeader, Vec<T>)>
{
    let head = UniMeshHeader::from_bytes(bytes)?;
    let data = T::read_all(&bytes[UniMeshHeader::SERIALIZED_LEN..],
                           head.dim.max(0) as usize)?;
    Some((head, data))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn tri() -> Mesh {
        let mut m = Mesh::new();
        m.add_vertex(Vec3::new(0.0, 0.0, 0.0));
        m.add_vertex(Vec3::new(1.0, 0.0, 0.0));
        m.add_vertex(Vec3::new(0.0, 1.0, 0.0));
        m.add_triangle(0, 1, 2);
        m
    }
    #[test]
    fn obj_round_trip_and_append() {
        let text = write_obj_file(&tri());
        let mut m = Mesh::new();
        assert_eq!(read_obj_file(&text, &mut m, false), 1);
        assert_eq!(m.vertices.len(), 3);
        assert_eq!(m.triangles, vec![[0, 1, 2]]);
        assert_eq!(read_obj_file(&text, &mut m, true), 1);
        assert_eq!(m.vertices.len(), 6);
        assert_eq!(m.triangles[1], [3, 4, 5]);
        // Quad fan + slash tokens + negative indices.
        let quad = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\n\
                    f -4/1 -3/2 -2/3 -1/4\n";
        let mut q = Mesh::new();
        assert_eq!(read_obj_file(quad, &mut q, false), 1);
        assert_eq!(q.triangles.len(), 2);
    }
    #[test]
    fn bobj_and_mdata() {
        let bytes = write_bobj_file(&tri());
        let mut m = Mesh::new();
        assert_eq!(read_bobj_file(&bytes, &mut m, false), 1);
        assert_eq!(m.triangles, vec![[0, 1, 2]]);
        assert_eq!(read_bobj_file(&[0u8; 4], &mut m, false), 0);
        let data = vec![Vec3::new(1.0, 2.0, 3.0)];
        let uni = write_mdata_uni(Vec3i { x: 8, y: 8, z: 8 }, 4, &data);
        let (head, back) = read_mdata_uni::<Vec3>(&uni).unwrap();
        assert_eq!(head.dim, 1);
        assert_eq!(back, data);
    }
}
