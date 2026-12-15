//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_packedFile.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Packed files: external data embedded in the .blend file.
//! Omissions: Main/ID traversal for pack/unpack-all and blend I/O;
//! the in-memory packed-file record and file compare/write are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_packedFile.hh";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PfFileCompare { Equal = 0, Differs = 1, NoFile = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PfFileStatus {
    WriteOriginal = 3, WriteLocal = 4, UseLocal = 5, UseOriginal = 6,
    Keep = 7, Remove = 8, Ask = 10,
}
#[derive(Clone, Debug, Default)]
pub struct PackedFile {
    pub data: Vec<u8>,
    pub size: usize,
    pub seek: usize,
    pub filepath: String,
}
impl PackedFile {
    pub fn new_from_memory(data: Vec<u8>, filepath: &str) -> Self {
        let size = data.len();
        Self { data, size, seek: 0, filepath: filepath.into() }
    }
    pub fn new_from_file(path: &std::path::Path) -> Option<Self> {
        let data = std::fs::read(path).ok()?;
        Some(Self::new_from_memory(data, &path.to_string_lossy()))
    }
    pub fn duplicate(&self) -> Self { self.clone() }
    pub fn seek_to(&mut self, offset: usize) { self.seek = offset.min(self.size); }
    pub fn rewind(&mut self) { self.seek = 0; }
    pub fn read(&mut self, out: &mut [u8]) -> usize {
        let avail = self.size.saturating_sub(self.seek);
        let n = avail.min(out.len());
        out[..n].copy_from_slice(&self.data[self.seek..self.seek + n]);
        self.seek += n; n
    }
    pub fn write_to_file(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
        std::fs::write(path, &self.data)
    }
    pub fn compare_to_file(&self, path: &std::path::Path) -> PfFileCompare {
        match std::fs::read(path) {
            Err(_) => PfFileCompare::NoFile,
            Ok(bytes) => if bytes == self.data { PfFileCompare::Equal } else { PfFileCompare::Differs },
        }
    }
    pub fn free(&mut self) { self.data.clear(); self.size = 0; self.seek = 0; }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PackedFileCount { pub individual_files: i32, pub bakes: i32 }
impl PackedFileCount {
    pub fn total(&self) -> i32 { self.individual_files + self.bakes }
}
/// Decide unpack action from compare result + requested status.
pub fn unpack_decision(compare: PfFileCompare, how: PfFileStatus) -> PfFileStatus {
    match compare {
        PfFileCompare::Equal => PfFileStatus::UseLocal,
        PfFileCompare::NoFile => match how {
            PfFileStatus::Keep | PfFileStatus::Remove => how,
            _ => PfFileStatus::WriteOriginal,
        },
        PfFileCompare::Differs => how,
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn read_seek() {
    let mut pf = PackedFile::new_from_memory(vec![1, 2, 3, 4], "x.bin");
    let mut buf = [0u8; 2];
    assert_eq!(pf.read(&mut buf), 2); assert_eq!(buf, [1, 2]);
    pf.rewind(); assert_eq!(pf.read(&mut buf), 2);
    assert_eq!(PackedFileCount { individual_files: 2, bakes: 3 }.total(), 5);
} }
