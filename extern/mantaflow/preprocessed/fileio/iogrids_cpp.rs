//! Grid file IO (`fileio/iogrids.cpp`): .uni header (v4) encode/decode,
//! raw/vol/txt/npy payload conversion, type unification, and value
//! quantisation. Payloads are handled as byte buffers; the gzip
//! container layer is named in STATUS.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fileio/iogrids.cpp";
pub const ORIGINAL_LINES: u32 = 1464;
pub const STATUS: &str =
    "written-partial: zlib gzip container and cnpy .npz zip container \
     unported; header/payload codecs and quantisation ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn volume(&self) -> usize {
        (self.x.max(0) as usize) * (self.y.max(0) as usize) * (self.z.max(0) as usize)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 { pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 { pub x: Real, pub y: Real, pub z: Real, pub w: Real }
/// Grid type bits (upstream `GridBase::GridType`).
pub mod grid_type {
    pub const TYPE_NONE: i32 = 0;
    pub const TYPE_REAL: i32 = 1;
    pub const TYPE_INT: i32 = 2;
    pub const TYPE_VEC3: i32 = 4;
    pub const TYPE_MAC: i32 = 8;
    pub const TYPE_FLAGS: i32 = 16;
    pub const TYPE_LEVELSET: i32 = 32;
}
/// Upstream `unifyGridType`: real<->levelset and vec3<->MAC are
/// interchangeable on disk.
pub fn unify_grid_type(mut ty: i32) -> i32 {
    use grid_type::*;
    if ty & TYPE_REAL != 0 { ty |= TYPE_LEVELSET; }
    if ty & TYPE_LEVELSET != 0 { ty |= TYPE_REAL; }
    if ty & TYPE_VEC3 != 0 { ty |= TYPE_MAC; }
    if ty & TYPE_MAC != 0 { ty |= TYPE_VEC3; }
    ty
}
pub const STR_LEN_GRID: usize = 252;
/// Upstream `UniHeader` (v4): dims, type info, build-info string,
/// fourth dimension, timestamp. Serialised little-endian, packed in
/// field order (upstream writes the raw struct; layout kept explicit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniHeader {
    pub dim: Vec3i,
    pub grid_type: i32,
    pub element_type: i32,
    pub bytes_per_element: i32,
    pub info: String,
    pub dim_t: i32,
    pub timestamp: u64,
}
impl UniHeader {
    pub const SERIALIZED_LEN: usize = 4 * 6 + STR_LEN_GRID + 4 + 8;
    pub fn new(dim: Vec3i, grid_type: i32, element_type: i32,
               bytes_per_element: i32) -> Self {
        Self { dim, grid_type, element_type, bytes_per_element,
               info: String::new(), dim_t: 1, timestamp: 0 }
    }
    pub fn cell_count(&self) -> usize {
        self.dim.volume() * self.dim_t.max(1) as usize
    }
    pub fn payload_bytes(&self) -> usize {
        self.cell_count() * self.bytes_per_element.max(0) as usize
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::SERIALIZED_LEN);
        for v in [self.dim.x, self.dim.y, self.dim.z, self.grid_type,
                  self.element_type, self.bytes_per_element] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        let mut info = [0u8; STR_LEN_GRID];
        let src = self.info.as_bytes();
        let n = src.len().min(STR_LEN_GRID - 1);
        info[..n].copy_from_slice(&src[..n]);
        out.extend_from_slice(&info);
        out.extend_from_slice(&self.dim_t.to_le_bytes());
        out.extend_from_slice(&self.timestamp.to_le_bytes());
        out
    }
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < Self::SERIALIZED_LEN { return None; }
        let rd = |off: usize| i32::from_le_bytes(
            data[off..off + 4].try_into().ok()?);
        let info_raw = &data[24..24 + STR_LEN_GRID];
        let end = info_raw.iter().position(|&b| b == 0)
            .unwrap_or(STR_LEN_GRID);
        Some(Self {
            dim: Vec3i::new(rd(0)?, rd(4)?, rd(8)?),
            grid_type: rd(12)?,
            element_type: rd(16)?,
            bytes_per_element: rd(20)?,
            info: String::from_utf8_lossy(&info_raw[..end]).into_owned(),
            dim_t: rd(24 + STR_LEN_GRID)?,
            timestamp: u64::from_le_bytes(
                data[28 + STR_LEN_GRID..36 + STR_LEN_GRID].try_into().ok()?),
        })
    }
}
/// Element codecs (upstream gridConvertWrite/gridReadConvert and the
/// 4D twins): .uni always stores single-precision values.
pub trait UniElem: Sized {
    fn bytes_per_element() -> i32;
    fn write_all(data: &[Self], out: &mut Vec<u8>);
    fn read_all(bytes: &[u8], count: usize) -> Option<Vec<Self>>;
}
impl UniElem for i32 {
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
impl UniElem for Real {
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
impl UniElem for Vec3 {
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
impl UniElem for Vec4 {
    fn bytes_per_element() -> i32 { 16 }
    fn write_all(data: &[Self], out: &mut Vec<u8>) {
        for v in data {
            for c in [v.x, v.y, v.z, v.w] {
                out.extend_from_slice(&c.to_le_bytes());
            }
        }
    }
    fn read_all(bytes: &[u8], count: usize) -> Option<Vec<Self>> {
        let flat = Real::read_all(bytes, count * 4)?;
        Some(flat.chunks_exact(4)
            .map(|c| Vec4 { x: c[0], y: c[1], z: c[2], w: c[3] }).collect())
    }
}
/// Double-precision conversion: upstream stores f32 even for f64 grids.
pub fn write_f64_as_f32(data: &[f64], out: &mut Vec<u8>) {
    for v in data { out.extend_from_slice(&(*v as f32).to_le_bytes()); }
}
pub fn read_f32_as_f64(bytes: &[u8], count: usize) -> Option<Vec<f64>> {
    Real::read_all(bytes, count)
        .map(|v| v.iter().map(|&x| x as f64).collect())
}
/// Upstream `writeGridUni` payload assembly (header + elements).
pub fn write_grid_uni<T: UniElem>(dim: Vec3i, grid_type: i32,
                                  element_type: i32, data: &[T]) -> Vec<u8> {
    let head = UniHeader::new(dim, grid_type, element_type,
                              T::bytes_per_element());
    let mut out = head.to_bytes();
    T::write_all(data, &mut out);
    out
}
/// Upstream `readGridUni`: parse header, verify type compatibility
/// (via `unify_grid_type`) and payload length.
pub fn read_grid_uni<T: UniElem>(bytes: &[u8], expect_type: i32)
    -> Option<(UniHeader, Vec<T>)>
{
    let head = UniHeader::from_bytes(bytes)?;
    if unify_grid_type(head.grid_type) & unify_grid_type(expect_type) == 0
        && expect_type != grid_type::TYPE_NONE {
        return None;
    }
    let payload = &bytes[UniHeader::SERIALIZED_LEN..];
    let data = T::read_all(payload, head.cell_count())?;
    Some((head, data))
}
/// Upstream `getUniFileSize`: dims (and t/info) from a header buffer.
pub fn get_uni_file_size(bytes: &[u8])
    -> Option<(i32, i32, i32, i32, String)>
{
    let h = UniHeader::from_bytes(bytes)?;
    Some((h.dim.x, h.dim.y, h.dim.z, h.dim_t, h.info))
}
/// Upstream `printUniFileInfoString` as a returned string.
pub fn uni_file_info_string(bytes: &[u8]) -> Option<String> {
    let h = UniHeader::from_bytes(bytes)?;
    Some(format!(
        "uni grid {}x{}x{} (t={}), gridType {}, elementType {}, \
         {} bytes/elem, info '{}'",
        h.dim.x, h.dim.y, h.dim.z, h.dim_t, h.grid_type,
        h.element_type, h.bytes_per_element, h.info))
}
/// Raw payload (upstream writeGridRaw/readGridRaw): elements only.
pub fn write_grid_raw<T: UniElem>(data: &[T]) -> Vec<u8> {
    let mut out = Vec::new();
    T::write_all(data, &mut out);
    out
}
pub fn read_grid_raw<T: UniElem>(bytes: &[u8], count: usize)
    -> Option<Vec<T>>
{
    T::read_all(bytes, count)
}
/// Text payload (upstream writeGridTxt): one value per line.
pub fn write_grid_txt_real(data: &[Real]) -> String {
    data.iter().map(|v| format!("{v}\n")).collect()
}
pub fn read_grid_txt_real(text: &str, count: usize) -> Option<Vec<Real>> {
    let vals: Vec<Real> = text.split_whitespace()
        .filter_map(|t| t.parse().ok()).collect();
    if vals.len() < count { None } else { Some(vals[..count].to_vec()) }
}
/// .vol header (upstream writeGridVol<Real>/readGridVol<Real>):
/// magic "VOL", version, dims, channel count, bbox — the Mitsuba-style
/// volume format MantaFlow emits for density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolHeader {
    pub dim: Vec3i,
    pub channels: i32,
    pub bbox_min: Vec3,
    pub bbox_max: Vec3,
}
impl VolHeader {
    pub const SERIALIZED_LEN: usize = 3 + 1 + 4 * 3 + 4 + 4 * 6;
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::SERIALIZED_LEN);
        out.extend_from_slice(b"VOL");
        out.push(3); // format version
        for v in [self.dim.x, self.dim.y, self.dim.z, self.channels] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for c in [self.bbox_min.x, self.bbox_min.y, self.bbox_min.z,
                  self.bbox_max.x, self.bbox_max.y, self.bbox_max.z] {
            out.extend_from_slice(&c.to_le_bytes());
        }
        out
    }
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < Self::SERIALIZED_LEN || &data[0..3] != b"VOL" {
            return None;
        }
        let ri = |o: usize| i32::from_le_bytes(
            data[o..o + 4].try_into().ok()?);
        let rf = |o: usize| f32::from_le_bytes(
            data[o..o + 4].try_into().ok()?);
        Some(Self {
            dim: Vec3i::new(ri(4)?, ri(8)?, ri(12)?),
            channels: ri(16)?,
            bbox_min: Vec3::new(rf(20)?, rf(24)?, rf(28)?),
            bbox_max: Vec3::new(rf(32)?, rf(36)?, rf(40)?),
        })
    }
}
pub fn write_grid_vol_real(dim: Vec3i, data: &[Real]) -> Vec<u8> {
    let head = VolHeader {
        dim, channels: 1,
        bbox_min: Vec3::new(0.0, 0.0, 0.0),
        bbox_max: Vec3::new(dim.x as Real, dim.y as Real, dim.z as Real),
    };
    let mut out = head.to_bytes();
    Real::write_all(data, &mut out);
    out
}
pub fn read_grid_vol_real(bytes: &[u8]) -> Option<(VolHeader, Vec<Real>)> {
    let head = VolHeader::from_bytes(bytes)?;
    let data = Real::read_all(&bytes[VolHeader::SERIALIZED_LEN..],
                              head.dim.volume())?;
    Some((head, data))
}
/// NumPy .npy payload (upstream writeGridNumpy/readGridNumpy via cnpy;
/// the .npz zip wrapper is unported, see STATUS).
pub fn write_grid_npy_real(dim: Vec3i, data: &[Real]) -> Vec<u8> {
    let dict = format!(
        "{{'descr': '<f4', 'fortran_order': False, 'shape': ({}, {}, {}), }}",
        dim.z, dim.y, dim.x);
    let mut header = dict.into_bytes();
    // Pad to 64-byte alignment including magic+length fields.
    let total = 10 + header.len() + 1;
    let pad = (64 - total % 64) % 64;
    header.extend(std::iter::repeat(b' ').take(pad));
    header.push(b'\n');
    let mut out = Vec::new();
    out.extend_from_slice(b"\x93NUMPY\x01\x00");
    out.extend_from_slice(&(header.len() as u16).to_le_bytes());
    out.extend_from_slice(&header);
    Real::write_all(data, &mut out);
    out
}
pub fn read_grid_npy_real(bytes: &[u8]) -> Option<(Vec3i, Vec<Real>)> {
    if bytes.len() < 10 || &bytes[0..6] != b"\x93NUMPY" { return None; }
    let hlen = u16::from_le_bytes(bytes[8..10].try_into().ok()?) as usize;
    let header = std::str::from_utf8(bytes.get(10..10 + hlen)?).ok()?;
    let shape_start = header.find("'shape': (")? + 10;
    let shape_end = header[shape_start..].find(')')? + shape_start;
    let dims: Vec<i32> = header[shape_start..shape_end]
        .split(',').filter_map(|t| t.trim().parse().ok()).collect();
    if dims.len() != 3 { return None; }
    let dim = Vec3i::new(dims[2], dims[1], dims[0]);
    let data = Real::read_all(&bytes[10 + hlen..], dim.volume())?;
    Some((dim, data))
}
/// Upstream `quantizeReal` (knQuantize): snap to a multiple of `step`.
pub fn quantize_real(v: &mut Real, step: Real) {
    if step == 0.0 { return; }
    let q = (*v / step + step * 0.5) as i32;
    *v = (q as f64 * step as f64) as Real;
}
pub fn quantize_grid(data: &mut [Real], step: Real) {
    for v in data { quantize_real(v, step); }
}
pub fn quantize_grid_vec3(data: &mut [Vec3], step: Real) {
    for v in data {
        quantize_real(&mut v.x, step);
        quantize_real(&mut v.y, step);
        quantize_real(&mut v.z, step);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uni_round_trip() {
        let dim = Vec3i::new(2, 2, 1);
        let data = vec![1.0f32, 2.0, 3.0, 4.0];
        let bytes = write_grid_uni(dim, grid_type::TYPE_REAL, 1, &data);
        let (head, back) = read_grid_uni::<Real>(
            &bytes, grid_type::TYPE_LEVELSET).unwrap();
        assert_eq!(head.dim, dim);
        assert_eq!(back, data);
        assert_eq!(get_uni_file_size(&bytes).unwrap().0, 2);
        assert!(uni_file_info_string(&bytes).unwrap().contains("uni grid"));
        assert!(read_grid_uni::<Real>(&bytes, grid_type::TYPE_INT).is_none());
    }
    #[test]
    fn raw_txt_vol_npy() {
        let data = vec![0.5f32, 1.5, 2.5];
        assert_eq!(read_grid_raw::<Real>(&write_grid_raw(&data), 3).unwrap(),
                   data);
        let txt = write_grid_txt_real(&data);
        assert_eq!(read_grid_txt_real(&txt, 3).unwrap(), data);
        let vol = write_grid_vol_real(Vec3i::new(3, 1, 1), &data);
        assert_eq!(read_grid_vol_real(&vol).unwrap().1, data);
        let npy = write_grid_npy_real(Vec3i::new(3, 1, 1), &data);
        let (dim, back) = read_grid_npy_real(&npy).unwrap();
        assert_eq!(dim, Vec3i::new(3, 1, 1));
        assert_eq!(back, data);
    }
    #[test]
    fn quantize_and_unify() {
        let mut v = 1.24f32;
        quantize_real(&mut v, 0.5);
        assert_eq!(v, 1.0);
        let mut g = vec![Vec3::new(0.26, 0.0, 0.0)];
        quantize_grid_vec3(&mut g, 0.5);
        assert_eq!(g[0].x, 0.5);
        assert_eq!(unify_grid_type(grid_type::TYPE_REAL),
                   grid_type::TYPE_REAL | grid_type::TYPE_LEVELSET);
        assert_eq!(unify_grid_type(grid_type::TYPE_MAC),
                   grid_type::TYPE_MAC | grid_type::TYPE_VEC3);
        let mut flat = vec![1.1f32, 1.9];
        quantize_grid(&mut flat, 1.0);
        assert_eq!(flat, vec![1.0, 2.0]);
    }
}
