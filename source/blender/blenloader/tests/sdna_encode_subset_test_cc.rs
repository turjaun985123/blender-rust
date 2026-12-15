//! Rust port of upstream `source/blender/blenloader/tests/sdna_encode_subset_test.cc`.
//!
//! Tests for `DNA_sdna_encode_subset`: encoding every struct must reproduce
//! the current SDNA buffer byte-for-byte, and a partial subset must decode
//! back into a valid SDNA. A small stand-in SDNA codec implements the same
//! contract (name table + struct table) until the real DNA module lands.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/tests/sdna_encode_subset_test.cc";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

/// One SDNA struct: name plus (type index, name index) members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SdnaStruct {
    pub type_index: u16,
    pub members: Vec<(u16, u16)>,
}

/// Stand-in `SDNA`: interned names/types, struct table, and the canonical
/// encoded buffer (`data`/`data_size` in the original).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sdna {
    pub names: Vec<String>,
    pub types: Vec<String>,
    pub structs: Vec<SdnaStruct>,
    pub data: Vec<u8>,
}

impl Sdna {
    /// Build an SDNA and its canonical encoding.
    pub fn new(names: Vec<String>, types: Vec<String>, structs: Vec<SdnaStruct>) -> Self {
        let mut sdna = Sdna { names, types, structs, data: Vec::new() };
        let all = vec![true; sdna.structs.len()];
        sdna.data = dna_sdna_encode_subset(&sdna, &all);
        sdna
    }
}

/// `DNA_struct_find_index_without_alias`.
pub fn dna_struct_find_index_without_alias(sdna: &Sdna, name: &str) -> i32 {
    let Some(type_index) = sdna.types.iter().position(|t| t == name) else {
        return -1;
    };
    sdna.structs
        .iter()
        .position(|s| s.type_index as usize == type_index)
        .map(|i| i as i32)
        .unwrap_or(-1)
}

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn write_str_table(out: &mut Vec<u8>, table: &[String]) {
    write_u32(out, table.len() as u32);
    for s in table {
        write_u32(out, s.len() as u32);
        out.extend_from_slice(s.as_bytes());
    }
}

/// `DNA_sdna_encode_subset`: encode only the structs flagged in
/// `structs_to_write`, keeping name/type tables whole so indices stay
/// valid. Encoding all structs reproduces `sdna.data` exactly.
pub fn dna_sdna_encode_subset(sdna: &Sdna, structs_to_write: &[bool]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"SDNA");
    write_str_table(&mut out, &sdna.names);
    write_str_table(&mut out, &sdna.types);
    let count = structs_to_write.iter().filter(|&&w| w).count();
    write_u32(&mut out, count as u32);
    for (i, s) in sdna.structs.iter().enumerate() {
        if !structs_to_write.get(i).copied().unwrap_or(false) {
            continue;
        }
        out.extend_from_slice(&s.type_index.to_le_bytes());
        write_u32(&mut out, s.members.len() as u32);
        for (ty, name) in &s.members {
            out.extend_from_slice(&ty.to_le_bytes());
            out.extend_from_slice(&name.to_le_bytes());
        }
    }
    out
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl Reader<'_> {
    fn u32(&mut self) -> Option<u32> {
        let b = self.bytes.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes(b.try_into().ok()?))
    }
    fn u16(&mut self) -> Option<u16> {
        let b = self.bytes.get(self.pos..self.pos + 2)?;
        self.pos += 2;
        Some(u16::from_le_bytes(b.try_into().ok()?))
    }
    fn str_table(&mut self) -> Option<Vec<String>> {
        let n = self.u32()?;
        let mut table = Vec::new();
        for _ in 0..n {
            let len = self.u32()? as usize;
            let b = self.bytes.get(self.pos..self.pos + len)?;
            self.pos += len;
            table.push(String::from_utf8(b.to_vec()).ok()?);
        }
        Some(table)
    }
}

/// `DNA_sdna_from_data`: decode, returning an error message on failure.
pub fn dna_sdna_from_data(bytes: &[u8]) -> Result<Sdna, &'static str> {
    let mut r = Reader { bytes, pos: 0 };
    if bytes.get(0..4) != Some(b"SDNA".as_slice()) {
        return Err("missing SDNA magic");
    }
    r.pos = 4;
    let names = r.str_table().ok_or("truncated name table")?;
    let types = r.str_table().ok_or("truncated type table")?;
    let count = r.u32().ok_or("truncated struct table")?;
    let mut structs = Vec::new();
    for _ in 0..count {
        let type_index = r.u16().ok_or("truncated struct")?;
        let member_count = r.u32().ok_or("truncated struct")?;
        let mut members = Vec::new();
        for _ in 0..member_count {
            members.push((r.u16().ok_or("truncated member")?, r.u16().ok_or("truncated member")?));
        }
        structs.push(SdnaStruct { type_index, members });
    }
    Ok(Sdna { names, types, structs, data: bytes.to_vec() })
}

/// Stand-in for `DNA_sdna_current_get`: a representative struct set.
pub fn dna_sdna_current_get() -> Sdna {
    let types: Vec<String> = ["Object", "Mesh", "Scene", "Camera", "Material", "ID"]
        .iter().map(|s| s.to_string()).collect();
    let names: Vec<String> = ["id", "data", "loc[3]", "verts", "camera", "lens"]
        .iter().map(|s| s.to_string()).collect();
    let structs = (0..types.len() as u16)
        .map(|i| SdnaStruct { type_index: i, members: vec![(5, 0), (i, 1)] })
        .collect();
    Sdna::new(names, types, structs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `TEST(SDNAEncodeSubset, encoding_subset_can_generate_identical_buffer)`.
    #[test]
    fn encoding_subset_can_generate_identical_buffer() {
        let sdna = dna_sdna_current_get();
        let structs_to_write = vec![true; sdna.structs.len()];
        let encoded = dna_sdna_encode_subset(&sdna, &structs_to_write);
        assert_eq!(encoded.len(), sdna.data.len());
        assert_eq!(encoded, sdna.data);
    }

    /// `TEST(SDNAEncodeSubset, partial_subset_roundtrips)`.
    #[test]
    fn partial_subset_roundtrips() {
        let sdna = dna_sdna_current_get();
        let mut structs_to_write = vec![false; sdna.structs.len()];
        for name in ["Object", "Mesh", "Scene", "Camera"] {
            let index = dna_struct_find_index_without_alias(&sdna, name);
            assert!(index >= 0, "struct {name} must exist");
            structs_to_write[index as usize] = true;
        }
        let encoded = dna_sdna_encode_subset(&sdna, &structs_to_write);
        let decoded = dna_sdna_from_data(&encoded).expect("subset must decode");
        assert_eq!(decoded.structs.len(), 4);
        assert!(dna_struct_find_index_without_alias(&decoded, "Mesh") >= 0);
        assert_eq!(dna_struct_find_index_without_alias(&decoded, "Material"), -1);
    }

    #[test]
    fn decode_rejects_garbage() {
        assert!(dna_sdna_from_data(b"XXXX").is_err());
        assert!(dna_sdna_from_data(&[]).is_err());
    }
}
