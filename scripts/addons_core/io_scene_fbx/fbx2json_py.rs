//! FBX binary parser + JSON dump: `[id, [data...], "types", [subtree]]`.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/fbx2json.py";
pub const ORIGINAL_LINES: u32 = 341;
pub const STATUS: &str = "written";

pub const HEAD_MAGIC: &[u8] = b"Kaydara FBX Binary\x20\x20\x00\x1a\x00";

#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    Int8(i8), Int16(i16), Bool(bool), Char(u8), Int32(i32),
    Float32(f32), Float64(f64), Int64(i64),
    Bytes(Vec<u8>), Str(Vec<u8>),
    Float32Array(Vec<f32>), Int32Array(Vec<i32>),
    Float64Array(Vec<f64>), Int64Array(Vec<i64>),
    BoolArray(Vec<bool>), ByteArray(Vec<u8>),
}
#[derive(Clone, Debug, Default)]
pub struct FbxElem {
    pub id: Vec<u8>,
    pub props: Vec<Prop>,
    pub props_type: Vec<u8>,
    pub elems: Vec<FbxElem>,
}

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    pub sentinel_len: usize,
    pub wide: bool,
}
impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0, sentinel_len: 13, wide: false }
    }
    pub fn tell(&self) -> usize { self.pos }
    pub fn read(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.data.len() {
            return Err("unexpected end of file".into());
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    pub fn read_uint(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.read(4)?.try_into().unwrap()))
    }
    pub fn read_uint64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.read(8)?.try_into().unwrap()))
    }
    pub fn read_ubyte(&mut self) -> Result<u8, String> { Ok(self.read(1)?[0]) }
    pub fn read_string_ubyte(&mut self) -> Result<Vec<u8>, String> {
        let size = self.read_ubyte()? as usize;
        Ok(self.read(size)?.to_vec())
    }
    fn read_elem_uint(&mut self) -> Result<u64, String> {
        if self.wide { self.read_uint64() } else { Ok(self.read_uint()? as u64) }
    }
    /// FBX 7500+: 25-byte sentinel, u64 metadata; before: 13-byte, u32.
    pub fn init_version(&mut self, fbx_version: u32) {
        if fbx_version < 7500 {
            self.sentinel_len = 13;
            self.wide = false;
        } else {
            self.sentinel_len = 25;
            self.wide = true;
        }
    }
    fn unpack_array_raw(&mut self) -> Result<(u32, Vec<u8>), String> {
        let length = self.read_uint()?;
        let encoding = self.read_uint()?;
        let comp_len = self.read_uint()? as usize;
        let data = self.read(comp_len)?.to_vec();
        let data = match encoding {
            0 => data,
            1 => zlib_decompress(&data)?,
            _ => return Err(format!("unknown array encoding {encoding}")),
        };
        Ok((length, data))
    }
    fn read_prop(&mut self, code: u8) -> Result<Prop, String> {
        Ok(match code {
            b'Z' => Prop::Int8(self.read(1)?[0] as i8),
            b'Y' => Prop::Int16(i16::from_le_bytes(self.read(2)?.try_into().unwrap())),
            b'B' => Prop::Bool(self.read(1)?[0] != 0),
            b'C' => Prop::Char(self.read(1)?[0]),
            b'I' => Prop::Int32(i32::from_le_bytes(self.read(4)?.try_into().unwrap())),
            b'F' => Prop::Float32(f32::from_le_bytes(self.read(4)?.try_into().unwrap())),
            b'D' => Prop::Float64(f64::from_le_bytes(self.read(8)?.try_into().unwrap())),
            b'L' => Prop::Int64(i64::from_le_bytes(self.read(8)?.try_into().unwrap())),
            b'R' => { let n = self.read_uint()? as usize; Prop::Bytes(self.read(n)?.to_vec()) }
            b'S' => { let n = self.read_uint()? as usize; Prop::Str(self.read(n)?.to_vec()) }
            b'f' => { let (n, d) = self.unpack_array_raw()?; check_len(n, 4, &d)?;
                      Prop::Float32Array(d.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()) }
            b'i' => { let (n, d) = self.unpack_array_raw()?; check_len(n, 4, &d)?;
                      Prop::Int32Array(d.chunks_exact(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect()) }
            b'd' => { let (n, d) = self.unpack_array_raw()?; check_len(n, 8, &d)?;
                      Prop::Float64Array(d.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()) }
            b'l' => { let (n, d) = self.unpack_array_raw()?; check_len(n, 8, &d)?;
                      Prop::Int64Array(d.chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect()) }
            b'b' => { let (n, d) = self.unpack_array_raw()?; check_len(n, 1, &d)?;
                      Prop::BoolArray(d.iter().map(|v| *v != 0).collect()) }
            b'c' => { let (n, d) = self.unpack_array_raw()?; check_len(n, 1, &d)?;
                      Prop::ByteArray(d) }
            _ => return Err(format!("unknown property type {:?}", code as char)),
        })
    }
    pub fn read_elem(&mut self) -> Result<Option<FbxElem>, String> {
        let end_offset = self.read_elem_uint()? as usize;
        if end_offset == 0 {
            return Ok(None);
        }
        let prop_count = self.read_elem_uint()? as usize;
        let _prop_length = self.read_elem_uint()?;
        let id = self.read_string_ubyte()?;
        let mut props = Vec::with_capacity(prop_count);
        let mut props_type = Vec::with_capacity(prop_count);
        for _ in 0..prop_count {
            let code = self.read_ubyte()?;
            props.push(self.read_prop(code)?);
            props_type.push(code);
        }
        let mut elems = Vec::new();
        if self.tell() < end_offset {
            while self.tell() < end_offset.saturating_sub(self.sentinel_len) {
                match self.read_elem()? {
                    Some(e) => elems.push(e),
                    None => break,
                }
            }
            let sentinel = self.read(self.sentinel_len)?;
            if sentinel.iter().any(|b| *b != 0) {
                return Err("failed to read nested block sentinel, expected all bytes to be 0".into());
            }
        }
        if self.tell() != end_offset {
            return Err("scope length not reached, something is wrong".into());
        }
        Ok(Some(FbxElem { id, props, props_type, elems }))
    }
}
fn check_len(length: u32, stride: usize, data: &[u8]) -> Result<(), String> {
    if length as usize * stride != data.len() {
        return Err("array length mismatch".into());
    }
    Ok(())
}

/// FBX version, or 0 if not a binary FBX.
pub fn parse_version(data: &[u8]) -> u32 {
    if data.len() < HEAD_MAGIC.len() + 4 || &data[..HEAD_MAGIC.len()] != HEAD_MAGIC {
        return 0;
    }
    u32::from_le_bytes(data[HEAD_MAGIC.len()..HEAD_MAGIC.len() + 4].try_into().unwrap())
}
pub fn parse_version_file(path: &Path) -> std::io::Result<u32> {
    Ok(parse_version(&std::fs::read(path)?))
}

/// Parse binary FBX bytes into (root element, version).
pub fn parse(data: &[u8]) -> Result<(FbxElem, u32), String> {
    let mut r = Reader::new(data);
    if r.read(HEAD_MAGIC.len())? != HEAD_MAGIC {
        return Err("Invalid header".into());
    }
    let version = r.read_uint()?;
    r.init_version(version);
    let mut root = FbxElem::default();
    while let Some(elem) = r.read_elem()? {
        root.elems.push(elem);
    }
    Ok((root, version))
}
pub fn parse_file(path: &Path) -> Result<(FbxElem, u32), String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    parse(&data)
}

// ---- zlib / DEFLATE inflate (stored, fixed and dynamic Huffman) ----
struct BitReader<'a> { data: &'a [u8], pos: usize, bit: u32 }
impl<'a> BitReader<'a> {
    fn bits(&mut self, n: u32) -> Result<u32, String> {
        let mut v = 0u32;
        for i in 0..n {
            if self.pos >= self.data.len() {
                return Err("deflate: out of input".into());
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
struct Huffman { counts: [u16; 16], symbols: Vec<u16> }
impl Huffman {
    fn new(lengths: &[u8]) -> Self {
        let mut counts = [0u16; 16];
        for &l in lengths {
            counts[l as usize] += 1;
        }
        counts[0] = 0;
        let mut offsets = [0u16; 16];
        for i in 1..16 {
            offsets[i] = offsets[i - 1] + counts[i - 1];
        }
        let mut symbols = vec![0u16; lengths.iter().filter(|&&l| l != 0).count()];
        for (sym, &l) in lengths.iter().enumerate() {
            if l != 0 {
                symbols[offsets[l as usize] as usize] = sym as u16;
                offsets[l as usize] += 1;
            }
        }
        Self { counts, symbols }
    }
    fn decode(&self, br: &mut BitReader) -> Result<u16, String> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16 {
            code |= br.bits(1)? as i32;
            let count = self.counts[len] as i32;
            if code - first < count {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("deflate: bad huffman code".into())
    }
}
const LENGTH_BASE: [usize; 29] = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
const LENGTH_EXTRA: [u32; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
const DIST_BASE: [usize; 30] = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
const DIST_EXTRA: [u32; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];

pub fn zlib_decompress(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 2 {
        return Err("zlib: too short".into());
    }
    let mut br = BitReader { data: &data[2..], pos: 0, bit: 0 };
    let mut out: Vec<u8> = Vec::new();
    loop {
        let bfinal = br.bits(1)?;
        let btype = br.bits(2)?;
        match btype {
            0 => {
                br.align_byte();
                if br.pos + 4 > br.data.len() {
                    return Err("deflate: bad stored block".into());
                }
                let len = u16::from_le_bytes(br.data[br.pos..br.pos + 2].try_into().unwrap()) as usize;
                br.pos += 4;
                if br.pos + len > br.data.len() {
                    return Err("deflate: stored block overrun".into());
                }
                out.extend_from_slice(&br.data[br.pos..br.pos + len]);
                br.pos += len;
            }
            1 | 2 => {
                let (lit, dist) = if btype == 1 {
                    let mut ll = [0u8; 288];
                    ll[..144].fill(8);
                    ll[144..256].fill(9);
                    ll[256..280].fill(7);
                    ll[280..].fill(8);
                    (Huffman::new(&ll), Huffman::new(&[5u8; 30]))
                } else {
                    let hlit = br.bits(5)? as usize + 257;
                    let hdist = br.bits(5)? as usize + 1;
                    let hclen = br.bits(4)? as usize + 4;
                    const ORDER: [usize; 19] = [16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15];
                    let mut clen = [0u8; 19];
                    for &i in ORDER.iter().take(hclen) {
                        clen[i] = br.bits(3)? as u8;
                    }
                    let ch = Huffman::new(&clen);
                    let mut lengths = vec![0u8; hlit + hdist];
                    let mut i = 0;
                    while i < lengths.len() {
                        let sym = ch.decode(&mut br)?;
                        match sym {
                            0..=15 => { lengths[i] = sym as u8; i += 1; }
                            16 => {
                                let prev = *lengths.get(i.wrapping_sub(1)).ok_or("deflate: repeat with no prev")?;
                                let rep = 3 + br.bits(2)? as usize;
                                for _ in 0..rep { lengths[i] = prev; i += 1; }
                            }
                            17 => { let rep = 3 + br.bits(3)? as usize; i += rep; }
                            18 => { let rep = 11 + br.bits(7)? as usize; i += rep; }
                            _ => return Err("deflate: bad length symbol".into()),
                        }
                    }
                    (Huffman::new(&lengths[..hlit]), Huffman::new(&lengths[hlit..]))
                };
                loop {
                    let sym = lit.decode(&mut br)?;
                    match sym {
                        0..=255 => out.push(sym as u8),
                        256 => break,
                        257..=285 => {
                            let idx = (sym - 257) as usize;
                            let length = LENGTH_BASE[idx] + br.bits(LENGTH_EXTRA[idx])? as usize;
                            let dsym = dist.decode(&mut br)? as usize;
                            if dsym >= 30 {
                                return Err("deflate: bad distance".into());
                            }
                            let distance = DIST_BASE[dsym] + br.bits(DIST_EXTRA[dsym])? as usize;
                            if distance > out.len() {
                                return Err("deflate: distance too far".into());
                            }
                            let start = out.len() - distance;
                            for j in 0..length {
                                let b = out[start + j];
                                out.push(b);
                            }
                        }
                        _ => return Err("deflate: bad literal symbol".into()),
                    }
                }
            }
            _ => return Err("deflate: reserved block type".into()),
        }
        if bfinal == 1 {
            break;
        }
    }
    Ok(out)
}

// ---- JSON conversion ----
fn json_escape(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn py_repr_bytes(data: &[u8]) -> String {
    // Approximation of repr(bytes)[2:-1] as a JSON string.
    let mut s = String::new();
    for &b in data {
        match b {
            b'\'' => s.push_str("\\'"),
            b'\\' => s.push_str("\\\\"),
            0x20..=0x7e => s.push(b as char),
            _ => s.push_str(&format!("\\x{b:02x}")),
        }
    }
    json_escape(&s)
}
pub fn fbx2json_property_as_string(prop: &Prop, prop_type: u8) -> String {
    if prop_type == b'S' {
        if let Prop::Str(data) = prop {
            let s = String::from_utf8_lossy(data).replace("\x00\x01", "::");
            return json_escape(&s);
        }
    }
    match prop {
        Prop::Bytes(d) => py_repr_bytes(d),
        Prop::Str(d) => py_repr_bytes(d),
        Prop::Bool(b) => b.to_string(),
        Prop::Char(c) => py_repr_bytes(&[*c]),
        Prop::Int8(v) => v.to_string(),
        Prop::Int16(v) => v.to_string(),
        Prop::Int32(v) => v.to_string(),
        Prop::Int64(v) => v.to_string(),
        Prop::Float32(v) => format!("{v:?}"),
        Prop::Float64(v) => format!("{v:?}"),
        Prop::Float32Array(v) => format!("{:?}", v),
        Prop::Int32Array(v) => format!("{:?}", v),
        Prop::Float64Array(v) => format!("{:?}", v),
        Prop::Int64Array(v) => format!("{:?}", v),
        Prop::BoolArray(v) => format!("{:?}", v.iter().map(|b| *b as i32).collect::<Vec<_>>()),
        Prop::ByteArray(v) => format!("{:?}", v),
    }
}
pub fn fbx2json_properties_as_string(elem: &FbxElem) -> String {
    elem.props.iter().zip(&elem.props_type)
        .map(|(p, t)| fbx2json_property_as_string(p, *t))
        .collect::<Vec<_>>().join(", ")
}
pub fn fbx2json_recurse(out: &mut String, elem: &FbxElem, ident: &str, is_last: bool) {
    let id = String::from_utf8_lossy(&elem.id);
    out.push_str(&format!("{ident}[\"{id}\", "));
    out.push_str(&format!("[{}], ", fbx2json_properties_as_string(elem)));
    out.push_str(&format!("\"{}\", ", String::from_utf8_lossy(&elem.props_type)));
    out.push('[');
    if !elem.elems.is_empty() {
        out.push('\n');
        let sub = format!("{ident}    ");
        let last = elem.elems.len() - 1;
        for (i, child) in elem.elems.iter().enumerate() {
            fbx2json_recurse(out, child, &sub, i == last);
        }
    }
    out.push(']');
    out.push_str(if is_last { "]" } else { "],\n" });
}
pub fn fbx2json_string(root: &FbxElem) -> String {
    let mut out = String::from("[\n");
    let last = root.elems.len().saturating_sub(1);
    for (i, elem) in root.elems.iter().enumerate() {
        fbx2json_recurse(&mut out, elem, "    ", i == last);
    }
    out.push_str("]\n");
    out
}
/// Convert one FBX file to `<stem>.json` beside it; returns the JSON path.
pub fn fbx2json(path: &Path) -> Result<PathBuf, String> {
    let fn_json = path.with_extension("json");
    let (root, _version) = parse_file(path)?;
    std::fs::write(&fn_json, fbx2json_string(&root)).map_err(|e| e.to_string())?;
    Ok(fn_json)
}
pub fn main(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--help") {
        println!("Usage: fbx2json [FILES]...  (writes a JSON file per FBX argument)");
        return 0;
    }
    for arg in args {
        if let Err(e) = fbx2json(Path::new(arg)) {
            println!("Failed to convert {arg:?}, error: {e}");
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inflate_stored_and_fixed() {
        // zlib stored stream for "hello"
        let stored = [0x78, 0x01, 1, 5, 0, 0xFA, 0xFF, b'h', b'e', b'l', b'l', b'o', 0x06, 0x2C, 0x02, 0x15];
        assert_eq!(zlib_decompress(&stored).unwrap(), b"hello");
        assert_eq!(parse_version(b"nope"), 0);
    }
    #[test]
    fn json_shape() {
        let mut e = FbxElem { id: b"Model".to_vec(), ..Default::default() };
        e.props.push(Prop::Str(b"Cube\x00\x01Model".to_vec()));
        e.props_type.push(b'S');
        let root = FbxElem { elems: vec![e], ..Default::default() };
        let s = fbx2json_string(&root);
        assert!(s.contains("[\"Model\", [\"Cube::Model\"], \"S\", []]"));
    }
}
