//! Read/write .blend files: block headers, SDNA catalog decoding, typed field access by path, raw block access.
//!
//! Converted from upstream Blender `tools/modules/blendfile.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/modules/blendfile.py";
pub const ORIGINAL_LINES: u32 = 1108;
pub const STATUS: &str = "written-partial: gzip/zstd decompression and recompression on close are caller-supplied; header/block/DNA parsing and field access over the decompressed bytes are implemented";


use std::collections::BTreeMap;

pub const FILE_BUFFER_SIZE: usize = 1024 * 1024;
pub const MAGIC: &[u8] = b"BLENDER";
pub const ZSTD_MAGIC: &[u8] = &[0x28, 0xb5, 0x2f, 0xfd];
pub const GZIP_MAGIC: &[u8] = &[0x1f, 0x8b];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlendFileError(pub String);

impl std::fmt::Display for BlendFileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for BlendFileError {}

pub type Result<T> = std::result::Result<T, BlendFileError>;

fn err<T>(message: impl Into<String>) -> Result<T> {
    Err(BlendFileError(message.into()))
}

pub fn pad_up_4(offset: usize) -> usize {
    (offset + 3) & !3
}

// ---------------------------------------------------------------------
// File header (legacy 12-byte and format-version-1 17-byte forms).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlendFileHeader {
    pub magic: Vec<u8>,
    pub file_format_version: i64,
    pub pointer_size: usize,
    pub is_little_endian: bool,
    pub version: i64,
    pub endian_index: usize,
    pub endian_str: &'static str,
    /// Bytes consumed by the header.
    pub header_size: usize,
}

impl BlendFileHeader {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 12 || &data[..7] != MAGIC {
            return err(format!(
                "invalid first bytes {:?}",
                String::from_utf8_lossy(&data[..data.len().min(7)])
            ));
        }
        let byte7 = data[7];
        let (file_format_version, pointer_size, is_little_endian, version, header_size) =
            if byte7 == b'_' || byte7 == b'-' {
                let pointer_size = if byte7 == b'_' { 4 } else { 8 };
                let is_little_endian = match data[8] {
                    b'v' => true,
                    b'V' => false,
                    other => return err(format!("invalid endian indicator {:?}", other as char)),
                };
                let version: i64 = std::str::from_utf8(&data[9..12])
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| BlendFileError("invalid version".into()))?;
                (0, pointer_size, is_little_endian, version, 12)
            } else {
                if data.len() < 17 {
                    return err("invalid file header");
                }
                let header_size: i64 = std::str::from_utf8(&data[7..9])
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| BlendFileError("invalid file header".into()))?;
                if header_size != 17 {
                    return err(format!("unknown file header size {header_size}"));
                }
                if data[9] != b'-' {
                    return err("invalid file header");
                }
                let file_format_version: i64 = std::str::from_utf8(&data[10..12])
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| BlendFileError("invalid file header".into()))?;
                if file_format_version != 1 {
                    return err(format!(
                        "unsupported file format version {file_format_version}"
                    ));
                }
                if data[12] != b'v' {
                    return err("invalid file header");
                }
                let version: i64 = std::str::from_utf8(&data[13..17])
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| BlendFileError("invalid version".into()))?;
                (1, 8, true, version, 17)
            };
        Ok(Self {
            magic: MAGIC.to_vec(),
            file_format_version,
            pointer_size,
            is_little_endian,
            version,
            endian_index: if is_little_endian { 0 } else { 1 },
            endian_str: if is_little_endian { "<" } else { ">" },
            header_size,
        })
    }

    pub fn block_header_size(&self) -> usize {
        if self.file_format_version == 1 {
            32 // 4s i Q q q
        } else if self.pointer_size == 4 {
            20 // 4s i I i i
        } else {
            24 // 4s i Q i i
        }
    }
}

// ---------------------------------------------------------------------
// Block headers (BHead4 / SmallBHead8 / LargeBHead8 unified).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockHeader {
    pub code: String,
    pub size: i64,
    pub addr_old: u64,
    pub sdna_index: i64,
    pub count: i64,
    /// Offset of the block payload in the file.
    pub file_offset: usize,
}

fn read_u16(data: &[u8], offset: usize, little: bool) -> u16 {
    let bytes = [data[offset], data[offset + 1]];
    if little { u16::from_le_bytes(bytes) } else { u16::from_be_bytes(bytes) }
}
fn read_i32(data: &[u8], offset: usize, little: bool) -> i32 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&data[offset..offset + 4]);
    if little { i32::from_le_bytes(bytes) } else { i32::from_be_bytes(bytes) }
}
fn read_u32(data: &[u8], offset: usize, little: bool) -> u32 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&data[offset..offset + 4]);
    if little { u32::from_le_bytes(bytes) } else { u32::from_be_bytes(bytes) }
}
fn read_i64(data: &[u8], offset: usize, little: bool) -> i64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[offset..offset + 8]);
    if little { i64::from_le_bytes(bytes) } else { i64::from_be_bytes(bytes) }
}
fn read_u64(data: &[u8], offset: usize, little: bool) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[offset..offset + 8]);
    if little { u64::from_le_bytes(bytes) } else { u64::from_be_bytes(bytes) }
}

pub fn parse_block_header(
    header: &BlendFileHeader,
    data: &[u8],
    offset: usize,
) -> Result<BlockHeader> {
    let size_needed = header.block_header_size();
    let available = data.len().saturating_sub(offset);
    if available != size_needed && available < size_needed {
        // Legacy truncated ENDB: 4sI.
        if available == 8 && &data[offset..offset + 4] == b"ENDB" {
            return Ok(BlockHeader {
                code: "ENDB".into(),
                size: 0,
                addr_old: 0,
                sdna_index: 0,
                count: 0,
                file_offset: offset + 8,
            });
        }
        return err("invalid block header size");
    }
    let little = header.is_little_endian;
    let code_raw = &data[offset..offset + 4];
    let code_end = code_raw.iter().position(|b| *b == 0).unwrap_or(4);
    let code = String::from_utf8_lossy(&code_raw[..code_end]).into_owned();
    let (size, addr_old, sdna_index, count) = if header.file_format_version == 1 {
        (
            read_i64(data, offset + 16, little),
            read_u64(data, offset + 8, little),
            read_i32(data, offset + 4, little) as i64,
            read_i64(data, offset + 24, little),
        )
    } else if header.pointer_size == 4 {
        (
            read_i32(data, offset + 4, little) as i64,
            read_u32(data, offset + 8, little) as u64,
            read_i32(data, offset + 12, little) as i64,
            read_i32(data, offset + 16, little) as i64,
        )
    } else {
        (
            read_i32(data, offset + 4, little) as i64,
            read_u64(data, offset + 8, little),
            read_i32(data, offset + 16, little) as i64,
            read_i32(data, offset + 20, little) as i64,
        )
    };
    Ok(BlockHeader {
        code,
        size,
        addr_old,
        sdna_index,
        count,
        file_offset: offset + size_needed,
    })
}

// ---------------------------------------------------------------------
// DNA names/fields/structs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnaName {
    pub name_full: String,
    pub name_only: String,
    pub is_pointer: bool,
    pub is_method_pointer: bool,
    pub array_size: usize,
}

impl DnaName {
    pub fn new(name_full: &str) -> Self {
        Self {
            name_only: Self::calc_name_only(name_full),
            is_pointer: name_full.contains('*'),
            is_method_pointer: name_full.contains("(*"),
            array_size: Self::calc_array_size(name_full),
            name_full: name_full.to_string(),
        }
    }

    pub fn as_reference(&self, parent: Option<&str>) -> String {
        match parent {
            None => self.name_only.clone(),
            Some(parent) => format!("{parent}.{}", self.name_only),
        }
    }

    fn calc_name_only(name_full: &str) -> String {
        let stripped = name_full.trim_matches(['*', '(', ')']);
        match stripped.find('[') {
            Some(i) => stripped[..i].to_string(),
            None => stripped.to_string(),
        }
    }

    fn calc_array_size(name_full: &str) -> usize {
        let mut result = 1usize;
        let mut rest = name_full;
        while let Some(open) = rest.find('[') {
            let Some(close) = rest[open..].find(']') else { break };
            if let Ok(n) = rest[open + 1..open + close].parse::<usize>() {
                result *= n;
            }
            rest = &rest[open + close + 1..];
        }
        result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnaField {
    /// Index into the catalog's type list.
    pub dna_type_index: usize,
    pub dna_name: DnaName,
    pub dna_size: usize,
    pub dna_offset: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnaStruct {
    pub dna_type_id: String,
    pub size: usize,
    pub fields: Vec<DnaField>,
    pub field_from_name: BTreeMap<String, usize>,
}

impl DnaStruct {
    pub fn new(dna_type_id: &str) -> Self {
        Self {
            dna_type_id: dna_type_id.to_string(),
            size: 0,
            fields: Vec::new(),
            field_from_name: BTreeMap::new(),
        }
    }
}

/// The SDNA catalog: all types, the struct subset (indices into
/// `types`) and name -> SDNA index.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DnaCatalog {
    pub types: Vec<DnaStruct>,
    pub structs: Vec<usize>,
    pub sdna_index_from_id: BTreeMap<String, usize>,
}

impl DnaCatalog {
    pub fn struct_at(&self, sdna_index: usize) -> Option<&DnaStruct> {
        self.structs.get(sdna_index).and_then(|i| self.types.get(*i))
    }
}

/// Decode the DNA1 block payload into a catalog.
pub fn decode_structs(header: &BlendFileHeader, data: &[u8]) -> Result<DnaCatalog> {
    let little = header.is_little_endian;
    let need = |offset: usize, len: usize| -> Result<()> {
        if offset + len <= data.len() {
            Ok(())
        } else {
            err("truncated DNA1 block")
        }
    };
    // Skip "SDNA" + "NAME".
    let mut offset = 8usize;
    need(offset, 4)?;
    let names_len = read_u32(data, offset, little) as usize;
    offset += 4;
    let mut names = Vec::new();
    for _ in 0..names_len {
        let name = read_data0_offset(data, offset)?;
        offset += name.len() + 1;
        names.push(DnaName::new(&name));
    }
    offset = pad_up_4(offset) + 4; // "TYPE"
    need(offset, 4)?;
    let types_len = read_u32(data, offset, little) as usize;
    offset += 4;
    let mut types: Vec<DnaStruct> = Vec::new();
    for _ in 0..types_len {
        let type_id = read_data0_offset(data, offset)?;
        offset += type_id.len() + 1;
        types.push(DnaStruct::new(&type_id));
    }
    offset = pad_up_4(offset) + 4; // "TLEN"
    for i in 0..types_len {
        need(offset, 2)?;
        types[i].size = read_u16(data, offset, little) as usize;
        offset += 2;
    }
    offset = pad_up_4(offset) + 4; // "STRC"
    need(offset, 4)?;
    let structs_len = read_u32(data, offset, little) as usize;
    offset += 4;
    let mut structs = Vec::new();
    let mut sdna_index_from_id = BTreeMap::new();
    for sdna_index in 0..structs_len {
        need(offset, 4)?;
        let struct_type_index = read_u16(data, offset, little) as usize;
        let fields_len = read_u16(data, offset + 2, little) as usize;
        offset += 4;
        if struct_type_index >= types.len() {
            return err("DNA struct type index out of range");
        }
        sdna_index_from_id.insert(types[struct_type_index].dna_type_id.clone(), sdna_index);
        structs.push(struct_type_index);
        let mut dna_offset = 0usize;
        let mut fields = Vec::new();
        let mut field_from_name = BTreeMap::new();
        for _ in 0..fields_len {
            need(offset, 4)?;
            let field_type_index = read_u16(data, offset, little) as usize;
            let field_name_index = read_u16(data, offset + 2, little) as usize;
            offset += 4;
            if field_type_index >= types.len() || field_name_index >= names.len() {
                return err("DNA field index out of range");
            }
            let dna_name = names[field_name_index].clone();
            let dna_size = if dna_name.is_pointer || dna_name.is_method_pointer {
                header.pointer_size * dna_name.array_size
            } else {
                types[field_type_index].size * dna_name.array_size
            };
            field_from_name.insert(dna_name.name_only.clone(), fields.len());
            fields.push(DnaField {
                dna_type_index: field_type_index,
                dna_name,
                dna_size,
                dna_offset,
            });
            dna_offset += dna_size;
        }
        types[struct_type_index].fields = fields;
        types[struct_type_index].field_from_name = field_from_name;
    }
    Ok(DnaCatalog { types, structs, sdna_index_from_id })
}

// ---------------------------------------------------------------------
// Typed values and DNA IO.

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    UInt(u64),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    Pointer(u64),
    List(Vec<Value>),
}

impl Value {
    pub fn display(&self) -> String {
        match self {
            Self::Int(v) => v.to_string(),
            Self::UInt(v) => v.to_string(),
            Self::Float(v) => v.to_string(),
            Self::Str(v) => v.clone(),
            Self::Bytes(v) => String::from_utf8_lossy(v).into_owned(),
            Self::Pointer(v) => v.to_string(),
            Self::List(v) => format!(
                "[{}]",
                v.iter().map(|x| x.display()).collect::<Vec<_>>().join(", ")
            ),
        }
    }
}

pub fn read_data0(data: &[u8]) -> &[u8] {
    match data.iter().position(|b| *b == 0) {
        Some(i) => &data[..i],
        None => data,
    }
}

pub fn read_data0_offset(data: &[u8], offset: usize) -> Result<String> {
    if offset >= data.len() {
        return err("string offset out of range");
    }
    Ok(String::from_utf8_lossy(read_data0(&data[offset..])).into_owned())
}

pub struct DnaIo;

impl DnaIo {
    fn take<'a>(data: &'a [u8], pos: &mut usize, len: usize) -> Result<&'a [u8]> {
        if *pos + len > data.len() {
            return err("read past end of blend data");
        }
        let slice = &data[*pos..*pos + len];
        *pos += len;
        Ok(slice)
    }

    pub fn read_uchar(data: &[u8], pos: &mut usize) -> Result<u8> {
        Ok(Self::take(data, pos, 1)?[0])
    }
    pub fn read_char(data: &[u8], pos: &mut usize) -> Result<i8> {
        Ok(Self::take(data, pos, 1)?[0] as i8)
    }
    pub fn read_ushort(data: &[u8], pos: &mut usize, header: &BlendFileHeader) -> Result<u16> {
        let at = *pos;
        Self::take(data, pos, 2)?;
        Ok(read_u16(data, at, header.is_little_endian))
    }
    pub fn read_short(data: &[u8], pos: &mut usize, header: &BlendFileHeader) -> Result<i16> {
        Ok(Self::read_ushort(data, pos, header)? as i16)
    }
    pub fn read_uint(data: &[u8], pos: &mut usize, header: &BlendFileHeader) -> Result<u32> {
        let at = *pos;
        Self::take(data, pos, 4)?;
        Ok(read_u32(data, at, header.is_little_endian))
    }
    pub fn read_int(data: &[u8], pos: &mut usize, header: &BlendFileHeader) -> Result<i32> {
        Ok(Self::read_uint(data, pos, header)? as i32)
    }
    pub fn read_float(data: &[u8], pos: &mut usize, header: &BlendFileHeader) -> Result<f32> {
        Ok(f32::from_bits(Self::read_uint(data, pos, header)?))
    }
    pub fn read_ulong(data: &[u8], pos: &mut usize, header: &BlendFileHeader) -> Result<u64> {
        let at = *pos;
        Self::take(data, pos, 8)?;
        Ok(read_u64(data, at, header.is_little_endian))
    }
    pub fn read_pointer(data: &[u8], pos: &mut usize, header: &BlendFileHeader) -> Result<u64> {
        match header.pointer_size {
            4 => Ok(Self::read_uint(data, pos, header)? as u64),
            8 => Self::read_ulong(data, pos, header),
            other => err(format!("unsupported pointer size {other}")),
        }
    }
    pub fn read_bytes(data: &[u8], pos: &mut usize, length: usize) -> Result<Vec<u8>> {
        Ok(Self::take(data, pos, length)?.to_vec())
    }
    pub fn read_bytes0(data: &[u8], pos: &mut usize, length: usize) -> Result<Vec<u8>> {
        Ok(read_data0(&Self::read_bytes(data, pos, length)?).to_vec())
    }
    pub fn read_string(data: &[u8], pos: &mut usize, length: usize) -> Result<String> {
        Ok(String::from_utf8_lossy(&Self::read_bytes(data, pos, length)?).into_owned())
    }
    pub fn read_string0(data: &[u8], pos: &mut usize, length: usize) -> Result<String> {
        Ok(String::from_utf8_lossy(&Self::read_bytes0(data, pos, length)?).into_owned())
    }

    /// Read one field value. Unsupported struct types error with the
    /// type id, which recursive iteration turns into `<Type>` markers.
    #[allow(clippy::too_many_arguments)]
    pub fn read_data(
        data: &[u8],
        pos: &mut usize,
        header: &BlendFileHeader,
        is_pointer: bool,
        dna_type_id: &str,
        dna_size: usize,
        array_size: usize,
        use_str: bool,
        use_str_nil: bool,
    ) -> Result<Value> {
        if is_pointer {
            return Ok(Value::Pointer(Self::read_pointer(data, pos, header)?));
        }
        fn list<T>(values: Vec<T>, wrap: impl Fn(T) -> Value, array_size: usize) -> Value {
            if array_size > 1 {
                Value::List(values.into_iter().map(wrap).collect())
            } else {
                wrap(values.into_iter().next().unwrap())
            }
        }
        match dna_type_id {
            "int" => {
                let mut values = Vec::new();
                for _ in 0..array_size.max(1) {
                    values.push(Self::read_int(data, pos, header)? as i64);
                }
                Ok(list(values, Value::Int, array_size))
            }
            "short" => {
                let mut values = Vec::new();
                for _ in 0..array_size.max(1) {
                    values.push(Self::read_short(data, pos, header)? as i64);
                }
                Ok(list(values, Value::Int, array_size))
            }
            "ushort" => {
                let mut values = Vec::new();
                for _ in 0..array_size.max(1) {
                    values.push(Self::read_ushort(data, pos, header)? as u64);
                }
                Ok(list(values, Value::UInt, array_size))
            }
            "uint64_t" => {
                let mut values = Vec::new();
                for _ in 0..array_size.max(1) {
                    values.push(Self::read_ulong(data, pos, header)?);
                }
                Ok(list(values, Value::UInt, array_size))
            }
            "float" => {
                let mut values = Vec::new();
                for _ in 0..array_size.max(1) {
                    values.push(Self::read_float(data, pos, header)? as f64);
                }
                Ok(list(values, Value::Float, array_size))
            }
            "char" => {
                if dna_size == 1 && array_size <= 1 {
                    return Ok(Value::Int(Self::read_char(data, pos)? as i64));
                }
                if use_str {
                    if use_str_nil {
                        Ok(Value::Str(Self::read_string0(data, pos, array_size)?))
                    } else {
                        Ok(Value::Str(Self::read_string(data, pos, array_size)?))
                    }
                } else if use_str_nil {
                    Ok(Value::Bytes(Self::read_bytes0(data, pos, array_size)?))
                } else {
                    Ok(Value::Bytes(Self::read_bytes(data, pos, array_size)?))
                }
            }
            "uchar" => {
                let mut values = Vec::new();
                for _ in 0..array_size.max(1) {
                    values.push(Self::read_uchar(data, pos)? as u64);
                }
                Ok(list(values, Value::UInt, array_size))
            }
            other => err(format!("Reading {other:?} type is not implemented")),
        }
    }

    /// Write a string/bytes into a char field, NUL-terminated and
    /// truncated to the field length (upstream writes no padding).
    pub fn write_string(data: &mut [u8], pos: usize, value: &str, field_len: usize) -> Result<()> {
        Self::write_bytes(data, pos, value.as_bytes(), field_len)
    }

    pub fn write_bytes(data: &mut [u8], pos: usize, value: &[u8], field_len: usize) -> Result<()> {
        let written: Vec<u8> = if value.len() >= field_len {
            value[..field_len].to_vec()
        } else {
            let mut v = value.to_vec();
            v.push(0);
            v
        };
        if pos + written.len() > data.len() {
            return err("write past end of blend data");
        }
        data[pos..pos + written.len()].copy_from_slice(&written);
        Ok(())
    }
}

/// Adler-32 as used by the data hash (zlib-compatible).
pub fn adler32(data: &[u8], mut hash: u32) -> u32 {
    const MOD: u32 = 65521;
    let mut a = hash & 0xffff;
    let mut b = (hash >> 16) & 0xffff;
    for byte in data {
        a = (a + *byte as u32) % MOD;
        b = (b + a) % MOD;
    }
    hash = (b << 16) | a;
    hash
}

// ---------------------------------------------------------------------
// Field paths.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathElem {
    Name(String),
    Index(usize),
}

pub fn path_from_names(names: &[&str]) -> Vec<PathElem> {
    names.iter().map(|n| PathElem::Name(n.to_string())).collect()
}

// ---------------------------------------------------------------------
// BlendFile.

#[derive(Debug, Clone)]
pub struct BlendFile {
    pub data: Vec<u8>,
    pub filepath_orig: Option<String>,
    pub header: BlendFileHeader,
    pub blocks: Vec<BlockHeader>,
    pub catalog: DnaCatalog,
    pub code_index: BTreeMap<String, Vec<usize>>,
    pub block_from_offset: BTreeMap<u64, usize>,
    pub is_modified: bool,
    pub is_compressed: bool,
}

impl BlendFile {
    pub fn parse(data: Vec<u8>) -> Result<Self> {
        let header = BlendFileHeader::parse(&data)?;
        let mut blocks = Vec::new();
        let mut catalog = DnaCatalog::default();
        let mut offset = header.header_size;
        loop {
            let block = parse_block_header(&header, &data, offset)?;
            let payload_start = block.file_offset;
            let payload_end = payload_start + block.size.max(0) as usize;
            if payload_end > data.len() {
                return err("block extends past end of file");
            }
            if block.code == "DNA1" {
                catalog = decode_structs(&header, &data[payload_start..payload_end])?;
            }
            let is_end = block.code == "ENDB";
            blocks.push(block);
            if is_end {
                break;
            }
            offset = payload_end;
        }
        if catalog.structs.is_empty() {
            return err("No DNA1 block in file, this is not a valid .blend file!");
        }
        let mut code_index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut block_from_offset = BTreeMap::new();
        for (i, block) in blocks.iter().enumerate() {
            code_index.entry(block.code.clone()).or_default().push(i);
            if block.code != "ENDB" {
                block_from_offset.insert(block.addr_old, i);
            }
        }
        Ok(Self {
            data,
            filepath_orig: None,
            header,
            blocks,
            catalog,
            code_index,
            block_from_offset,
            is_modified: false,
            is_compressed: false,
        })
    }

    pub fn find_blocks_from_code(&self, code: &str) -> Vec<usize> {
        self.code_index.get(code).cloned().unwrap_or_default()
    }

    pub fn find_block_from_offset(&self, offset: u64) -> Option<usize> {
        self.block_from_offset.get(&offset).copied()
    }

    pub fn dna_type(&self, block: &BlockHeader) -> Option<&DnaStruct> {
        self.catalog.struct_at(block.sdna_index as usize)
    }

    pub fn dna_type_name(&self, block: &BlockHeader) -> Option<String> {
        self.dna_type(block).map(|s| s.dna_type_id.clone())
    }

    pub fn ensure_subtype_smaller(&self, current: usize, next: usize) -> Result<()> {
        let current_size = self.catalog.struct_at(current).map(|s| s.size).unwrap_or(0);
        let next_size = self.catalog.struct_at(next).map(|s| s.size).unwrap_or(0);
        if current_size > next_size {
            let current_name = self
                .catalog
                .struct_at(current)
                .map(|s| s.dna_type_id.clone())
                .unwrap_or_default();
            let next_name = self
                .catalog
                .struct_at(next)
                .map(|s| s.dna_type_id.clone())
                .unwrap_or_default();
            return err(format!(
                "cant refine to smaller type ({current_name} -> {next_name})"
            ));
        }
        Ok(())
    }

    pub fn refine_type(&mut self, block_index: usize, dna_type_id: &str) -> Result<()> {
        let next = *self
            .catalog
            .sdna_index_from_id
            .get(dna_type_id)
            .ok_or_else(|| BlendFileError(format!("unknown DNA type {dna_type_id:?}")))?;
        let current = self.blocks[block_index].sdna_index as usize;
        self.ensure_subtype_smaller(current, next)?;
        self.blocks[block_index].sdna_index = next as i64;
        Ok(())
    }

    /// Resolve a field path inside a struct starting at `pos`;
    /// advances `pos` to the field and returns it (cloned) with its
    /// type id. `None` when a name is not found.
    fn field_from_path(
        &self,
        dna_struct: &DnaStruct,
        pos: &mut usize,
        path: &[PathElem],
    ) -> Option<(DnaField, String)> {
        let (name, index, tail) = match path.first()? {
            PathElem::Name(name) => {
                if let Some(PathElem::Index(index)) = path.get(1) {
                    (name.clone(), *index, &path[2..])
                } else {
                    (name.clone(), 0, &path[1..])
                }
            }
            PathElem::Index(_) => return None,
        };
        let field_index = *dna_struct.field_from_name.get(&name)?;
        let field = dna_struct.fields[field_index].clone();
        *pos += field.dna_offset;
        if index != 0 {
            let index_offset = if field.dna_name.is_pointer {
                self.header.pointer_size * index
            } else {
                self.catalog.types[field.dna_type_index].size * index
            };
            if index_offset >= field.dna_size {
                return None;
            }
            *pos += index_offset;
        }
        if tail.is_empty() {
            let type_id = self.catalog.types[field.dna_type_index].dna_type_id.clone();
            Some((field, type_id))
        } else {
            let inner = &self.catalog.types[field.dna_type_index];
            self.field_from_path(inner, pos, tail)
        }
    }

    fn block_base(&self, block: &BlockHeader, base_index: usize) -> Result<usize> {
        let mut offset = block.file_offset;
        if base_index != 0 {
            if base_index as i64 >= block.count {
                return err("base_index out of range");
            }
            offset += (block.size / block.count.max(1)) as usize * base_index;
        }
        Ok(offset)
    }

    /// `(file offset, array size)` of a field.
    pub fn get_file_offset(
        &self,
        block_index: usize,
        path: &[PathElem],
        sdna_index_refine: Option<usize>,
        base_index: usize,
    ) -> Result<Option<(usize, usize)>> {
        let block = &self.blocks[block_index];
        let mut pos = self.block_base(block, base_index)?;
        let sdna_index = match sdna_index_refine {
            None => block.sdna_index as usize,
            Some(next) => {
                self.ensure_subtype_smaller(block.sdna_index as usize, next)?;
                next
            }
        };
        let dna_struct = self
            .catalog
            .struct_at(sdna_index)
            .ok_or_else(|| BlendFileError("invalid SDNA index".into()))?;
        Ok(self
            .field_from_path(dna_struct, &mut pos, path)
            .map(|(field, _)| (pos, field.dna_name.array_size)))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn get(
        &self,
        block_index: usize,
        path: &[PathElem],
        default: Option<Value>,
        sdna_index_refine: Option<usize>,
        use_nil: bool,
        use_str: bool,
        base_index: usize,
    ) -> Result<Value> {
        let block = &self.blocks[block_index];
        let mut pos = self.block_base(block, base_index)?;
        let sdna_index = match sdna_index_refine {
            None => block.sdna_index as usize,
            Some(next) => {
                self.ensure_subtype_smaller(block.sdna_index as usize, next)?;
                next
            }
        };
        let dna_struct = self
            .catalog
            .struct_at(sdna_index)
            .ok_or_else(|| BlendFileError("invalid SDNA index".into()))?
            .clone();
        let Some((field, type_id)) = self.field_from_path(&dna_struct, &mut pos, path) else {
            return match default {
                Some(value) => Ok(value),
                None => err(format!(
                    "{path:?} not found in {:?} ({:?})",
                    dna_struct
                        .fields
                        .iter()
                        .map(|f| f.dna_name.name_only.clone())
                        .collect::<Vec<_>>(),
                    dna_struct.dna_type_id
                )),
            };
        };
        DnaIo::read_data(
            &self.data,
            &mut pos,
            &self.header,
            field.dna_name.is_pointer,
            &type_id,
            field.dna_size,
            field.dna_name.array_size,
            use_str,
            use_nil,
        )
        .map_err(|_| {
            BlendFileError(format!(
                "{path:?} exists, but cannot resolve field {:?} of type {type_id:?}",
                field.dna_name.name_only
            ))
        })
    }

    /// Raw typed array view of a block's payload.
    pub fn get_raw_data(
        &self,
        block_index: usize,
        dna_type_id: &str,
        base_index: usize,
    ) -> Result<Value> {
        let dna_size = match dna_type_id {
            "char" | "uchar" => 1,
            "short" | "ushort" => 2,
            "int" | "uint" | "float" => 4,
            "int64_t" | "uint64_t" | "double" => 8,
            other => {
                return err(format!("Cannot read raw data of type {other:?}"));
            }
        };
        let block = &self.blocks[block_index];
        let array_size = (block.size.max(0) as usize) / dna_size;
        if base_index >= array_size && array_size > 0 {
            return err("base_index out of range");
        }
        let mut pos = block.file_offset + dna_size * base_index;
        // uint/double/int64 have no direct DNA_IO reader upstream for
        // raw blocks beyond the shared table; map to nearest reader.
        let reader_type = match dna_type_id {
            "uint" => "int",
            "double" => "float",
            "int64_t" => "uint64_t",
            other => other,
        };
        DnaIo::read_data(
            &self.data,
            &mut pos,
            &self.header,
            false,
            reader_type,
            dna_size * array_size,
            array_size,
            false,
            false,
        )
    }

    /// Recursive `(path, value)` iteration; struct fields that cannot
    /// be read directly are descended into, unknown types yield
    /// `<Type>` markers.
    pub fn get_recursive_iter(
        &self,
        block_index: usize,
        path: &[PathElem],
        use_nil: bool,
        use_str: bool,
    ) -> Vec<(Vec<PathElem>, Value)> {
        match self.get(block_index, path, None, None, use_nil, use_str, 0) {
            Ok(value) => vec![(path.to_vec(), value)],
            Err(_) => {
                // Find the field to learn its type.
                let block = &self.blocks[block_index];
                let Some(dna_struct) = self.dna_type(block).cloned() else {
                    return Vec::new();
                };
                let mut pos = block.file_offset;
                let Some((field, type_id)) = self.field_from_path(&dna_struct, &mut pos, path)
                else {
                    return Vec::new();
                };
                let Some(struct_index) = self.catalog.sdna_index_from_id.get(&type_id).copied()
                else {
                    return vec![(path.to_vec(), Value::Str(format!("<{type_id}>")))];
                };
                let inner = self.catalog.struct_at(struct_index).cloned().unwrap();
                let mut out = Vec::new();
                if field.dna_name.array_size > 1 {
                    for index in 0..field.dna_name.array_size {
                        for inner_field in &inner.fields {
                            let mut sub = path.to_vec();
                            sub.push(PathElem::Index(index));
                            sub.push(PathElem::Name(inner_field.dna_name.name_only.clone()));
                            out.extend(self.get_recursive_iter(block_index, &sub, use_nil, use_str));
                        }
                    }
                } else {
                    for inner_field in &inner.fields {
                        let mut sub = path.to_vec();
                        sub.push(PathElem::Name(inner_field.dna_name.name_only.clone()));
                        out.extend(self.get_recursive_iter(block_index, &sub, use_nil, use_str));
                    }
                }
                out
            }
        }
    }

    pub fn items_recursive_iter(
        &self,
        block_index: usize,
        use_nil: bool,
    ) -> Vec<(Vec<PathElem>, Value)> {
        let mut out = Vec::new();
        for key in self.keys(block_index) {
            out.extend(self.get_recursive_iter(
                block_index,
                &[PathElem::Name(key)],
                use_nil,
                false,
            ));
        }
        out
    }

    /// Stable-ish block hash: Adler-32 over non-pointer field values.
    pub fn get_data_hash(&self, block_index: usize, seed: u32) -> u32 {
        let mut hash = seed;
        for (path, value) in self.items_recursive_iter(block_index, true) {
            let is_pointer = self
                .get_file_offset(block_index, &path, None, 0)
                .ok()
                .flatten()
                .map(|_| {
                    let block = &self.blocks[block_index];
                    let mut pos = block.file_offset;
                    self.dna_type(block)
                        .and_then(|s| self.field_from_path(s, &mut pos, &path))
                        .map(|(field, _)| field.dna_name.is_pointer)
                        .unwrap_or(false)
                })
                .unwrap_or(false);
            if !is_pointer {
                hash = adler32(value.display().as_bytes(), hash);
            }
        }
        hash
    }

    /// Set a char field (only supported write upstream).
    pub fn set(
        &mut self,
        block_index: usize,
        path: &[PathElem],
        value: &Value,
        sdna_index_refine: Option<usize>,
    ) -> Result<()> {
        let block = self.blocks[block_index].clone();
        let mut pos = block.file_offset;
        let sdna_index = match sdna_index_refine {
            None => block.sdna_index as usize,
            Some(next) => {
                self.ensure_subtype_smaller(block.sdna_index as usize, next)?;
                next
            }
        };
        let dna_struct = self
            .catalog
            .struct_at(sdna_index)
            .ok_or_else(|| BlendFileError("invalid SDNA index".into()))?
            .clone();
        let Some((field, type_id)) = self.field_from_path(&dna_struct, &mut pos, path) else {
            return err(format!("{path:?} not found in {:?}", dna_struct.dna_type_id));
        };
        if type_id != "char" {
            return err(format!(
                "Setting {type_id:?} is not yet supported for {:?}",
                field.dna_name.name_only
            ));
        }
        self.is_modified = true;
        match value {
            Value::Str(text) => {
                DnaIo::write_string(&mut self.data, pos, text, field.dna_name.array_size)
            }
            Value::Bytes(bytes) => {
                DnaIo::write_bytes(&mut self.data, pos, bytes, field.dna_name.array_size)
            }
            other => err(format!("cannot write {other:?} to char field")),
        }
    }

    /// Resolve a pointer field to its block index (None for null).
    pub fn get_pointer(
        &self,
        block_index: usize,
        path: &[PathElem],
        base_index: usize,
    ) -> Result<Option<usize>> {
        match self.get(block_index, path, None, None, true, true, base_index)? {
            Value::Pointer(0) => Ok(None),
            Value::Pointer(addr) => Ok(self.find_block_from_offset(addr)),
            _ => Ok(None),
        }
    }

    pub fn keys(&self, block_index: usize) -> Vec<String> {
        self.dna_type(&self.blocks[block_index])
            .map(|s| s.fields.iter().map(|f| f.dna_name.name_only.clone()).collect())
            .unwrap_or_default()
    }

    pub fn values(&self, block_index: usize) -> Vec<Value> {
        self.keys(block_index)
            .into_iter()
            .map(|key| {
                self.get(block_index, &[PathElem::Name(key.clone())], None, None, true, false, 0)
                    .unwrap_or_else(|_| Value::Str(format!("<{key}>")))
            })
            .collect()
    }

    pub fn items(&self, block_index: usize) -> Vec<(String, Value)> {
        self.keys(block_index)
            .into_iter()
            .map(|key| {
                let value = self
                    .get(block_index, &[PathElem::Name(key.clone())], None, None, true, false, 0)
                    .unwrap_or_else(|_| Value::Str(format!("<{key}>")));
                (key, value)
            })
            .collect()
    }

    pub fn block_display(&self, block_index: usize) -> String {
        let block = &self.blocks[block_index];
        format!(
            "<BlendFileBlock.{} ({}), size={} at {:#x}>",
            self.dna_type_name(block).unwrap_or_default(),
            block.code,
            block.size,
            block.addr_old
        )
    }

    /// What closing must do: recompress (gzip, caller) only when the
    /// file was modified and originally compressed.
    pub fn close_plan(&self) -> ClosePlan {
        if self.is_modified && self.is_compressed {
            ClosePlan::RecompressGzip {
                filepath: self.filepath_orig.clone().unwrap_or_default(),
                buffer_size: FILE_BUFFER_SIZE,
            }
        } else {
            ClosePlan::JustClose
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClosePlan {
    JustClose,
    RecompressGzip { filepath: String, buffer_size: usize },
}

// ---------------------------------------------------------------------
// Raw access (no DNA).

#[derive(Debug, Clone)]
pub struct BlendFileRaw {
    pub data: Vec<u8>,
    pub filepath_orig: Option<String>,
    pub header: BlendFileHeader,
    pub blocks: Vec<BlockHeader>,
    pub code_index: BTreeMap<String, Vec<usize>>,
    pub block_from_offset: BTreeMap<u64, usize>,
    pub is_modified: bool,
    pub is_compressed: bool,
}

impl BlendFileRaw {
    pub fn parse(data: Vec<u8>) -> Result<Self> {
        let header = BlendFileHeader::parse(&data)?;
        let mut blocks = Vec::new();
        let mut offset = header.header_size;
        loop {
            let block = parse_block_header(&header, &data, offset)?;
            let payload_end = block.file_offset + block.size.max(0) as usize;
            if payload_end > data.len() {
                return err("block extends past end of file");
            }
            let is_end = block.code == "ENDB";
            blocks.push(block);
            if is_end {
                break;
            }
            offset = payload_end;
        }
        let mut code_index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut block_from_offset = BTreeMap::new();
        for (i, block) in blocks.iter().enumerate() {
            code_index.entry(block.code.clone()).or_default().push(i);
            if block.code != "ENDB" {
                block_from_offset.insert(block.addr_old, i);
            }
        }
        Ok(Self {
            data,
            filepath_orig: None,
            header,
            blocks,
            code_index,
            block_from_offset,
            is_modified: false,
            is_compressed: false,
        })
    }

    pub fn find_blocks_from_code(&self, code: &str) -> Vec<usize> {
        self.code_index.get(code).cloned().unwrap_or_default()
    }

    pub fn find_block_from_offset(&self, offset: u64) -> Option<usize> {
        self.block_from_offset.get(&offset).copied()
    }

    /// Header-fields hash for a raw block.
    pub fn get_data_hash(&self, block_index: usize, seed: u32) -> u32 {
        let block = &self.blocks[block_index];
        let mut hash = seed;
        hash = adler32(format!("{:?}", block.code.as_bytes()).as_bytes(), hash);
        hash = adler32(block.size.to_string().as_bytes(), hash);
        hash = adler32(block.sdna_index.to_string().as_bytes(), hash);
        hash = adler32(block.count.to_string().as_bytes(), hash);
        hash
    }

    pub fn close_plan(&self) -> ClosePlan {
        if self.is_modified && self.is_compressed {
            ClosePlan::RecompressGzip {
                filepath: self.filepath_orig.clone().unwrap_or_default(),
                buffer_size: FILE_BUFFER_SIZE,
            }
        } else {
            ClosePlan::JustClose
        }
    }
}

// ---------------------------------------------------------------------
// Opening: magic detection decides plain vs decompress-first.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenKind {
    Normal,
    Zstd,
    Gzip,
}

pub fn detect_open_kind(magic: &[u8]) -> Result<OpenKind> {
    if magic.len() >= MAGIC.len() && &magic[..MAGIC.len()] == MAGIC {
        Ok(OpenKind::Normal)
    } else if magic.len() >= 4 && &magic[..4] == ZSTD_MAGIC {
        Ok(OpenKind::Zstd)
    } else if magic.len() >= 2 && &magic[..2] == GZIP_MAGIC {
        Ok(OpenKind::Gzip)
    } else {
        err(format!(
            "filetype not an uncompressed, zstd or gzip blend (starts with '{:?}')",
            String::from_utf8_lossy(magic)
        ))
    }
}

/// Open from already-decompressed bytes; `kind` records whether the
/// caller decompressed (affects close-time recompression).
pub fn open_blend_bytes(
    filename: &str,
    kind: OpenKind,
    decompressed: Vec<u8>,
) -> Result<BlendFile> {
    let mut blend = BlendFile::parse(decompressed)?;
    blend.is_compressed = kind != OpenKind::Normal;
    blend.filepath_orig = Some(filename.to_string());
    Ok(blend)
}

pub fn open_blend_raw_bytes(
    filename: &str,
    kind: OpenKind,
    decompressed: Vec<u8>,
) -> Result<BlendFileRaw> {
    let mut blend = BlendFileRaw::parse(decompressed)?;
    blend.is_compressed = kind != OpenKind::Normal;
    blend.filepath_orig = Some(filename.to_string());
    Ok(blend)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_u16(out: &mut Vec<u8>, v: u16) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    fn push_u32(out: &mut Vec<u8>, v: u32) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    fn block(code: &str, payload: &[u8], addr: u64, sdna: i32, count: i32) -> Vec<u8> {
        let mut out = Vec::new();
        let mut code_bytes = [0u8; 4];
        code_bytes[..code.len()].copy_from_slice(code.as_bytes());
        out.extend_from_slice(&code_bytes);
        out.extend_from_slice(&(payload.len() as i32).to_le_bytes());
        out.extend_from_slice(&addr.to_le_bytes());
        out.extend_from_slice(&sdna.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(payload);
        out
    }
    fn dna_payload() -> Vec<u8> {
        // One struct "Test" { int val; char name[8]; } plus primitives.
        let mut out = Vec::new();
        out.extend_from_slice(b"SDNA");
        out.extend_from_slice(b"NAME");
        let names = ["val", "name[8]"];
        push_u32(&mut out, names.len() as u32);
        for name in names {
            out.extend_from_slice(name.as_bytes());
            out.push(0);
        }
        while out.len() % 4 != 0 {
            out.push(0);
        }
        out.extend_from_slice(b"TYPE");
        let types = ["int", "char", "Test"];
        push_u32(&mut out, types.len() as u32);
        for ty in types {
            out.extend_from_slice(ty.as_bytes());
            out.push(0);
        }
        while out.len() % 4 != 0 {
            out.push(0);
        }
        out.extend_from_slice(b"TLEN");
        for size in [4u16, 1, 12] {
            push_u16(&mut out, size);
        }
        while out.len() % 4 != 0 {
            out.push(0);
        }
        out.extend_from_slice(b"STRC");
        push_u32(&mut out, 1);
        push_u16(&mut out, 2); // struct type index
        push_u16(&mut out, 2); // field count
        push_u16(&mut out, 0); // int
        push_u16(&mut out, 0); // val
        push_u16(&mut out, 1); // char
        push_u16(&mut out, 1); // name[8]
        out
    }
    fn blend_bytes() -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"BLENDER-v280");
        let mut payload = Vec::new();
        payload.extend_from_slice(&42i32.to_le_bytes());
        payload.extend_from_slice(b"hello\0\0\0");
        out.extend(block("TEST", &payload, 0x1000, 0, 1));
        out.extend(block("DNA1", &dna_payload(), 0x2000, 0, 1));
        out.extend(block("ENDB", &[], 0, 0, 0));
        out
    }

    #[test]
    fn parse_and_access() {
        let mut blend = BlendFile::parse(blend_bytes()).unwrap();
        assert_eq!(blend.header.pointer_size, 8);
        assert_eq!(blend.header.version, 280);
        let test_blocks = blend.find_blocks_from_code("TEST");
        assert_eq!(test_blocks.len(), 1);
        let idx = test_blocks[0];
        assert_eq!(blend.find_block_from_offset(0x1000), Some(idx));
        assert_eq!(
            blend.get(idx, &path_from_names(&["val"]), None, None, true, true, 0).unwrap(),
            Value::Int(42)
        );
        assert_eq!(
            blend.get(idx, &path_from_names(&["name"]), None, None, true, true, 0).unwrap(),
            Value::Str("hello".into())
        );
        assert_eq!(blend.keys(idx), vec!["val", "name"]);
        blend
            .set(idx, &path_from_names(&["name"]), &Value::Str("bye".into()), None)
            .unwrap();
        assert!(blend.is_modified);
        assert_eq!(
            blend.get(idx, &path_from_names(&["name"]), None, None, true, true, 0).unwrap(),
            Value::Str("bye".into())
        );
        assert!(blend.get_data_hash(idx, 1) != 1);
        assert_eq!(blend.close_plan(), ClosePlan::JustClose);
    }

    #[test]
    fn raw_and_magic() {
        let raw = BlendFileRaw::parse(blend_bytes()).unwrap();
        assert_eq!(raw.blocks.len(), 3);
        assert_eq!(detect_open_kind(b"BLENDER-").unwrap(), OpenKind::Normal);
        assert_eq!(detect_open_kind(&[0x28, 0xb5, 0x2f, 0xfd]).unwrap(), OpenKind::Zstd);
        assert_eq!(detect_open_kind(&[0x1f, 0x8b, 0x08]).unwrap(), OpenKind::Gzip);
        assert!(detect_open_kind(b"NOPE").is_err());
        assert_eq!(pad_up_4(5), 8);
        let name = DnaName::new("(*func)()");
        assert!(name.is_method_pointer);
        assert_eq!(DnaName::new("mat[4][4]").array_size, 16);
    }
}
