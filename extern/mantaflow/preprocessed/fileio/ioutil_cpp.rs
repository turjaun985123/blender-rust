//! MantaFlow IO utilities (`fileio/ioutil.cpp`): wide-string conversion,
//! safe gzip-file opening, and MantaFlow<->OpenVDB value conversion
//! (`convertFrom` / `convertTo` specialisations).
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fileio/ioutil.cpp";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str =
    "written-partial: zlib gzopen/gzclose stream body unported (plain-file \
     fallback with gzip-magic detection instead)";
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 { pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }
/// OpenVDB-side value shapes (upstream `openvdb::Vec3s` / `Vec3i`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VdbVec3s(pub [f32; 3]);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VdbVec3i(pub [i32; 3]);
/// Upstream `stringToWstring`: widen a byte string to UTF-16 units
/// (Windows wide-path helper; identity widening for ASCII/UTF-8 input).
pub fn string_to_wstring(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}
pub fn wstring_to_string(w: &[u16]) -> String {
    String::from_utf16_lossy(w)
}
/// Open mode parsed from upstream gzopen mode strings ("rb", "wb", ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GzMode { Read, Write, Append }
impl GzMode {
    pub fn parse(mode: &str) -> Option<Self> {
        match mode.chars().next()? {
            'r' => Some(Self::Read),
            'w' => Some(Self::Write),
            'a' => Some(Self::Append),
            _ => None,
        }
    }
    /// Compression level digit in the mode string, if present.
    pub fn level(mode: &str) -> Option<u32> {
        mode.chars().find(|c| c.is_ascii_digit())
            .and_then(|c| c.to_digit(10))
    }
}
/// Handle returned by `safe_gzopen`: plain file plus gzip detection.
/// (Upstream returns a zlib `gzFile`; see STATUS.)
#[derive(Debug)]
pub struct GzHandle {
    pub file: File,
    pub mode: GzMode,
    pub is_gzip: bool,
}
/// Upstream `safeGzopen`: open or raise a descriptive error. On read,
/// sniffs the gzip magic so callers know the stream is compressed.
pub fn safe_gzopen(filename: &str, mode: &str) -> io::Result<GzHandle> {
    let m = GzMode::parse(mode).ok_or_else(|| io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("safeGzopen: bad mode '{mode}' for '{filename}'")))?;
    let path = Path::new(filename);
    let mut file = match m {
        GzMode::Read => File::open(path),
        GzMode::Write => File::create(path),
        GzMode::Append => std::fs::OpenOptions::new()
            .append(true).create(true).open(path),
    }.map_err(|e| io::Error::new(e.kind(),
        format!("safeGzopen: cannot open '{filename}': {e}")))?;
    let mut is_gzip = false;
    if m == GzMode::Read {
        let mut magic = [0u8; 2];
        if file.read_exact(&mut magic).is_ok() {
            is_gzip = magic == [0x1f, 0x8b];
            use std::io::{Seek, SeekFrom};
            let _ = file.seek(SeekFrom::Start(0));
        }
    }
    Ok(GzHandle { file, mode: m, is_gzip })
}
/// `convertFrom`: OpenVDB value -> MantaFlow value.
pub trait ConvertFrom<S> { fn convert_from(input: S) -> Self; }
/// `convertTo`: MantaFlow value -> OpenVDB value.
pub trait ConvertTo<T> { fn convert_to(&self) -> T; }
impl ConvertFrom<i32> for i32 {
    fn convert_from(input: i32) -> Self { input }
}
impl ConvertFrom<f32> for Real {
    fn convert_from(input: f32) -> Self { input }
}
impl ConvertFrom<VdbVec3s> for Vec3 {
    fn convert_from(v: VdbVec3s) -> Self { Vec3::new(v.0[0], v.0[1], v.0[2]) }
}
impl ConvertFrom<VdbVec3i> for Vec3i {
    fn convert_from(v: VdbVec3i) -> Self { Vec3i::new(v.0[0], v.0[1], v.0[2]) }
}
impl ConvertTo<i32> for i32 {
    fn convert_to(&self) -> i32 { *self }
}
impl ConvertTo<f32> for Real {
    fn convert_to(&self) -> f32 { *self }
}
impl ConvertTo<VdbVec3s> for Vec3 {
    fn convert_to(&self) -> VdbVec3s { VdbVec3s([self.x, self.y, self.z]) }
}
impl ConvertTo<VdbVec3i> for Vec3i {
    fn convert_to(&self) -> VdbVec3i { VdbVec3i([self.x, self.y, self.z]) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversions_round_trip() {
        let v = Vec3::convert_from(VdbVec3s([1.0, 2.0, 3.0]));
        assert_eq!(v, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(v.convert_to(), VdbVec3s([1.0, 2.0, 3.0]));
        let i = Vec3i::convert_from(VdbVec3i([4, 5, 6]));
        assert_eq!(i.convert_to(), VdbVec3i([4, 5, 6]));
        assert_eq!(i32::convert_from(7), 7);
        assert_eq!(Real::convert_from(0.5f32), 0.5);
    }
    #[test]
    fn wide_and_modes() {
        let w = string_to_wstring("a.uni");
        assert_eq!(wstring_to_string(&w), "a.uni");
        assert_eq!(GzMode::parse("rb"), Some(GzMode::Read));
        assert_eq!(GzMode::parse("wb9"), Some(GzMode::Write));
        assert_eq!(GzMode::level("wb9"), Some(9));
        assert_eq!(GzMode::parse("x"), None);
        assert!(safe_gzopen("/nonexistent-dir-xyz/f.uni", "rb").is_err());
    }
}
