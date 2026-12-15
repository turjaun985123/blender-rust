//! Particle file IO (`fileio/ioparticles.cpp`): particle-system and
//! particle-data .uni payloads (`UniPartHeader`, pdataConvertWrite /
//! pdataReadConvert). Payloads are byte buffers; the gzip container
//! layer is named in STATUS.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str =
    "extern/mantaflow/preprocessed/fileio/ioparticles.cpp";
pub const ORIGINAL_LINES: u32 = 384;
pub const STATUS: &str =
    "written-partial: zlib gzip container unported; particle/pdata \
     header and payload codecs ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 { pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }
/// One particle record: position + flag (upstream `PartSysSize` =
/// sizeof(Vec3f) + sizeof(int) = 16 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Particle {
    pub pos: Vec3,
    pub flag: i32,
}
pub const PART_SYS_SIZE: i32 = 16;
/// Particle system (upstream `BasicParticleSystem` data shape).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BasicParticleSystem {
    pub particles: Vec<Particle>,
    pub grid_size: Vec3i,
}
impl BasicParticleSystem {
    pub fn new(grid_size: Vec3i) -> Self {
        Self { particles: Vec::new(), grid_size }
    }
    pub fn size(&self) -> usize { self.particles.len() }
    pub fn add(&mut self, pos: Vec3, flag: i32) {
        self.particles.push(Particle { pos, flag });
    }
    pub fn resize_all(&mut self, n: usize) {
        self.particles.resize(n, Particle::default());
    }
    /// Particles whose flag marks them deleted (flag < 0 upstream).
    pub fn alive_count(&self) -> usize {
        self.particles.iter().filter(|p| p.flag >= 0).count()
    }
}
pub const STR_LEN_PDATA: usize = 256;
/// Upstream `UniPartHeader` (v3): particle count, solver resolution,
/// element type info, build-info string, timestamp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniPartHeader {
    pub dim: i32,
    pub solver_dim: Vec3i,
    pub element_type: i32,
    pub bytes_per_element: i32,
    pub info: String,
    pub timestamp: u64,
}
impl UniPartHeader {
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
            solver_dim: Vec3i::new(rd(4)?, rd(8)?, rd(12)?),
            element_type: rd(16)?,
            bytes_per_element: rd(20)?,
            info: String::from_utf8_lossy(&info_raw[..end]).into_owned(),
            timestamp: u64::from_le_bytes(
                data[24 + STR_LEN_PDATA..32 + STR_LEN_PDATA]
                    .try_into().ok()?),
        })
    }
}
/// 4-byte file identifier written before the header upstream.
pub const UNI_PART_ID: &[u8; 4] = b"MPD3";
/// Upstream `writeParticlesUni`: ID + header (elementType 0 = base
/// data, bytesPerElement = PartSysSize) + pos/flag records.
pub fn write_particles_uni(parts: &BasicParticleSystem) -> Vec<u8> {
    let head = UniPartHeader {
        dim: parts.size() as i32,
        solver_dim: parts.grid_size,
        element_type: 0,
        bytes_per_element: PART_SYS_SIZE,
        info: String::new(),
        timestamp: 0,
    };
    let mut out = Vec::new();
    out.extend_from_slice(UNI_PART_ID);
    out.extend_from_slice(&head.to_bytes());
    for p in &parts.particles {
        for c in [p.pos.x, p.pos.y, p.pos.z] {
            out.extend_from_slice(&c.to_le_bytes());
        }
        out.extend_from_slice(&p.flag.to_le_bytes());
    }
    out
}
/// Upstream `readParticlesUni`: validates ID, header element size and
/// type, and solver resolution before filling the system.
pub fn read_particles_uni(bytes: &[u8], parts: &mut BasicParticleSystem)
    -> Result<i32, String>
{
    if bytes.len() < 4 || &bytes[0..4] != UNI_PART_ID {
        return Err("readParticlesUni: bad file identifier".into());
    }
    let head = UniPartHeader::from_bytes(&bytes[4..])
        .ok_or("readParticlesUni: truncated header")?;
    if head.bytes_per_element != PART_SYS_SIZE || head.element_type != 0 {
        return Err("readParticlesUni: particle element size/type \
                    doesn't match".into());
    }
    if head.solver_dim != parts.grid_size {
        return Err(format!(
            "readParticlesUni: Grid dim doesn't match, {:?} vs {:?}",
            head.solver_dim, parts.grid_size));
    }
    let payload = &bytes[4 + UniPartHeader::SERIALIZED_LEN..];
    let n = head.dim.max(0) as usize;
    if payload.len() < n * PART_SYS_SIZE as usize {
        return Err("readParticlesUni: truncated particle data".into());
    }
    parts.resize_all(n);
    for i in 0..n {
        let o = i * 16;
        let rf = |k: usize| f32::from_le_bytes(
            payload[o + k..o + k + 4].try_into().unwrap());
        parts.particles[i] = Particle {
            pos: Vec3::new(rf(0), rf(4), rf(8)),
            flag: i32::from_le_bytes(
                payload[o + 12..o + 16].try_into().unwrap()),
        };
    }
    Ok(1)
}
/// Particle-data element codecs (upstream pdataConvertWrite /
/// pdataReadConvert): .uni stores single precision.
pub trait PdataElem: Sized {
    fn bytes_per_element() -> i32;
    fn write_all(data: &[Self], out: &mut Vec<u8>);
    fn read_all(bytes: &[u8], count: usize) -> Option<Vec<Self>>;
}
impl PdataElem for i32 {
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
impl PdataElem for Real {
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
impl PdataElem for Vec3 {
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
/// Upstream `writePdataUni` / `readPdataUni` payload assembly. Reading
/// checks the element size against the requested type, as upstream.
pub fn write_pdata_uni<T: PdataElem>(grid_size: Vec3i,
                                     element_type: i32,
                                     data: &[T]) -> Vec<u8> {
    let head = UniPartHeader {
        dim: data.len() as i32,
        solver_dim: grid_size,
        element_type,
        bytes_per_element: T::bytes_per_element(),
        info: String::new(),
        timestamp: 0,
    };
    let mut out = Vec::new();
    out.extend_from_slice(UNI_PART_ID);
    out.extend_from_slice(&head.to_bytes());
    T::write_all(data, &mut out);
    out
}
pub fn read_pdata_uni<T: PdataElem>(bytes: &[u8],
                                    expect_grid_size: Vec3i)
    -> Result<(UniPartHeader, Vec<T>), String>
{
    if bytes.len() < 4 || &bytes[0..4] != UNI_PART_ID {
        return Err("readPdataUni: bad file identifier".into());
    }
    let head = UniPartHeader::from_bytes(&bytes[4..])
        .ok_or("readPdataUni: truncated header")?;
    if head.bytes_per_element != T::bytes_per_element() {
        return Err(format!(
            "pdata element size doesn't match {} vs {}",
            head.bytes_per_element, T::bytes_per_element()));
    }
    if head.solver_dim != expect_grid_size {
        return Err(format!(
            "readPdataUni: Grid dim doesn't match, {:?} vs {:?}",
            head.solver_dim, expect_grid_size));
    }
    let payload = &bytes[4 + UniPartHeader::SERIALIZED_LEN..];
    let data = T::read_all(payload, head.dim.max(0) as usize)
        .ok_or("readPdataUni: truncated data")?;
    Ok((head, data))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn particles_round_trip() {
        let mut parts = BasicParticleSystem::new(Vec3i::new(8, 8, 8));
        parts.add(Vec3::new(1.0, 2.0, 3.0), 1);
        parts.add(Vec3::new(4.0, 5.0, 6.0), -1);
        assert_eq!(parts.alive_count(), 1);
        let bytes = write_particles_uni(&parts);
        let mut back = BasicParticleSystem::new(Vec3i::new(8, 8, 8));
        assert_eq!(read_particles_uni(&bytes, &mut back).unwrap(), 1);
        assert_eq!(back.particles, parts.particles);
        let mut wrong = BasicParticleSystem::new(Vec3i::new(4, 4, 4));
        assert!(read_particles_uni(&bytes, &mut wrong).is_err());
    }
    #[test]
    fn pdata_round_trip_and_checks() {
        let data = vec![0.5f32, 1.5];
        let bytes = write_pdata_uni(Vec3i::new(8, 8, 8), 1, &data);
        let (head, back) = read_pdata_uni::<Real>(
            &bytes, Vec3i::new(8, 8, 8)).unwrap();
        assert_eq!(head.dim, 2);
        assert_eq!(back, data);
        // Wrong element type size is rejected.
        assert!(read_pdata_uni::<Vec3>(&bytes, Vec3i::new(8, 8, 8)).is_err());
        assert!(read_pdata_uni::<Real>(&bytes, Vec3i::new(4, 4, 4)).is_err());
    }
}
