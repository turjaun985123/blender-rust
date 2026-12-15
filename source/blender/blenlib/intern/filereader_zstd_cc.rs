//! Rust port of upstream Blender file `source/blender/blenlib/intern/filereader_zstd.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/filereader_zstd.cc";
pub const ORIGINAL_LINES: u32 = 330;
pub const STATUS: &str = "written-partial";

//! Zstd reader (`BLI_filereader_new_zstd`): seekable when the file
//! carries a zstd seek table (skippable frame at the end), streaming
//! otherwise. Without a zstd crate this port implements the seek
//! table parsing/validation, frame lookup, seek and read plumbing
//! exactly, plus frame decoding for raw and RLE blocks.
//! Omitted: FSE/Huffman compressed-block decoding (the common case
//! for real .blend files) — such frames read as errors, so this is
//! NOT a drop-in replacement until a decoder is added.

use std::io::{self, Read, Seek, SeekFrom};

pub const ZSTD_SEEK_TABLE_MAGIC: u32 = 0x8F92_EAB1;
pub const ZSTD_SKIPPABLE_FRAME_MAGIC: u32 = 0x184D_2A5E;
pub const ZSTD_FRAME_MAGIC: u32 = 0xFD2F_B528;

fn read_u32_le(data: &[u8], pos: usize) -> Option<u32> {
    data.get(pos..pos + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Parsed seek table (`zstd_read_seek_table` output).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeekTable {
    pub frames_num: usize,
    pub compressed_ofs: Vec<usize>,
    pub uncompressed_ofs: Vec<usize>,
}
impl SeekTable {
    pub fn total_uncompressed(&self) -> usize {
        *self.uncompressed_ofs.last().unwrap_or(&0)
    }
    /// `zstd_frame_from_pos`: bisection, -1 past the end.
    pub fn frame_from_pos(&self, pos: usize) -> i32 {
        if pos >= self.total_uncompressed() {
            return -1;
        }
        let (mut low, mut high) = (0usize, self.frames_num);
        while low + 1 < high {
            let mid = low + ((high - low) >> 1);
            if self.uncompressed_ofs[mid] <= pos {
                low = mid;
            } else {
                high = mid;
            }
        }
        low as i32
    }
}

/// Validate and parse the trailing seek table, mirroring upstream
/// checks (magics, flags, frame length, offsets sum to table start).
pub fn parse_seek_table(data: &[u8]) -> Option<SeekTable> {
    if data.len() < 13 {
        return None;
    }
    let end = data.len();
    if read_u32_le(data, end - 4)? != ZSTD_SEEK_TABLE_MAGIC {
        return None;
    }
    let flags = *data.get(end - 5)?;
    let has_checksums = flags & 0x80 != 0;
    if flags & 0x60 != 0 {
        return None;
    }
    let frames_num = read_u32_le(data, end - 9)? as usize;
    let expected_frame_length = frames_num * if has_checksums { 12 } else { 8 } + 9;
    let frame_start_ofs = 8 + expected_frame_length;
    if end < frame_start_ofs {
        return None;
    }
    let seek_frame_start = end - frame_start_ofs;
    if seek_frame_start < frames_num * 8 {
        return None;
    }
    if read_u32_le(data, seek_frame_start)? != ZSTD_SKIPPABLE_FRAME_MAGIC {
        return None;
    }
    if read_u32_le(data, seek_frame_start + 4)? as usize != expected_frame_length {
        return None;
    }
    let mut compressed_ofs = Vec::with_capacity(frames_num + 1);
    let mut uncompressed_ofs = Vec::with_capacity(frames_num + 1);
    let (mut c_ofs, mut u_ofs) = (0usize, 0usize);
    let mut pos = seek_frame_start + 8;
    for _ in 0..frames_num {
        let c_size = read_u32_le(data, pos)? as usize;
        let u_size = read_u32_le(data, pos + 4)? as usize;
        pos += 8 + if has_checksums { 4 } else { 0 };
        compressed_ofs.push(c_ofs);
        uncompressed_ofs.push(u_ofs);
        c_ofs += c_size;
        u_ofs += u_size;
    }
    compressed_ofs.push(c_ofs);
    uncompressed_ofs.push(u_ofs);
    if seek_frame_start != c_ofs {
        return None;
    }
    Some(SeekTable { frames_num, compressed_ofs, uncompressed_ofs })
}

/// Decode one zstd frame's raw/RLE blocks; compressed blocks error.
fn decode_frame(frame: &[u8], expected: usize) -> io::Result<Vec<u8>> {
    if read_u32_le(frame, 0) != Some(ZSTD_FRAME_MAGIC) {
        return Err(invalid("bad zstd frame magic"));
    }
    let mut pos = 4usize;
    let header = *frame.get(pos).ok_or_else(eof)?;
    pos += 1;
    let fcs_flag = header >> 6;
    let single_segment = header & 0x20 != 0;
    let checksum = header & 0x04 != 0;
    let dict_flag = header & 0x03;
    if !single_segment {
        pos += 1; // window descriptor
    }
    pos += [0usize, 1, 2, 4][dict_flag as usize];
    let fcs_len = match fcs_flag {
        0 => usize::from(single_segment),
        1 => 2,
        2 => 4,
        _ => 8,
    };
    pos += fcs_len;
    let mut out = Vec::with_capacity(expected);
    loop {
        let block_header = read_u32_le(frame, pos).ok_or_else(eof)? & 0xFF_FFFF;
        pos += 3;
        let last = block_header & 1 != 0;
        let block_type = (block_header >> 1) & 3;
        let block_size = (block_header >> 3) as usize;
        match block_type {
            0 => {
                // Raw block.
                let end = pos.checked_add(block_size).ok_or_else(eof)?;
                out.extend_from_slice(frame.get(pos..end).ok_or_else(eof)?);
                pos = end;
            }
            2 => {
                // RLE block: one byte repeated block_size times.
                let byte = *frame.get(pos).ok_or_else(eof)?;
                pos += 1;
                out.resize(out.len() + block_size, byte);
            }
            _ => return Err(invalid("compressed zstd blocks not supported in this port")),
        }
        if last {
            break;
        }
    }
    if checksum {
        pos += 4;
    }
    let _ = pos;
    if expected != 0 && out.len() != expected {
        return Err(invalid("zstd frame size mismatch"));
    }
    Ok(out)
}
fn eof() -> io::Error {
    io::Error::new(io::ErrorKind::UnexpectedEof, "zstd stream truncated")
}
fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// `ZstdReader`: seekable with a seek table, streaming otherwise
/// (streaming here decodes the single frame up front).
pub struct ZstdReader {
    data: Vec<u8>,
    seek_table: Option<SeekTable>,
    cached_frame: i32,
    cached_content: Vec<u8>,
    stream_content: Option<Vec<u8>>,
    pub offset: i64,
}

impl ZstdReader {
    /// `BLI_filereader_new_zstd(base)`.
    pub fn new(mut base: impl Read) -> io::Result<Self> {
        let mut data = Vec::new();
        base.read_to_end(&mut data)?;
        let seek_table = parse_seek_table(&data);
        let stream_content = if seek_table.is_none() {
            Some(decode_frame(&data, 0)?)
        } else {
            None
        };
        Ok(Self {
            data,
            seek_table,
            cached_frame: -1,
            cached_content: Vec::new(),
            stream_content,
            offset: 0,
        })
    }
    pub fn is_seekable(&self) -> bool {
        self.seek_table.is_some()
    }
    fn ensure_cache(&mut self, frame: usize) -> io::Result<()> {
        if self.cached_frame == frame as i32 {
            return Ok(());
        }
        let table = self.seek_table.as_ref().unwrap();
        let (c0, c1) = (table.compressed_ofs[frame], table.compressed_ofs[frame + 1]);
        let expected = table.uncompressed_ofs[frame + 1] - table.uncompressed_ofs[frame];
        self.cached_content = decode_frame(&self.data[c0..c1], expected)?;
        self.cached_frame = frame as i32;
        Ok(())
    }
    /// `zstd_read_seekable` / `zstd_read`.
    pub fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if let Some(content) = &self.stream_content {
            let avail = content.len().saturating_sub(self.offset as usize);
            let n = avail.min(buf.len());
            buf[..n]
                .copy_from_slice(&content[self.offset as usize..self.offset as usize + n]);
            self.offset += n as i64;
            return Ok(n);
        }
        let end_offset = self.offset as usize + buf.len();
        let mut read_len = 0usize;
        while (self.offset as usize) < end_offset {
            let table = self.seek_table.as_ref().unwrap();
            let frame = table.frame_from_pos(self.offset as usize);
            if frame < 0 {
                break;
            }
            let frame = frame as usize;
            let frame_end = table.uncompressed_ofs[frame + 1].min(end_offset);
            let frame_start = table.uncompressed_ofs[frame];
            self.ensure_cache(frame)?;
            let n = frame_end - self.offset as usize;
            let in_frame = self.offset as usize - frame_start;
            buf[read_len..read_len + n]
                .copy_from_slice(&self.cached_content[in_frame..in_frame + n]);
            read_len += n;
            self.offset = frame_end as i64;
        }
        Ok(read_len)
    }
    /// `zstd_seek` (null upstream when not seekable).
    pub fn seek(&mut self, offset: i64, whence: i32) -> Option<i64> {
        let table = self.seek_table.as_ref()?;
        let total = table.total_uncompressed() as i64;
        let new_pos = match whence {
            0 => offset,
            2 => total + offset,
            _ => self.offset + offset,
        };
        if new_pos < 0 || new_pos > total {
            return None;
        }
        self.offset = new_pos;
        Some(self.offset)
    }
}
impl Read for ZstdReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        ZstdReader::read(self, buf)
    }
}
impl Seek for ZstdReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let (off, whence) = match pos {
            SeekFrom::Start(n) => (n as i64, 0),
            SeekFrom::Current(n) => (n, 1),
            SeekFrom::End(n) => (n, 2),
        };
        self.seek(off, whence)
            .map(|p| p as u64)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "zstd seek failed"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn raw_frame(payload: &[u8]) -> Vec<u8> {
        let mut f = ZSTD_FRAME_MAGIC.to_le_bytes().to_vec();
        f.push(0x20); // single segment, no FCS field beyond 1 byte
        f.push(payload.len() as u8);
        let header = 1u32 | ((payload.len() as u32) << 3); // last, raw
        f.extend_from_slice(&header.to_le_bytes()[..3]);
        f.extend_from_slice(payload);
        f
    }
    #[test]
    fn seekable_raw_frames() {
        let f1 = raw_frame(b"hello ");
        let f2 = raw_frame(b"world");
        let mut data = f1.clone();
        data.extend_from_slice(&f2);
        // Seek table: 2 frames, no checksums.
        let mut table = ZSTD_SKIPPABLE_FRAME_MAGIC.to_le_bytes().to_vec();
        table.extend_from_slice(&(2 * 8 + 9u32).to_le_bytes());
        for (c, u) in [(f1.len(), 6u32), (f2.len(), 5)] {
            table.extend_from_slice(&(c as u32).to_le_bytes());
            table.extend_from_slice(&u.to_le_bytes());
        }
        table.extend_from_slice(&2u32.to_le_bytes());
        table.push(0);
        table.extend_from_slice(&ZSTD_SEEK_TABLE_MAGIC.to_le_bytes());
        data.extend_from_slice(&table);

        let mut r = ZstdReader::new(&data[..]).unwrap();
        assert!(r.is_seekable());
        assert_eq!(r.seek(6, 0), Some(6));
        let mut buf = [0u8; 5];
        assert_eq!(r.read(&mut buf).unwrap(), 5);
        assert_eq!(&buf, b"world");
        assert_eq!(r.seek(-11, 2), Some(0));
        let mut all = Vec::new();
        r.read_to_end(&mut all).unwrap();
        assert_eq!(all, b"hello world");
    }
}
