//! Rust port of `io_scene_fbx/parse_fbx.py`: binary FBX reader.
//!
//! Element records are 13 bytes before FBX 7500 and 25 bytes from 7500
//! (uint64 offsets/counts). Properties are typed by a one-byte code;
//! array properties may be zlib-compressed, decompressed here by a
//! self-contained DEFLATE inflater (the original used a thread pool for
//! this; decompression is sequential here, results identical).

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/parse_fbx.py";
pub const ORIGINAL_LINES: u32 = 274;
pub const STATUS: &str = "written";

pub const HEAD_MAGIC: &[u8] = b"Kaydara FBX Binary\x20\x20\x00\x1a\x00";

#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    Int8(i8),
    Int16(i16),
    Bool(bool),
    Char(u8),
    Int32(i32),
    Float32(f32),
    Float64(f64),
    Int64(i64),
    Bytes(Vec<u8>),
    Str(Vec<u8>),
    BoolArray(Vec<bool>),
    ByteArray(Vec<u8>),
    Int32Array(Vec<i32>),
    Int64Array(Vec<i64>),
    Float32Array(Vec<f32>),
    Float64Array(Vec<f64>),
}

impl Prop {
    pub fn type_code(&self) -> u8 {
        match self {
            Prop::Int8(_) => b'Z',
            Prop::Int16(_) => b'Y',
            Prop::Bool(_) => b'B',
            Prop::Char(_) => b'C',
            Prop::Int32(_) => b'I',
            Prop::Float32(_) => b'F',
            Prop::Float64(_) => b'D',
            Prop::Int64(_) => b'L',
            Prop::Bytes(_) => b'R',
            Prop::Str(_) => b'S',
            Prop::BoolArray(_) => b'b',
            Prop::ByteArray(_) => b'c',
            Prop::Int32Array(_) => b'i',
            Prop::Int64Array(_) => b'l',
            Prop::Float32Array(_) => b'f',
            Prop::Float64Array(_) => b'd',
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Prop::Int8(v) => Some(*v as i64),
            Prop::Int16(v) => Some(*v as i64),
            Prop::Int32(v) => Some(*v as i64),
            Prop::Int64(v) => Some(*v),
            Prop::Bool(v) => Some(*v as i64),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Prop::Float32(v) => Some(*v as f64),
            Prop::Float64(v) => Some(*v),
            _ => self.as_i64().map(|v| v as f64),
        }
    }
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Prop::Bytes(v) | Prop::Str(v) | Prop::ByteArray(v) => Some(v),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FbxElem {
    pub id: Vec<u8>,
    pub props: Vec<Prop>,
    pub props_type: Vec<u8>,
    pub elems: Vec<FbxElem>,
}

impl FbxElem {
    pub fn new(id: Vec<u8>) -> Self {
        Self { id, props: Vec::new(), props_type: Vec::new(), elems: Vec::new() }
    }
}

#[derive(Clone, Debug)]
pub struct Reader<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, pos: 0 } }
    pub fn tell(&self) -> usize { self.pos }
    pub fn read(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.data.len() {
            return Err(format!("unexpected end of FBX data at {}", self.pos));
        }
        let out = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }
}

pub fn read_uint(r: &mut Reader) -> Result<u32, String> {
    Ok(u32::from_le_bytes(r.read(4)?.try_into().unwrap()))
}
pub fn read_ubyte(r: &mut Reader) -> Result<u8, String> {
    Ok(r.read(1)?[0])
}
pub fn read_string_ubyte<'a>(r: &mut Reader<'a>) -> Result<&'a [u8], String> {
    let size = read_ubyte(r)? as usize;
    r.read(size)
}
pub fn read_array_params(r: &mut Reader) -> Result<(u32, u32, u32), String> {
    let b = r.read(12)?;
    Ok((
        u32::from_le_bytes(b[0..4].try_into().unwrap()),
        u32::from_le_bytes(b[4..8].try_into().unwrap()),
        u32::from_le_bytes(b[8..12].try_into().unwrap()),
    ))
}

/// (end_offset, prop_count, elem_id)
pub fn read_elem_start32(r: &mut Reader) -> Result<(u64, u64, Vec<u8>), String> {
    let b = r.read(13)?;
    let end = u32::from_le_bytes(b[0..4].try_into().unwrap()) as u64;
    let count = u32::from_le_bytes(b[4..8].try_into().unwrap()) as u64;
    let id_size = b[12] as usize;
    let id = if id_size > 0 { r.read(id_size)?.to_vec() } else { Vec::new() };
    Ok((end, count, id))
}

pub fn read_elem_start64(r: &mut Reader) -> Result<(u64, u64, Vec<u8>), String> {
    let b = r.read(25)?;
    let end = u64::from_le_bytes(b[0..8].try_into().unwrap());
    let count = u64::from_le_bytes(b[8..16].try_into().unwrap());
    let id_size = b[24] as usize;
    let id = if id_size > 0 { r.read(id_size)?.to_vec() } else { Vec::new() };
    Ok((end, count, id))
}

#[derive(Clone, Copy, Debug)]
pub struct VersionLayout {
    pub sentinel_length: usize,
    pub wide: bool,
}

/// `init_version`: FBX 7500 widened element metadata to uint64.
pub fn init_version(fbx_version: u32) -> VersionLayout {
    if fbx_version < 7500 {
        VersionLayout { sentinel_length: 13, wide: false }
    } else {
        VersionLayout { sentinel_length: 25, wide: true }
    }
}

fn create_array(code: u8, data: &[u8], length: usize) -> Result<Prop, String> {
    let stride = match code {
        b'b' | b'c' => 1,
        b'i' | b'f' => 4,
        b'l' | b'd' => 8,
        _ => return Err(format!("unknown array type {}", code as char)),
    };
    if length * stride != data.len() {
        return Err(format!(
            "array size mismatch: {length} * {stride} != {}",
            data.len()
        ));
    }
    Ok(match code {
        b'b' => Prop::BoolArray(data.iter().map(|b| *b != 0).collect()),
        b'c' => Prop::ByteArray(data.to_vec()),
        b'i' => Prop::Int32Array(
            data.chunks_exact(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect(),
        ),
        b'l' => Prop::Int64Array(
            data.chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect(),
        ),
        b'f' => Prop::Float32Array(
            data.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(),
        ),
        _ => Prop::Float64Array(
            data.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect(),
        ),
    })
}

/// Read one array property; decompresses when encoding == 1 (zlib).
pub fn unpack_array(r: &mut Reader, code: u8) -> Result<Prop, String> {
    let (length, encoding, comp_len) = read_array_params(r)?;
    let data = r.read(comp_len as usize)?.to_vec();
    let raw = if encoding == 1 {
        zlib_decompress(&data)?
    } else {
        data
    };
    create_array(code, &raw, length as usize)
}

fn read_scalar(r: &mut Reader, code: u8) -> Result<Prop, String> {
    Ok(match code {
        b'Z' => Prop::Int8(r.read(1)?[0] as i8),
        b'Y' => Prop::Int16(i16::from_le_bytes(r.read(2)?.try_into().unwrap())),
        b'B' => Prop::Bool(r.read(1)?[0] != 0),
        b'C' => Prop::Char(r.read(1)?[0]),
        b'I' => Prop::Int32(i32::from_le_bytes(r.read(4)?.try_into().unwrap())),
        b'F' => Prop::Float32(f32::from_le_bytes(r.read(4)?.try_into().unwrap())),
        b'D' => Prop::Float64(f64::from_le_bytes(r.read(8)?.try_into().unwrap())),
        b'L' => Prop::Int64(i64::from_le_bytes(r.read(8)?.try_into().unwrap())),
        b'R' => {
            let n = read_uint(r)? as usize;
            Prop::Bytes(r.read(n)?.to_vec())
        }
        b'S' => {
            let n = read_uint(r)? as usize;
            Prop::Str(r.read(n)?.to_vec())
        }
        _ => return Err(format!("unknown FBX property type {}", code as char)),
    })
}

pub fn read_elem(r: &mut Reader, layout: VersionLayout) -> Result<Option<FbxElem>, String> {
    let (end_offset, prop_count, elem_id) = if layout.wide {
        read_elem_start64(r)?
    } else {
        read_elem_start32(r)?
    };
    if end_offset == 0 {
        return Ok(None);
    }
    let mut props = Vec::with_capacity(prop_count as usize);
    let mut props_type = Vec::with_capacity(prop_count as usize);
    for _ in 0..prop_count {
        let code = r.read(1)?[0];
        let prop = if matches!(code, b'b' | b'c' | b'i' | b'l' | b'f' | b'd') {
            unpack_array(r, code)?
        } else {
            read_scalar(r, code)?
        };
        props.push(prop);
        props_type.push(code);
    }
    let mut elems = Vec::new();
    if (r.tell() as u64) < end_offset {
        let sub_end = end_offset as usize - layout.sentinel_length;
        while r.tell() < sub_end {
            match read_elem(r, layout)? {
                Some(child) => elems.push(child),
                None => return Err("unexpected null element inside block".into()),
            }
        }
        let sentinel = r.read(layout.sentinel_length)?;
        if sentinel.iter().any(|b| *b != 0) {
            return Err("failed to read nested block sentinel, expected all bytes to be 0".into());
        }
    }
    if r.tell() as u64 != end_offset {
        return Err("scope length not reached, something is wrong".into());
    }
    Ok(Some(FbxElem { id: elem_id, props, props_type, elems }))
}

/// Version of a binary FBX, or 0 if the header magic does not match.
pub fn parse_version(data: &[u8]) -> u32 {
    if data.len() < HEAD_MAGIC.len() + 4 || &data[..HEAD_MAGIC.len()] != HEAD_MAGIC {
        return 0;
    }
    u32::from_le_bytes(data[HEAD_MAGIC.len()..HEAD_MAGIC.len() + 4].try_into().unwrap())
}

/// Parse a whole binary FBX file. Returns (root element, version); the
/// root has empty id and holds the top-level elements.
pub fn parse(data: &[u8]) -> Result<(FbxElem, u32), String> {
    let mut r = Reader::new(data);
    if r.read(HEAD_MAGIC.len())? != HEAD_MAGIC {
        return Err("Invalid header".into());
    }
    let fbx_version = read_uint(&mut r)?;
    let layout = init_version(fbx_version);
    let mut root_elems = Vec::new();
    while let Some(elem) = read_elem(&mut r, layout)? {
        root_elems.push(elem);
    }
    Ok((FbxElem { id: Vec::new(), props: Vec::new(), props_type: Vec::new(), elems: root_elems }, fbx_version))
}

pub fn parse_file(path: &std::path::Path) -> Result<(FbxElem, u32), String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    parse(&data)
}

// ---------------------------------------------------------------------
// zlib / DEFLATE decompression (RFC 1950 / 1951), self-contained.

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit: u32,
}

impl<'a> BitReader<'a> {
    fn bits(&mut self, n: u32) -> Result<u32, String> {
        let mut value = 0u32;
        for i in 0..n {
            if self.pos >= self.data.len() {
                return Err("deflate stream truncated".into());
            }
            let bit = (self.data[self.pos] >> self.bit) & 1;
            value |= (bit as u32) << i;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.pos += 1;
            }
        }
        Ok(value)
    }
    fn align_byte(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.pos += 1;
        }
    }
}

struct Huffman {
    // (code, length) -> symbol, canonical codes stored sorted for decode.
    codes: Vec<(u32, u32, u16)>,
    max_len: u32,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Huffman {
        let max_len = *lengths.iter().max().unwrap_or(&0) as u32;
        let mut bl_count = vec![0u32; (max_len + 1) as usize];
        for l in lengths {
            if *l > 0 {
                bl_count[*l as usize] += 1;
            }
        }
        let mut next_code = vec![0u32; (max_len + 1) as usize];
        let mut code = 0u32;
        for bits in 1..=max_len as usize {
            code = (code + bl_count[bits - 1]) << 1;
            next_code[bits] = code;
        }
        let mut codes = Vec::new();
        for (symbol, l) in lengths.iter().enumerate() {
            if *l > 0 {
                codes.push((next_code[*l as usize], *l as u32, symbol as u16));
                next_code[*l as usize] += 1;
            }
        }
        Huffman { codes, max_len }
    }
    fn decode(&self, br: &mut BitReader) -> Result<u16, String> {
        let mut code = 0u32;
        for len in 1..=self.max_len {
            code = (code << 1) | br.bits(1)?;
            for (c, l, symbol) in &self.codes {
                if *l == len && *c == code {
                    return Ok(*symbol);
                }
            }
        }
        Err("invalid huffman code in deflate stream".into())
    }
}

const LENGTH_BASE: [usize; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
    131, 163, 195, 227, 258,
];
const LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [usize; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

fn inflate_block(br: &mut BitReader, out: &mut Vec<u8>, lit: &Huffman, dist: &Huffman) -> Result<(), String> {
    loop {
        let symbol = lit.decode(br)?;
        match symbol {
            0..=255 => out.push(symbol as u8),
            256 => return Ok(()),
            257..=285 => {
                let idx = (symbol - 257) as usize;
                let length = LENGTH_BASE[idx] + br.bits(LENGTH_EXTRA[idx])? as usize;
                let dist_symbol = dist.decode(br)? as usize;
                if dist_symbol >= 30 {
                    return Err("invalid distance symbol".into());
                }
                let distance = DIST_BASE[dist_symbol] + br.bits(DIST_EXTRA[dist_symbol])? as usize;
                if distance > out.len() {
                    return Err("deflate distance too far back".into());
                }
                let start = out.len() - distance;
                for i in 0..length {
                    let byte = out[start + i];
                    out.push(byte);
                }
            }
            _ => return Err("invalid literal/length symbol".into()),
        }
    }
}

pub fn zlib_decompress(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 2 {
        return Err("zlib stream too short".into());
    }
    let (cmf, flg) = (data[0], data[1]);
    if cmf & 0x0f != 8 || ((cmf as u32) << 8 | flg as u32) % 31 != 0 {
        return Err("invalid zlib header".into());
    }
    if flg & 0x20 != 0 {
        return Err("preset dictionary not supported".into());
    }
    let mut br = BitReader { data: &data[2..], pos: 0, bit: 0 };
    let mut out = Vec::new();
    loop {
        let is_final = br.bits(1)? == 1;
        match br.bits(2)? {
            0 => {
                br.align_byte();
                if br.pos + 4 > br.data.len() {
                    return Err("stored block truncated".into());
                }
                let len = u16::from_le_bytes(br.data[br.pos..br.pos + 2].try_into().unwrap());
                let nlen = u16::from_le_bytes(br.data[br.pos + 2..br.pos + 4].try_into().unwrap());
                if len != !nlen {
                    return Err("stored block length check failed".into());
                }
                br.pos += 4;
                let len = len as usize;
                if br.pos + len > br.data.len() {
                    return Err("stored block truncated".into());
                }
                out.extend_from_slice(&br.data[br.pos..br.pos + len]);
                br.pos += len;
            }
            1 => {
                let mut lit_lengths = [0u8; 288];
                lit_lengths[0..144].fill(8);
                lit_lengths[144..256].fill(9);
                lit_lengths[256..280].fill(7);
                lit_lengths[280..288].fill(8);
                let lit = Huffman::new(&lit_lengths);
                let dist = Huffman::new(&[5u8; 30]);
                inflate_block(&mut br, &mut out, &lit, &dist)?;
            }
            2 => {
                let hlit = br.bits(5)? as usize + 257;
                let hdist = br.bits(5)? as usize + 1;
                let hclen = br.bits(4)? as usize + 4;
                const ORDER: [usize; 19] =
                    [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                let mut code_lengths = [0u8; 19];
                for i in 0..hclen {
                    code_lengths[ORDER[i]] = br.bits(3)? as u8;
                }
                let code_huff = Huffman::new(&code_lengths);
                let total = hlit + hdist;
                let mut lengths = vec![0u8; total];
                let mut i = 0;
                while i < total {
                    match code_huff.decode(&mut br)? {
                        s @ 0..=15 => {
                            lengths[i] = s as u8;
                            i += 1;
                        }
                        16 => {
                            if i == 0 {
                                return Err("repeat with no previous length".into());
                            }
                            let prev = lengths[i - 1];
                            let repeat = 3 + br.bits(2)? as usize;
                            for _ in 0..repeat {
                                if i >= total { return Err("length repeat overflow".into()); }
                                lengths[i] = prev;
                                i += 1;
                            }
                        }
                        17 => {
                            let repeat = 3 + br.bits(3)? as usize;
                            i += repeat;
                            if i > total { return Err("length repeat overflow".into()); }
                        }
                        18 => {
                            let repeat = 11 + br.bits(7)? as usize;
                            i += repeat;
                            if i > total { return Err("length repeat overflow".into()); }
                        }
                        _ => return Err("invalid code length symbol".into()),
                    }
                }
                let lit = Huffman::new(&lengths[..hlit]);
                let dist = Huffman::new(&lengths[hlit..]);
                inflate_block(&mut br, &mut out, &lit, &dist)?;
            }
            _ => return Err("invalid deflate block type".into()),
        }
        if is_final {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_fbx(version: u32) -> Vec<u8> {
        // One element "FBXVersion" with a single int32 prop, then sentinel.
        let mut out = HEAD_MAGIC.to_vec();
        out.extend_from_slice(&version.to_le_bytes());
        let header_len = if version < 7500 { 13 } else { 25 };
        let id = b"FBXVersion";
        let prop_len = 1 + 4;
        let elem_len = header_len + id.len() + prop_len;
        let end = (out.len() + elem_len) as u64;
        if version < 7500 {
            out.extend_from_slice(&(end as u32).to_le_bytes());
            out.extend_from_slice(&1u32.to_le_bytes());
            out.extend_from_slice(&(prop_len as u32).to_le_bytes());
            out.push(id.len() as u8);
        } else {
            out.extend_from_slice(&end.to_le_bytes());
            out.extend_from_slice(&1u64.to_le_bytes());
            out.extend_from_slice(&(prop_len as u64).to_le_bytes());
            out.push(id.len() as u8);
        }
        out.extend_from_slice(id);
        out.push(b'I');
        out.extend_from_slice(&(version as i32).to_le_bytes());
        out.extend_from_slice(&vec![0u8; header_len]);
        out
    }

    #[test]
    fn parse_both_layouts() {
        for version in [7400u32, 7500] {
            let data = build_fbx(version);
            assert_eq!(parse_version(&data), version);
            let (root, v) = parse(&data).unwrap();
            assert_eq!(v, version);
            assert_eq!(root.elems.len(), 1);
            assert_eq!(root.elems[0].id, b"FBXVersion");
            assert_eq!(root.elems[0].props[0], Prop::Int32(version as i32));
        }
        assert_eq!(parse_version(b"not fbx"), 0);
    }

    #[test]
    fn zlib_stored_block() {
        // zlib header 0x78 0x01, stored final block "hello", adler32.
        let mut data = vec![0x78, 0x01, 0x01, 0x05, 0x00, 0xfa, 0xff];
        data.extend_from_slice(b"hello");
        data.extend_from_slice(&[0x06, 0x2c, 0x02, 0x15]);
        assert_eq!(zlib_decompress(&data).unwrap(), b"hello");
    }
}
