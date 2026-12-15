// Rust port of upstream `source/blender/makesdna/tests/makesdna_test.cc`.
//
// Tests for the SDNA generated from `dna/dna_test.h`: struct indices,
// struct sizes, member sizes and member offsets, including
// vector/matrix members (stored as C arrays) and enum members
// (stored as their underlying integer types).
//
// Upstream links the generated `test_dna.cc` blob (`test_DNAstr`)
// and decodes it with `DNA_sdna_from_data`. This file is
// self-contained, so it builds the equivalent blob itself (same
// structs, members, sizes and order makesdna would emit for
// `dna_test.h`, with static member names) and decodes it with a
// local minimal SDNA reader. The GoogleTest fixture becomes a plain
// setup function plus `#[cfg(test)]` tests.

use std::ffi::c_void;
use std::mem::{offset_of, size_of};

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/tests/makesdna_test.cc";
pub const ORIGINAL_LINES: usize = 184;
pub const STATUS: &str = "written-partial: generated test_dna.cc blob (test_DNAstr/test_DNAlen) replaced by a hand-built equivalent blob and a local SDNA decoder; GoogleTest fixture becomes cfg(test) tests";

// ---------------------------------------------------------------------
// Neighbour types from dna_test.h (duplicated, layout-faithful).
// ---------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Debug, Default)]
pub struct ListBase {
    pub first_: *mut c_void,
    pub last_: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct TestStruct {
    pub next: *mut c_void,
    pub prev: *mut c_void,
    pub name: [i8; 258],
    pub flag: i16,
    pub _pad1: i32,
    pub some_list: ListBase,
    pub tag: i32,
    pub _pad2: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StructWithVectorMatrixTypes {
    pub my_int2: [i32; 2],
    pub my_float3: [f32; 3],
    pub _pad: [f32; 3],
    pub my_matrix: [[f32; 4]; 4],
}

#[repr(i8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestEnum8 {
    #[default]
    A = 0,
    B = 1,
}

#[repr(i16)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestEnum16 {
    #[default]
    TestEnum16A = 0,
    TestEnum16B = 1,
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestEnum32 {
    #[default]
    A = 0,
    B = 1,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StructWithEnumMembers {
    pub my_enum8: TestEnum8,
    pub _pad0: i8,
    pub my_enum16: TestEnum16,
    pub my_enum32: TestEnum32,
}

// ---------------------------------------------------------------------
// Minimal SDNA representation and decoder (the subset of
// dna_genfile the test uses).
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SdnaStructMember {
    pub type_index: i16,
    pub member_index: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdnaStruct {
    pub type_index: i16,
    pub members: Vec<SdnaStructMember>,
}

#[derive(Clone, Debug, Default)]
pub struct Sdna {
    pub pointer_size: i32,
    pub types: Vec<String>,
    pub types_size: Vec<i16>,
    pub structs: Vec<SdnaStruct>,
    pub members: Vec<String>,
    pub members_array_num: Vec<i16>,
}

fn member_array_num(member_full: &str) -> i32 {
    let mut result = 1;
    let mut current = 0;
    for c in member_full.chars() {
        match c {
            '[' => current = 0,
            ']' => result *= current,
            '0'..='9' => current = current * 10 + (c as i32 - '0' as i32),
            _ => {}
        }
    }
    result
}

fn is_pointer(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.first() == Some(&b'*')
        || (bytes.first() == Some(&b'(') && bytes.get(1) == Some(&b'*'))
}

/// Decode an SDNA blob (`SDNA`/`NAME`/`TYPE`/`TLEN`/`STRC`, native
/// endianness, sections 4-byte aligned). Returns `None` on malformed
/// input. Pointer size is derived from `ListBase`, as upstream.
pub fn dna_sdna_from_data(data: &[u8]) -> Option<Box<Sdna>> {
    let mut pos = 0usize;
    let read_i32 = |data: &[u8], pos: &mut usize| -> Option<i32> {
        let value = i32::from_ne_bytes(data.get(*pos..*pos + 4)?.try_into().ok()?);
        *pos += 4;
        Some(value)
    };
    let read_i16 = |data: &[u8], pos: &mut usize| -> Option<i16> {
        let value = i16::from_ne_bytes(data.get(*pos..*pos + 2)?.try_into().ok()?);
        *pos += 2;
        Some(value)
    };
    let read_string = |data: &[u8], pos: &mut usize| -> Option<String> {
        let rest = data.get(*pos..)?;
        let end = rest.iter().position(|byte| *byte == 0)?;
        if end == 0 {
            return None;
        }
        *pos += end + 1;
        Some(String::from_utf8_lossy(&rest[..end]).into_owned())
    };
    let pad_up_4 = |pos: &mut usize| *pos = (*pos + 3) & !3;

    if data.get(pos..pos + 4)? != b"SDNA" {
        return None;
    }
    pos += 4;

    if data.get(pos..pos + 4)? != b"NAME" {
        return None;
    }
    pos += 4;
    let members_num = read_i32(data, &mut pos)?;
    let mut members = Vec::new();
    for _ in 0..members_num {
        members.push(read_string(data, &mut pos)?);
    }
    pad_up_4(&mut pos);

    if data.get(pos..pos + 4)? != b"TYPE" {
        return None;
    }
    pos += 4;
    let types_num = read_i32(data, &mut pos)?;
    let mut types = Vec::new();
    for _ in 0..types_num {
        types.push(read_string(data, &mut pos)?);
    }
    pad_up_4(&mut pos);

    if data.get(pos..pos + 4)? != b"TLEN" {
        return None;
    }
    pos += 4;
    let mut types_size = Vec::new();
    for _ in 0..types_num {
        types_size.push(read_i16(data, &mut pos)?);
    }
    if types_num & 1 != 0 {
        pos += 2;
    }

    if data.get(pos..pos + 4)? != b"STRC" {
        return None;
    }
    pos += 4;
    let structs_num = read_i32(data, &mut pos)?;
    let mut structs = Vec::new();
    for _ in 0..structs_num {
        let type_index = read_i16(data, &mut pos)?;
        let members_len = read_i16(data, &mut pos)?;
        let mut struct_members = Vec::new();
        for _ in 0..members_len {
            struct_members.push(SdnaStructMember {
                type_index: read_i16(data, &mut pos)?,
                member_index: read_i16(data, &mut pos)?,
            });
        }
        structs.push(SdnaStruct {
            type_index,
            members: struct_members,
        });
    }
    if pos != data.len() {
        return None;
    }

    let members_array_num = members
        .iter()
        .map(|name| member_array_num(name) as i16)
        .collect();
    let mut sdna = Box::new(Sdna {
        pointer_size: 0,
        types,
        types_size,
        structs,
        members,
        members_array_num,
    });
    let list_base = dna_struct_find_index_without_alias(&sdna, "ListBase");
    if list_base == -1 {
        return None;
    }
    let type_index = sdna.structs[list_base as usize].type_index;
    sdna.pointer_size = i32::from(sdna.types_size[type_index as usize]) / 2;
    Some(sdna)
}

pub fn dna_struct_find_index_without_alias(sdna: &Sdna, name: &str) -> i32 {
    sdna.structs
        .iter()
        .position(|s| sdna.types[s.type_index as usize] == name)
        .map_or(-1, |index| index as i32)
}

pub fn dna_struct_size(sdna: &Sdna, struct_index: i32) -> i32 {
    i32::from(sdna.types_size[sdna.structs[struct_index as usize].type_index as usize])
}

pub fn dna_struct_member_size(sdna: &Sdna, type_index: i16, member_index: i16) -> i32 {
    if is_pointer(&sdna.members[member_index as usize]) {
        sdna.pointer_size * i32::from(sdna.members_array_num[member_index as usize])
    } else {
        i32::from(sdna.types_size[type_index as usize])
            * i32::from(sdna.members_array_num[member_index as usize])
    }
}

/// Member-name equality ignoring the array-size suffix, so `name[]`
/// matches `name[258]`.
fn elem_streq(name: &str, oname: &str) -> bool {
    let (name, oname) = (name.as_bytes(), oname.as_bytes());
    for index in 0..name.len().min(oname.len()) {
        if name[index] != oname[index] {
            return false;
        }
        if name[index] == b'[' || oname[index] == b'[' {
            return true;
        }
    }
    name.len() == oname.len()
}

pub fn dna_struct_member_offset_by_name_without_alias(
    sdna: &Sdna,
    struct_type: &str,
    var_type: &str,
    name: &str,
) -> i32 {
    let struct_index = dna_struct_find_index_without_alias(sdna, struct_type);
    if struct_index == -1 {
        return -1;
    }
    let mut offset = 0;
    for member in &sdna.structs[struct_index as usize].members {
        if elem_streq(name, &sdna.members[member.member_index as usize]) {
            if var_type == sdna.types[member.type_index as usize] {
                return offset;
            }
            break;
        }
        offset += dna_struct_member_size(sdna, member.type_index, member.member_index);
    }
    -1
}

// ---------------------------------------------------------------------
// The generated test blob, built by hand: built-in types, then
// raw_data / ListBase / TestStruct / StructWithVectorMatrixTypes /
// StructWithEnumMembers with static (stored) member names, in the
// order makesdna emits them for dna_test.h.
// ---------------------------------------------------------------------

/// Built-in SDNA types in index order, with sizes.
const BUILTIN_TYPES: &[(&str, i16)] = &[
    ("char", 1),
    ("uchar", 1),
    ("short", 2),
    ("ushort", 2),
    ("int", 4),
    ("long", 4),
    ("ulong", 4),
    ("float", 4),
    ("double", 8),
    ("int64_t", 8),
    ("uint64_t", 8),
    ("void", 0),
    ("int8_t", 1),
];

/// (struct name, size, [(member type, full member name)]).
/// Sizes are the 64-bit layouts asserted by the tests.
const TEST_STRUCTS: &[(&str, i16, &[(&str, &str)])] = &[
    ("ListBase", 16, &[("void", "*first"), ("void", "*last")]),
    (
        "TestStruct",
        304,
        &[
            ("void", "*next"),
            ("void", "*prev"),
            ("char", "name[258]"),
            ("short", "flag"),
            ("int", "_pad1"),
            ("ListBase", "some_list"),
            ("int", "tag"),
            ("int", "_pad2"),
        ],
    ),
    (
        "StructWithVectorMatrixTypes",
        96,
        &[
            ("int", "my_int2[2]"),
            ("float", "my_float3[3]"),
            ("float", "_pad[3]"),
            ("float", "my_matrix[4][4]"),
        ],
    ),
    (
        "StructWithEnumMembers",
        8,
        &[
            ("int8_t", "my_enum8"),
            ("char", "_pad0"),
            ("short", "my_enum16"),
            ("int", "my_enum32"),
        ],
    ),
];

/// Serialize the test SDNA blob the way makesdna would.
pub fn test_dna_blob() -> Vec<u8> {
    let mut type_names: Vec<&str> = BUILTIN_TYPES.iter().map(|(name, _)| *name).collect();
    let mut type_sizes: Vec<i16> = BUILTIN_TYPES.iter().map(|(_, size)| *size).collect();
    type_names.push("raw_data");
    type_sizes.push(0);
    for (name, size, _) in TEST_STRUCTS {
        type_names.push(name);
        type_sizes.push(*size);
    }
    let type_index = |name: &str| type_names.iter().position(|t| *t == name).unwrap() as i16;

    let mut member_names: Vec<&str> = Vec::new();
    for (_, _, members) in TEST_STRUCTS {
        for (_, member_name) in *members {
            if !member_names.contains(member_name) {
                member_names.push(member_name);
            }
        }
    }
    let member_index = |name: &str| {
        member_names.iter().position(|n| *n == name).unwrap() as i16
    };

    let mut dst: Vec<u8> = Vec::new();
    let mut pad = |dst: &mut Vec<u8>| {
        while dst.len() % 4 != 0 {
            dst.push(0);
        }
    };
    dst.extend_from_slice(b"SDNA");
    dst.extend_from_slice(b"NAME");
    dst.extend_from_slice(&(member_names.len() as i32).to_ne_bytes());
    for name in &member_names {
        dst.extend_from_slice(name.as_bytes());
        dst.push(0);
    }
    pad(&mut dst);
    dst.extend_from_slice(b"TYPE");
    dst.extend_from_slice(&(type_names.len() as i32).to_ne_bytes());
    for name in &type_names {
        dst.extend_from_slice(name.as_bytes());
        dst.push(0);
    }
    pad(&mut dst);
    dst.extend_from_slice(b"TLEN");
    for size in &type_sizes {
        dst.extend_from_slice(&size.to_ne_bytes());
    }
    pad(&mut dst);
    dst.extend_from_slice(b"STRC");
    dst.extend_from_slice(&((TEST_STRUCTS.len() + 1) as i32).to_ne_bytes());
    dst.extend_from_slice(&type_index("raw_data").to_ne_bytes());
    dst.extend_from_slice(&0i16.to_ne_bytes());
    for (name, _, members) in TEST_STRUCTS {
        dst.extend_from_slice(&type_index(name).to_ne_bytes());
        dst.extend_from_slice(&(members.len() as i16).to_ne_bytes());
        for (member_type, member_name) in *members {
            dst.extend_from_slice(&type_index(member_type).to_ne_bytes());
            dst.extend_from_slice(&member_index(member_name).to_ne_bytes());
        }
    }
    dst
}

// ---------------------------------------------------------------------
// Test fixture and helpers.
// ---------------------------------------------------------------------

pub const K_RAW_DATA_STRUCT_ID: i32 = 0;
pub const K_LIST_BASE_STRUCT_ID: i32 = 1;
pub const K_TEST_STRUCT_ID: i32 = 2;
pub const K_STRUCT_WITH_VECTOR_MATRIX_TYPES_ID: i32 = 3;
pub const K_STRUCT_WITH_ENUM_MEMBERS_ID: i32 = 4;

/// Fixture setup: decode the test blob (upstream `SetUp`).
pub fn sdna_test_setup() -> Box<Sdna> {
    dna_sdna_from_data(&test_dna_blob()).expect("test SDNA must decode")
}

/// Get the struct member with an exact name, including the C array
/// size (pass `name[258]`, not `name[]`).
pub fn get_struct_member<'a>(
    sdna: &'a Sdna,
    struct_name: &str,
    member_name: &str,
) -> Option<&'a SdnaStructMember> {
    let struct_index = dna_struct_find_index_without_alias(sdna, struct_name);
    if struct_index == -1 {
        return None;
    }
    sdna.structs[struct_index as usize]
        .members
        .iter()
        .find(|member| sdna.members[member.member_index as usize] == member_name)
}

/// Size of the exactly-named struct member, or -1 when absent.
pub fn get_struct_member_size(sdna: &Sdna, struct_name: &str, member_name: &str) -> i32 {
    match get_struct_member(sdna, struct_name, member_name) {
        Some(member) => dna_struct_member_size(sdna, member.type_index, member.member_index),
        None => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let sdna = sdna_test_setup();
        assert_eq!(sdna.structs.len(), 5);
    }

    #[test]
    fn index_without_alias() {
        let sdna = sdna_test_setup();
        assert_eq!(
            dna_struct_find_index_without_alias(&sdna, "raw_data"),
            K_RAW_DATA_STRUCT_ID
        );
        assert_eq!(
            dna_struct_find_index_without_alias(&sdna, "ListBase"),
            K_LIST_BASE_STRUCT_ID
        );
        assert_eq!(
            dna_struct_find_index_without_alias(&sdna, "TestStruct"),
            K_TEST_STRUCT_ID
        );
        assert_eq!(
            dna_struct_find_index_without_alias(&sdna, "StructWithVectorMatrixTypes"),
            K_STRUCT_WITH_VECTOR_MATRIX_TYPES_ID
        );
        assert_eq!(
            dna_struct_find_index_without_alias(&sdna, "StructWithEnumMembers"),
            K_STRUCT_WITH_ENUM_MEMBERS_ID
        );
    }

    #[test]
    fn struct_size() {
        let sdna = sdna_test_setup();
        assert_eq!(
            dna_struct_size(&sdna, K_LIST_BASE_STRUCT_ID) as usize,
            size_of::<ListBase>()
        );
        assert_eq!(
            dna_struct_size(&sdna, K_TEST_STRUCT_ID) as usize,
            size_of::<TestStruct>()
        );
        assert_eq!(
            dna_struct_size(&sdna, K_STRUCT_WITH_VECTOR_MATRIX_TYPES_ID) as usize,
            size_of::<StructWithVectorMatrixTypes>()
        );
        assert_eq!(
            dna_struct_size(&sdna, K_STRUCT_WITH_ENUM_MEMBERS_ID) as usize,
            size_of::<StructWithEnumMembers>()
        );
    }

    #[test]
    fn struct_member_size() {
        let sdna = sdna_test_setup();
        let size = |struct_name: &str, member_name: &str| {
            get_struct_member_size(&sdna, struct_name, member_name) as usize
        };
        assert_eq!(size("TestStruct", "*next"), size_of::<*mut c_void>());
        assert_eq!(size("TestStruct", "*prev"), size_of::<*mut c_void>());
        assert_eq!(size("TestStruct", "name[258]"), size_of::<[i8; 258]>());
        assert_eq!(size("TestStruct", "flag"), size_of::<i16>());
        assert_eq!(size("TestStruct", "some_list"), size_of::<ListBase>());
        assert_eq!(size("TestStruct", "tag"), size_of::<i32>());

        assert_eq!(
            size("StructWithVectorMatrixTypes", "my_int2[2]"),
            size_of::<[i32; 2]>()
        );
        assert_eq!(
            size("StructWithVectorMatrixTypes", "my_float3[3]"),
            size_of::<[f32; 3]>()
        );
        assert_eq!(
            size("StructWithVectorMatrixTypes", "my_matrix[4][4]"),
            size_of::<[[f32; 4]; 4]>()
        );

        // Enum members get their underlying integer type's size.
        assert_eq!(size("StructWithEnumMembers", "my_enum8"), size_of::<TestEnum8>());
        assert_eq!(
            size("StructWithEnumMembers", "my_enum16"),
            size_of::<TestEnum16>()
        );
        assert_eq!(
            size("StructWithEnumMembers", "my_enum32"),
            size_of::<TestEnum32>()
        );
    }

    #[test]
    fn struct_member_offset_by_name_without_alias() {
        let sdna = sdna_test_setup();
        let offset = |struct_name: &str, var_type: &str, name: &str| {
            dna_struct_member_offset_by_name_without_alias(&sdna, struct_name, var_type, name)
                as usize
        };
        assert_eq!(offset("TestStruct", "void", "*next"), offset_of!(TestStruct, next));
        assert_eq!(offset("TestStruct", "void", "*prev"), offset_of!(TestStruct, prev));
        assert_eq!(offset("TestStruct", "char", "name[]"), offset_of!(TestStruct, name));
        assert_eq!(offset("TestStruct", "short", "flag"), offset_of!(TestStruct, flag));
        assert_eq!(
            offset("TestStruct", "ListBase", "some_list"),
            offset_of!(TestStruct, some_list)
        );
        assert_eq!(offset("TestStruct", "int", "tag"), offset_of!(TestStruct, tag));

        assert_eq!(
            offset("StructWithVectorMatrixTypes", "int", "my_int2[2]"),
            offset_of!(StructWithVectorMatrixTypes, my_int2)
        );
        assert_eq!(
            offset("StructWithVectorMatrixTypes", "float", "my_float3[3]"),
            offset_of!(StructWithVectorMatrixTypes, my_float3)
        );
        assert_eq!(
            offset("StructWithVectorMatrixTypes", "float", "my_matrix[4][4]"),
            offset_of!(StructWithVectorMatrixTypes, my_matrix)
        );

        // Enum members are stored using their underlying integer type.
        assert_eq!(
            offset("StructWithEnumMembers", "int8_t", "my_enum8"),
            offset_of!(StructWithEnumMembers, my_enum8)
        );
        assert_eq!(
            offset("StructWithEnumMembers", "short", "my_enum16"),
            offset_of!(StructWithEnumMembers, my_enum16)
        );
        assert_eq!(
            offset("StructWithEnumMembers", "int", "my_enum32"),
            offset_of!(StructWithEnumMembers, my_enum32)
        );
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_, last_: self.last_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
    }
}
impl Clone for TestStruct {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, name: self.name.clone(), flag: self.flag.clone(), _pad1: self._pad1.clone(), some_list: self.some_list.clone(), tag: self.tag.clone(), _pad2: self._pad2.clone() }
    }
}
impl PartialEq for TestStruct {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.name == other.name && self.flag == other.flag && self._pad1 == other._pad1 && self.some_list == other.some_list && self.tag == other.tag && self._pad2 == other._pad2
    }
}
