//! Rust port of upstream Blender file `source/blender/blendthumb/src/blendthumb_extract.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/src/blendthumb_extract.cc";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written-partial: BLO uncompression, blend-header decode and BHead parsing supplied by host reader; scan/validation/flip logic implemented";


#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Thumbnail { pub data: Vec<u8>, pub width: i32, pub height: i32 }

pub const BT_OK: i32 = 0;
pub const BT_INVALID_FILE: i32 = 4;
pub const BT_EARLY_VERSION: i32 = 5;
pub const BT_INVALID_THUMB: i32 = 6;
pub const BT_ERROR: i32 = 9;
pub const MAX_THUMB_SIZE: i32 = 4096;
pub const MIN_FILE_VERSION: i32 = 250;

pub const fn make_id(a: u8, b: u8, c: u8, d: u8) -> i32 {
    ((d as i32) << 24) | ((c as i32) << 16) | ((b as i32) << 8) | (a as i32)
}

pub trait FileReader {
    fn read(&mut self, buf: &mut [u8]) -> usize;
    fn seek_cur(&mut self, len: i64) -> Option<i64>; // None: unsupported
    fn close(&mut self) {}
}

pub fn file_read<R: FileReader>(f: &mut R, buf: &mut [u8]) -> bool { f.read(buf) == buf.len() }

/// Seek forward, or read-and-discard in 4096-byte chunks when unseekable (gzip).
pub fn file_seek<R: FileReader>(f: &mut R, mut len: usize) -> bool {
    if let Some(r) = f.seek_cur(len as i64) { return r != -1; }
    let mut dummy = [0u8; 4096];
    while len > 0 {
        let chunk = len.min(4096);
        if f.read(&mut dummy[..chunk]) != chunk { return false; }
        len -= chunk;
    }
    true
}

pub fn bytes_to_native_i32(b: &[u8; 4]) -> i32 { i32::from_le_bytes(*b) }

/// Swap top/bottom rows of RGBA pixels in place.
pub fn thumb_data_vertical_flip(thumb: &mut Thumbnail) {
    let (w, h) = (thumb.width.max(0) as usize, thumb.height.max(0) as usize);
    let row = w * 4;
    if row == 0 || thumb.data.len() < row * h { return; }
    for y in 0..h / 2 {
        let (top, bottom) = (y * row, (h - 1 - y) * row);
        for i in 0..row { thumb.data.swap(top + i, bottom + i); }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BHead { pub code: i32, pub len: i64 }
#[derive(Debug, Clone, Copy)]
pub struct BlenderHeader { pub file_version: i32, pub little_endian: bool }

/// Host actions replacing BLO_file_reader_uncompressed / header decode / BHead read.
pub trait BlendSource<R: FileReader> {
    fn uncompress(&mut self, raw: R) -> Option<R>;
    fn decode_header(&mut self, f: &mut R) -> Option<BlenderHeader>;
    fn read_bhead(&mut self, f: &mut R) -> Option<BHead>;
}

fn extract_impl<R: FileReader, S: BlendSource<R>>(src: &mut S, f: &mut R, thumb: &mut Thumbnail) -> i32 {
    loop {
        let Some(bhead) = src.read_bhead(f) else { return BT_INVALID_THUMB };
        if bhead.len < 0 { return BT_INVALID_THUMB; }
        match bhead.code {
            c if c == make_id(b'T', b'E', b'S', b'T') => {
                let mut shape = [0u8; 8];
                if bhead.len < 8 || !file_read(f, &mut shape) { return BT_INVALID_THUMB; }
                thumb.width = bytes_to_native_i32(shape[0..4].try_into().unwrap());
                thumb.height = bytes_to_native_i32(shape[4..8].try_into().unwrap());
                let data_size = bhead.len as usize - 8;
                let expected = (thumb.width as i64 as u64)
                    .wrapping_mul(thumb.height as i64 as u64).wrapping_mul(4);
                if thumb.width <= 0 || thumb.height <= 0
                    || thumb.width > MAX_THUMB_SIZE || thumb.height > MAX_THUMB_SIZE
                    || data_size as u64 != expected { return BT_INVALID_THUMB; }
                thumb.data = vec![0u8; data_size];
                if !file_read(f, &mut thumb.data) { return BT_INVALID_THUMB; }
                return BT_OK;
            }
            c if c == make_id(b'R', b'E', b'N', b'D') => {
                if !file_seek(f, bhead.len as usize) { return BT_INVALID_THUMB; }
            }
            // Early exit: no TEST/REND at the front means no thumbnail; do not scan all.
            _ => return BT_INVALID_THUMB,
        }
    }
}

pub fn blendthumb_create_thumb_from_file<R: FileReader, S: BlendSource<R>>(
    src: &mut S, raw: R, thumb: &mut Thumbnail) -> i32 {
    let Some(mut f) = src.uncompress(raw) else { return BT_ERROR };
    let Some(header) = src.decode_header(&mut f) else { f.close(); return BT_ERROR };
    if header.file_version < MIN_FILE_VERSION { f.close(); return BT_EARLY_VERSION; }
    if !header.little_endian { f.close(); return BT_INVALID_FILE; }
    let err = extract_impl(src, &mut f, thumb);
    f.close();
    if err != BT_OK { return err; }
    thumb_data_vertical_flip(thumb);
    BT_OK
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Mem { data: Vec<u8>, pos: usize, seekable: bool }
    impl FileReader for Mem {
        fn read(&mut self, buf: &mut [u8]) -> usize {
            let n = buf.len().min(self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]); self.pos += n; n
        }
        fn seek_cur(&mut self, len: i64) -> Option<i64> {
            if !self.seekable { return None; }
            self.pos += len as usize; Some(self.pos as i64)
        }
    }
    struct Src { heads: Vec<BHead>, version: i32 }
    impl BlendSource<Mem> for Src {
        fn uncompress(&mut self, raw: Mem) -> Option<Mem> { Some(raw) }
        fn decode_header(&mut self, _f: &mut Mem) -> Option<BlenderHeader> {
            Some(BlenderHeader { file_version: self.version, little_endian: true })
        }
        fn read_bhead(&mut self, _f: &mut Mem) -> Option<BHead> {
            if self.heads.is_empty() { None } else { Some(self.heads.remove(0)) }
        }
    }
    #[test] fn flip_and_extract() {
        let mut px = vec![1,0,0,255, 2,0,0,255]; // 1x2
        let mut t = Thumbnail { data: px.clone(), width: 1, height: 2 };
        thumb_data_vertical_flip(&mut t); assert_eq!(t.data[0], 2);
        let mut body = Vec::new();
        body.extend(1i32.to_le_bytes()); body.extend(2i32.to_le_bytes()); body.append(&mut px);
        let mut s = Src { heads: vec![BHead { code: make_id(b'T',b'E',b'S',b'T'), len: 16 }], version: 400 };
        let mut out = Thumbnail::default();
        assert_eq!(blendthumb_create_thumb_from_file(&mut s, Mem{data:body,pos:0,seekable:false}, &mut out), BT_OK);
        assert_eq!(out.data[0], 2);
    }
    #[test] fn early_version_and_foreign_block() {
        let mut s = Src { heads: vec![], version: 249 };
        assert_eq!(blendthumb_create_thumb_from_file(&mut s, Mem{data:vec![],pos:0,seekable:true}, &mut Thumbnail::default()), BT_EARLY_VERSION);
        let mut s = Src { heads: vec![BHead{code:1,len:0}], version: 400 };
        assert_eq!(blendthumb_create_thumb_from_file(&mut s, Mem{data:vec![],pos:0,seekable:true}, &mut Thumbnail::default()), BT_INVALID_THUMB);
    }
}
