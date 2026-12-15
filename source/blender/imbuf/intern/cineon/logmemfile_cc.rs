//! Rust equivalent of upstream `source/blender/imbuf/intern/cineon/logmemfile.cc` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cineon/logmemfile.cc";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written";

//! Cursor-based read/write/seek over a memory buffer, with endian-aware
//! scalar reads. Return convention upstream: 0 = OK, nonzero = error;
//! here `bool`/`Option` carry the same information.

#[derive(Clone, Debug, Default)]
pub struct LogMemFile {
    pub buffer: Vec<u8>,
    pub cursor: usize,
    pub is_msb: bool,
    pub writable: bool,
}
impl LogMemFile {
    pub fn from_memory(buffer: Vec<u8>) -> Self {
        Self { buffer, cursor: 0, is_msb: false, writable: false }
    }
    pub fn for_writing() -> Self {
        Self { buffer: Vec::new(), cursor: 0, is_msb: true, writable: true }
    }
}

/// Seek to absolute offset; fails past the end when reading.
pub fn logimage_fseek(file: &mut LogMemFile, offset: usize) -> bool {
    if !file.writable && offset > file.buffer.len() { return false; }
    file.cursor = offset;
    true
}
/// Write `count` items of `size` bytes; returns items written.
pub fn logimage_fwrite(file: &mut LogMemFile, data: &[u8], size: usize, count: usize) -> usize {
    if size == 0 || data.len() < size * count { return 0; }
    let bytes = &data[..size * count];
    let end = file.cursor + bytes.len();
    if end > file.buffer.len() { file.buffer.resize(end, 0); }
    file.buffer[file.cursor..end].copy_from_slice(bytes);
    file.cursor = end;
    count
}
/// Read `count` items of `size` bytes into `out`; returns items read.
pub fn logimage_fread(file: &mut LogMemFile, out: &mut [u8], size: usize, count: usize) -> usize {
    if size == 0 { return 0; }
    let want = size * count;
    if out.len() < want || file.cursor + want > file.buffer.len() { return 0; }
    out[..want].copy_from_slice(&file.buffer[file.cursor..file.cursor + want]);
    file.cursor += want;
    count
}
pub fn logimage_read_uchar(file: &mut LogMemFile) -> Option<u8> {
    let v = *file.buffer.get(file.cursor)?;
    file.cursor += 1;
    Some(v)
}
pub fn logimage_read_ushort(file: &mut LogMemFile) -> Option<u16> {
    let b = file.buffer.get(file.cursor..file.cursor + 2)?;
    let v = if file.is_msb { u16::from_be_bytes([b[0], b[1]]) }
            else { u16::from_le_bytes([b[0], b[1]]) };
    file.cursor += 2;
    Some(v)
}
pub fn logimage_read_uint(file: &mut LogMemFile) -> Option<u32> {
    let b = file.buffer.get(file.cursor..file.cursor + 4)?;
    let v = if file.is_msb { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) }
            else { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) };
    file.cursor += 4;
    Some(v)
}
pub fn logimage_read_float(file: &mut LogMemFile) -> Option<f32> {
    logimage_read_uint(file).map(f32::from_bits)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn read_write_seek() {
        let mut f = LogMemFile::for_writing();
        assert_eq!(logimage_fwrite(&mut f, &[0x80, 0x2A, 0x5F, 0xD7], 4, 1), 1);
        assert!(logimage_fseek(&mut f, 0));
        f.writable = false;
        assert_eq!(logimage_read_uint(&mut f), Some(0x802A5FD7));
        assert_eq!(logimage_read_uchar(&mut f), None);
        assert!(!logimage_fseek(&mut f, 99));
        let mut le = LogMemFile::from_memory(vec![0x34, 0x12]);
        assert_eq!(logimage_read_ushort(&mut le), Some(0x1234));
    }
}
