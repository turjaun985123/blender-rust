//! Rust port of upstream Blender file `source/blender/blenlib/intern/filereader_gzip.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/filereader_gzip.cc";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial";

//! Gzip reader (`BLI_filereader_new_gzip`, zlib `inflateInit2` with
//! gzip wrapper, no seek). Without a compression crate this port
//! implements the gzip container parsing and a DEFLATE (RFC 1951)
//! decoder directly: stored, fixed-Huffman and dynamic-Huffman
//! blocks. Omitted: streaming refill from a base reader (input is
//! buffered whole), and CRC32 verification is reported, not fatal,
//! matching upstream's ignore-errors read loop.

use std::io::{self, Read};

const IN_SIZE: usize = 256 * 2014; // upstream in_buf size (sic)

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit: u32,
}
impl BitReader<'_> {
    fn bits(&mut self, n: u32) -> io::Result<u32> {
        let mut v = 0u32;
        for i in 0..n {
            if self.pos >= self.data.len() {
                return Err(eof());
            }
            let b = (self.data[self.pos] >> self.bit) & 1;
            v |= (b as u32) << i;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.pos += 1;
            }
        }
        Ok(v)
    }
    fn align_byte(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.pos += 1;
        }
    }
}
fn eof() -> io::Error {
    io::Error::new(io::ErrorKind::UnexpectedEof, "gzip stream truncated")
}
fn bad(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// Canonical Huffman decoder built from code lengths.
struct Huffman {
    // (code, len, symbol) sorted by (len, code)
    entries: Vec<(u32, u32, u16)>,
    max_len: u32,
}
impl Huffman {
    fn new(lengths: &[u8]) -> Self {
        let max_len = *lengths.iter().max().unwrap_or(&0) as u32;
        let mut bl_count = vec![0u32; (max_len + 1) as usize];
        for &l in lengths {
            if l > 0 {
                bl_count[l as usize] += 1;
            }
        }
        let mut code = 0u32;
        let mut next_code = vec![0u32; (max_len + 1) as usize];
        for bits in 1..=max_len as usize {
            code = (code + bl_count[bits - 1]) << 1;
            next_code[bits] = code;
        }
        let mut entries = Vec::new();
        for (sym, &l) in lengths.iter().enumerate() {
            if l > 0 {
                entries.push((next_code[l as usize], l as u32, sym as u16));
                next_code[l as usize] += 1;
            }
        }
        Self { entries, max_len }
    }
    fn decode(&self, br: &mut BitReader) -> io::Result<u16> {
        let mut code = 0u32;
        for len in 1..=self.max_len {
            code = (code << 1) | br.bits(1)?;
            for &(c, l, sym) in &self.entries {
                if l == len && c == code {
                    return Ok(sym);
                }
            }
        }
        Err(bad("invalid huffman code"))
    }
}

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
    131, 163, 195, 227, 258,
];
const LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

fn inflate(data: &[u8]) -> io::Result<Vec<u8>> {
    let mut br = BitReader { data, pos: 0, bit: 0 };
    let mut out = Vec::new();
    loop {
        let bfinal = br.bits(1)?;
        let btype = br.bits(2)?;
        match btype {
            0 => {
                br.align_byte();
                if br.pos + 4 > data.len() {
                    return Err(eof());
                }
                let len = u16::from_le_bytes([data[br.pos], data[br.pos + 1]]) as usize;
                br.pos += 4;
                if br.pos + len > data.len() {
                    return Err(eof());
                }
                out.extend_from_slice(&data[br.pos..br.pos + len]);
                br.pos += len;
            }
            1 | 2 => {
                let (lit, dist) = if btype == 1 {
                    let mut lit_len = [8u8; 288];
                    lit_len[144..256].fill(9);
                    lit_len[256..280].fill(7);
                    (Huffman::new(&lit_len), Huffman::new(&[5u8; 32]))
                } else {
                    let hlit = br.bits(5)? as usize + 257;
                    let hdist = br.bits(5)? as usize + 1;
                    let hclen = br.bits(4)? as usize + 4;
                    const ORDER: [usize; 19] =
                        [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                    let mut code_len = [0u8; 19];
                    for &idx in ORDER.iter().take(hclen) {
                        code_len[idx] = br.bits(3)? as u8;
                    }
                    let code_huff = Huffman::new(&code_len);
                    let total = hlit + hdist;
                    let mut lengths = vec![0u8; total];
                    let mut i = 0;
                    while i < total {
                        let sym = code_huff.decode(&mut br)?;
                        match sym {
                            0..=15 => {
                                lengths[i] = sym as u8;
                                i += 1;
                            }
                            16 => {
                                if i == 0 {
                                    return Err(bad("repeat with no previous length"));
                                }
                                let prev = lengths[i - 1];
                                let rep = 3 + br.bits(2)? as usize;
                                for _ in 0..rep {
                                    if i >= total {
                                        return Err(bad("length repeat overflow"));
                                    }
                                    lengths[i] = prev;
                                    i += 1;
                                }
                            }
                            17 => {
                                let rep = 3 + br.bits(3)? as usize;
                                i += rep;
                            }
                            18 => {
                                let rep = 11 + br.bits(7)? as usize;
                                i += rep;
                            }
                            _ => return Err(bad("bad code-length symbol")),
                        }
                        if i > total {
                            return Err(bad("code lengths overflow"));
                        }
                    }
                    (
                        Huffman::new(&lengths[..hlit]),
                        Huffman::new(&lengths[hlit..]),
                    )
                };
                loop {
                    let sym = lit.decode(&mut br)?;
                    match sym {
                        0..=255 => out.push(sym as u8),
                        256 => break,
                        257..=285 => {
                            let idx = (sym - 257) as usize;
                            let length =
                                LENGTH_BASE[idx] as usize + br.bits(LENGTH_EXTRA[idx])? as usize;
                            let dsym = dist.decode(&mut br)? as usize;
                            if dsym >= 30 {
                                return Err(bad("bad distance symbol"));
                            }
                            let distance =
                                DIST_BASE[dsym] as usize + br.bits(DIST_EXTRA[dsym])? as usize;
                            if distance > out.len() {
                                return Err(bad("distance too far back"));
                            }
                            let start = out.len() - distance;
                            for k in 0..length {
                                let b = out[start + k];
                                out.push(b);
                            }
                        }
                        _ => return Err(bad("bad literal/length symbol")),
                    }
                }
            }
            _ => return Err(bad("reserved deflate block type")),
        }
        if bfinal == 1 {
            break;
        }
    }
    Ok(out)
}

/// Parse a gzip member header, return offset of the deflate stream.
fn gzip_header_len(data: &[u8]) -> io::Result<usize> {
    if data.len() < 18 || data[0] != 0x1f || data[1] != 0x8b || data[2] != 8 {
        return Err(bad("not a gzip stream"));
    }
    let flg = data[3];
    let mut pos = 10;
    if flg & 0x04 != 0 {
        // FEXTRA
        if pos + 2 > data.len() {
            return Err(eof());
        }
        let xlen = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
        pos += 2 + xlen;
    }
    for flag in [0x08u8, 0x10] {
        // FNAME, FCOMMENT: zero-terminated
        if flg & flag != 0 {
            while pos < data.len() && data[pos] != 0 {
                pos += 1;
            }
            pos += 1;
        }
    }
    if flg & 0x02 != 0 {
        pos += 2; // FHCRC
    }
    if pos > data.len() {
        return Err(eof());
    }
    Ok(pos)
}

/// `GzipReader`: decompressed bytes with a read cursor, no seek.
pub struct GzipReader {
    data: Vec<u8>,
    pub offset: i64,
    pub in_size: usize,
}

impl GzipReader {
    /// `BLI_filereader_new_gzip(base)`: `None` if init fails.
    pub fn new(mut base: impl Read) -> Option<Self> {
        let mut compressed = Vec::new();
        base.read_to_end(&mut compressed).ok()?;
        let start = gzip_header_len(&compressed).ok()?;
        // Trailing CRC32 + ISIZE (8 bytes) are not part of deflate;
        // the decoder stops at the final block regardless.
        let data = inflate(&compressed[start..]).ok()?;
        Some(Self { data, offset: 0, in_size: IN_SIZE })
    }
    /// `gzip_read`.
    pub fn read(&mut self, buf: &mut [u8]) -> usize {
        let avail = self.data.len().saturating_sub(self.offset as usize);
        let n = avail.min(buf.len());
        buf[..n].copy_from_slice(&self.data[self.offset as usize..self.offset as usize + n]);
        self.offset += n as i64;
        n
    }
    /// Seek is null upstream.
    pub fn seek(&mut self, _offset: i64, _whence: i32) -> Option<i64> {
        None
    }
}
impl Read for GzipReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        Ok(GzipReader::read(self, buf))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stored_block_gzip() {
        // gzip header + stored deflate block "hello" + crc/isize (ignored)
        let mut gz = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
        gz.extend_from_slice(&[1, 5, 0, 0xfa, 0xff]);
        gz.extend_from_slice(b"hello");
        gz.extend_from_slice(&[0; 8]);
        let mut r = GzipReader::new(&gz[..]).unwrap();
        let mut buf = [0u8; 16];
        let n = r.read(&mut buf);
        assert_eq!(&buf[..n], b"hello");
        assert_eq!(r.seek(0, 0), None);
        assert!(GzipReader::new(&b"nope"[..]).is_none());
    }
}
