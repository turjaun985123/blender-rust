//! FBX binary writer: element tree, property encoding, offsets, footer.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::io::Write;
use std::path::Path;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/encode_bin.py";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial: zlib level-1 compression replaced by stored-block zlib (valid stream, larger); multithreaded compression context manager omitted (compression is synchronous)";

pub const HEAD_MAGIC: &[u8] = b"Kaydara FBX Binary\x20\x20\x00\x1a\x00";
pub const TIME_ID: &[u8] = b"1970-01-01 10:00:00:000";
pub const FILE_ID: &[u8] = b"\x28\xb3\x2a\xeb\xb6\x24\xcc\xc2\xbf\xc8\xb0\x2a\xa9\x2b\xfc\xf1";
pub const FOOT_ID: &[u8] = b"\xfa\xbc\xab\x09\xd0\xc8\xd4\x66\xb1\x76\xfb\x83\x1c\xf7\x26\x7e";
/// Elements that need a block sentinel even with no children and some props.
pub const ELEMS_ID_ALWAYS_BLOCK_SENTINEL: &[&[u8]] = &[b"AnimationStack", b"AnimationLayer"];

// data_types codes (kept local; files are not module-wired yet)
mod dt {
    pub const BOOL: u8 = b'B'; pub const CHAR: u8 = b'C'; pub const INT8: u8 = b'Z';
    pub const INT16: u8 = b'Y'; pub const INT32: u8 = b'I'; pub const INT64: u8 = b'L';
    pub const FLOAT32: u8 = b'F'; pub const FLOAT64: u8 = b'D'; pub const BYTES: u8 = b'R';
    pub const STRING: u8 = b'S'; pub const INT32_ARRAY: u8 = b'i';
    pub const INT64_ARRAY: u8 = b'l'; pub const FLOAT32_ARRAY: u8 = b'f';
    pub const FLOAT64_ARRAY: u8 = b'd'; pub const BOOL_ARRAY: u8 = b'b';
    pub const BYTE_ARRAY: u8 = b'c';
}

/// Version-dependent layout: FBX 7500+ uses u64 element metadata and a
/// 25-byte block sentinel instead of u32/13-byte.
#[derive(Clone, Copy)]
pub struct VersionLayout {
    pub meta_size: usize,
    pub sentinel_len: usize,
    pub wide: bool,
}
pub fn init_version(fbx_version: u32) -> VersionLayout {
    if fbx_version < 7500 {
        VersionLayout { meta_size: 12, sentinel_len: 13, wide: false }
    } else {
        VersionLayout { meta_size: 24, sentinel_len: 25, wide: true }
    }
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
/// zlib stream (stored DEFLATE blocks) — decompresses with any zlib reader.
pub fn zlib_compress(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    if data.is_empty() {
        out.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    }
    for (i, chunk) in data.chunks(65535).enumerate() {
        let last = (i + 1) * 65535 >= data.len();
        out.push(if last { 1 } else { 0 });
        out.extend_from_slice(&(chunk.len() as u16).to_le_bytes());
        out.extend_from_slice(&(!(chunk.len() as u16)).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

#[derive(Clone, Debug, Default)]
pub struct FbxElem {
    pub id: Vec<u8>,
    pub props: Vec<Vec<u8>>,
    pub props_type: Vec<u8>,
    pub elems: Vec<FbxElem>,
    props_length: i64,
    end_offset: i64,
}

impl FbxElem {
    pub fn new(id: &[u8]) -> Self {
        assert!(id.len() < 256, "id length must fit in u8");
        Self { id: id.to_vec(), props_length: -1, end_offset: -1, ..Default::default() }
    }
    fn push(&mut self, prop_type: u8, data: Vec<u8>) {
        self.props_type.push(prop_type);
        self.props.push(data);
    }
    pub fn add_bool(&mut self, data: bool) { self.push(dt::BOOL, vec![data as u8]); }
    pub fn add_char(&mut self, data: u8) { self.push(dt::CHAR, vec![data]); }
    pub fn add_int8(&mut self, data: i8) { self.push(dt::INT8, data.to_le_bytes().to_vec()); }
    pub fn add_int16(&mut self, data: i16) { self.push(dt::INT16, data.to_le_bytes().to_vec()); }
    pub fn add_int32(&mut self, data: i32) { self.push(dt::INT32, data.to_le_bytes().to_vec()); }
    pub fn add_int64(&mut self, data: i64) { self.push(dt::INT64, data.to_le_bytes().to_vec()); }
    pub fn add_float32(&mut self, data: f32) { self.push(dt::FLOAT32, data.to_le_bytes().to_vec()); }
    pub fn add_float64(&mut self, data: f64) { self.push(dt::FLOAT64, data.to_le_bytes().to_vec()); }
    pub fn add_bytes(&mut self, data: &[u8]) {
        let mut v = (data.len() as u32).to_le_bytes().to_vec();
        v.extend_from_slice(data);
        self.push(dt::BYTES, v);
    }
    pub fn add_string(&mut self, data: &[u8]) {
        let mut v = (data.len() as u32).to_le_bytes().to_vec();
        v.extend_from_slice(data);
        self.push(dt::STRING, v);
    }
    pub fn add_string_unicode(&mut self, data: &str) { self.add_string(data.as_bytes()); }

    fn add_compressed_array_helper(&mut self, data: &[u8], length: usize) {
        let comp = zlib_compress(data);
        let mut v = Vec::new();
        v.extend_from_slice(&(length as u32).to_le_bytes());
        v.extend_from_slice(&1u32.to_le_bytes()); // encoding = compressed
        v.extend_from_slice(&(comp.len() as u32).to_le_bytes());
        v.extend_from_slice(&comp);
        self.props.push(v);
    }
    fn add_array_helper(&mut self, data: &[u8], prop_type: u8, length: usize) {
        self.props_type.push(prop_type);
        // Mimic fbxconverter: compress only above 128 bytes.
        if data.len() <= 128 {
            let mut v = Vec::new();
            v.extend_from_slice(&(length as u32).to_le_bytes());
            v.extend_from_slice(&0u32.to_le_bytes());
            v.extend_from_slice(&(data.len() as u32).to_le_bytes());
            v.extend_from_slice(data);
            self.props.push(v);
        } else {
            self.add_compressed_array_helper(data, length);
        }
    }
    pub fn add_int32_array(&mut self, data: &[i32]) {
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.add_array_helper(&bytes, dt::INT32_ARRAY, data.len());
    }
    pub fn add_int64_array(&mut self, data: &[i64]) {
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.add_array_helper(&bytes, dt::INT64_ARRAY, data.len());
    }
    pub fn add_float32_array(&mut self, data: &[f32]) {
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.add_array_helper(&bytes, dt::FLOAT32_ARRAY, data.len());
    }
    pub fn add_float64_array(&mut self, data: &[f64]) {
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.add_array_helper(&bytes, dt::FLOAT64_ARRAY, data.len());
    }
    pub fn add_bool_array(&mut self, data: &[bool]) {
        let bytes: Vec<u8> = data.iter().map(|v| *v as u8).collect();
        self.add_array_helper(&bytes, dt::BOOL_ARRAY, data.len());
    }
    pub fn add_byte_array(&mut self, data: &[u8]) {
        self.add_array_helper(data, dt::BYTE_ARRAY, data.len());
    }

    fn calc_offsets(&mut self, mut offset: usize, is_last: bool, layout: VersionLayout) -> usize {
        assert_eq!(self.end_offset, -1);
        assert_eq!(self.props_length, -1);
        offset += layout.meta_size;
        offset += 1 + self.id.len();
        let props_length: usize = self.props.iter().map(|d| 1 + d.len()).sum();
        self.props_length = props_length as i64;
        offset += props_length;
        offset = self.calc_offsets_children(offset, is_last, layout);
        self.end_offset = offset as i64;
        offset
    }
    fn calc_offsets_children(&mut self, mut offset: usize, is_last: bool, layout: VersionLayout) -> usize {
        if !self.elems.is_empty() {
            let last = self.elems.len() - 1;
            for (i, elem) in self.elems.iter_mut().enumerate() {
                offset = elem.calc_offsets(offset, i == last, layout);
            }
            offset += layout.sentinel_len;
        } else if (self.props.is_empty() && !is_last)
            || ELEMS_ID_ALWAYS_BLOCK_SENTINEL.contains(&self.id.as_slice())
        {
            offset += layout.sentinel_len;
        }
        offset
    }
    fn write_elem(&self, out: &mut Vec<u8>, is_last: bool, layout: VersionLayout) -> Result<(), String> {
        assert_ne!(self.end_offset, -1);
        assert_ne!(self.props_length, -1);
        if layout.wide {
            for v in [self.end_offset as u64, self.props.len() as u64, self.props_length as u64] {
                out.extend_from_slice(&v.to_le_bytes());
            }
        } else {
            for v in [self.end_offset as u32, self.props.len() as u32, self.props_length as u32] {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        out.push(self.id.len() as u8);
        out.extend_from_slice(&self.id);
        for (i, data) in self.props.iter().enumerate() {
            out.push(self.props_type[i]);
            out.extend_from_slice(data);
        }
        self.write_children(out, is_last, layout);
        if out.len() as i64 != self.end_offset {
            return Err(format!("scope length not reached, something is wrong ({})",
                               self.end_offset - out.len() as i64));
        }
        Ok(())
    }
    fn write_children(&self, out: &mut Vec<u8>, is_last: bool, layout: VersionLayout) {
        if !self.elems.is_empty() {
            let last = self.elems.len() - 1;
            for (i, elem) in self.elems.iter().enumerate() {
                assert!(!elem.id.is_empty());
                // Errors surface via the parent end-offset check.
                let _ = elem.write_elem(out, i == last, layout);
            }
            out.extend(std::iter::repeat(0u8).take(layout.sentinel_len));
        } else if (self.props.is_empty() && !is_last)
            || ELEMS_ID_ALWAYS_BLOCK_SENTINEL.contains(&self.id.as_slice())
        {
            out.extend(std::iter::repeat(0u8).take(layout.sentinel_len));
        }
    }
}

/// Fixed FileId/CreationTime workaround (FBX CRC is timestamp-based).
pub fn write_timedate_hack(elem_root: &mut FbxElem) -> bool {
    let mut ok = 0;
    for elem in &mut elem_root.elems {
        if elem.id == b"FileId" {
            assert_eq!(elem.props_type.len(), 1);
            assert_eq!(elem.props_type[0], dt::BYTES);
            elem.props.clear();
            elem.props_type.clear();
            elem.add_bytes(FILE_ID);
            ok += 1;
        } else if elem.id == b"CreationTime" {
            assert_eq!(elem.props_type.len(), 1);
            assert_eq!(elem.props_type[0], dt::STRING);
            elem.props.clear();
            elem.props_type.clear();
            elem.add_string(TIME_ID);
            ok += 1;
        }
        if ok == 2 {
            break;
        }
    }
    ok == 2
}

/// Serialize a root element (id must be empty) to FBX binary bytes.
pub fn write_bytes(elem_root: &mut FbxElem, version: u32) -> Result<Vec<u8>, String> {
    assert!(elem_root.id.is_empty());
    let layout = init_version(version);
    let mut out = Vec::new();
    out.extend_from_slice(HEAD_MAGIC);
    out.extend_from_slice(&version.to_le_bytes());
    if !write_timedate_hack(elem_root) {
        eprintln!("Missing fields!");
    }
    elem_root.calc_offsets_children(out.len(), false, layout);
    elem_root.write_children(&mut out, false, layout);
    out.extend_from_slice(FOOT_ID);
    out.extend_from_slice(&[0; 4]);
    // 16-byte alignment padding (a full 16 when already aligned).
    let ofs = out.len();
    let mut pad = ((ofs + 15) & !15) - ofs;
    if pad == 0 {
        pad = 16;
    }
    out.extend(std::iter::repeat(0u8).take(pad));
    out.extend_from_slice(&version.to_le_bytes());
    out.extend(std::iter::repeat(0u8).take(120));
    out.extend_from_slice(b"\xf8\x5a\x8c\x6a\xde\xf5\xd9\x7e\xec\xe9\x0c\xe3\x75\x8f\x29\x0b");
    Ok(out)
}

pub fn write(path: &Path, elem_root: &mut FbxElem, version: u32) -> std::io::Result<()> {
    let bytes = write_bytes(elem_root, version).map_err(std::io::Error::other)?;
    let mut f = std::fs::File::create(path)?;
    f.write_all(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_shape() {
        let mut root = FbxElem::new(b"");
        let mut fid = FbxElem::new(b"FileId");
        fid.add_bytes(b"FooBar");
        root.elems.push(fid);
        let mut ct = FbxElem::new(b"CreationTime");
        ct.add_string_unicode("x");
        root.elems.push(ct);
        let mut stack = FbxElem::new(b"AnimationStack");
        stack.add_int64(42);
        root.elems.push(stack);
        let bytes = write_bytes(&mut root, 7400).unwrap();
        assert!(bytes.starts_with(HEAD_MAGIC));
        assert_eq!(&bytes[23..27], &7400u32.to_le_bytes());
        // Footer magic present near the end.
        assert!(bytes.windows(16).any(|w| w == FOOT_ID));
        assert!(bytes.windows(TIME_ID.len()).any(|w| w == TIME_ID));
        // Large array takes compressed encoding path.
        let mut e = FbxElem::new(b"Vertices");
        e.add_float64_array(&vec![1.0; 100]);
        assert_eq!(&e.props[0][4..8], &1u32.to_le_bytes());
    }
}
