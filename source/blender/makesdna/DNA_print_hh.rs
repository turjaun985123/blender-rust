//! Rust port of Blender's `source/blender/makesdna/DNA_print.hh`.
//!
//! Debug printing of DNA struct contents using SDNA reflection data,
//! mainly for observing what is written to a .blend file. The printing
//! logic mirrors the C++ implementation in `dna_genfile.cc`. The `SDNA`
//! model below is a local duplicate of the reflection data from
//! `DNA_sdna_types.h`, reduced to the fields printing reads, so the file
//! is self-contained until module wiring. Reading member values out of
//! raw memory is inherently unsafe in the same way as in C++: the caller
//! guarantees `data` points to `element_num` values of the named struct.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_print.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: print_struct_by_id needs the current SDNA installed via set_current_sdna (DNA_sdna_current_get lives in genfile code) and the makesdna-generated struct-id table is replaced by the registry in DNA_sdna_type_ids_hh";

use std::any::TypeId;
use std::collections::HashMap;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

// ---------------------------------------------------------------------
// Neighbour types (duplicated from DNA_sdna_types.h, reduced model)

/// One member of an SDNA struct: indices into `SDNA::types` and
/// `SDNA::members`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
#[allow(non_camel_case_types)]
pub struct SDNA_StructMember {
    pub type_index: i16,
    pub member_index: i16,
}

/// One SDNA struct definition (owned form of the C++ flexible-array view).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub struct SDNA_Struct {
    pub type_index: i16,
    pub members: Vec<SDNA_StructMember>,
}

/// The parts of the decoded SDNA reflection data printing reads.
#[derive(Clone, Debug, Default)]
#[allow(non_camel_case_types)]
pub struct SDNA {
    /// Size of a pointer in the file this SDNA came from, in bytes.
    pub pointer_size: i32,
    /// Type names, indexed by type index. The first entries are the
    /// primitive types in their fixed SDNA order (char, uchar, short,
    /// ushort, int, ...), which the value printer relies on.
    pub types: Vec<&'static str>,
    /// Type sizes in bytes, indexed by type index.
    pub types_size: Vec<i16>,
    /// Struct definitions, indexed by struct index.
    pub structs: Vec<SDNA_Struct>,
    /// Member names (encoding pointer/array decoration, e.g. `*next`,
    /// `name[64]`), indexed by member index.
    pub members: Vec<&'static str>,
    /// Total element count of each member's array (1 when not an array),
    /// aligned with `members`.
    pub members_array_num: Vec<i16>,
}

/// Fixed primitive type indices at the head of every SDNA type table.
#[allow(non_camel_case_types)]
pub mod sdna_type {
    pub const CHAR: i16 = 0;
    pub const UCHAR: i16 = 1;
    pub const SHORT: i16 = 2;
    pub const USHORT: i16 = 3;
    pub const INT: i16 = 4;
    pub const FLOAT: i16 = 7;
    pub const DOUBLE: i16 = 8;
    pub const INT64: i16 = 9;
    pub const UINT64: i16 = 10;
    pub const VOID: i16 = 11;
    pub const INT8: i16 = 12;
    pub const RAW_DATA: i16 = 13;
}

impl SDNA {
    fn struct_index_of_type(&self, type_name: &str) -> Option<usize> {
        self.structs
            .iter()
            .position(|s| self.types.get(s.type_index as usize) == Some(&type_name))
    }

    fn member_size_in_bytes(&self, member: &SDNA_StructMember) -> i32 {
        let name = self.members[member.member_index as usize];
        let array_len = i32::from(self.members_array_num[member.member_index as usize]);
        if is_pointer_member(name) {
            self.pointer_size * array_len
        } else {
            i32::from(self.types_size[member.type_index as usize]) * array_len
        }
    }
}

/// Whether an SDNA member name denotes a pointer or function pointer.
fn is_pointer_member(name: &str) -> bool {
    name.starts_with('*') || name.starts_with("(*")
}

// ---------------------------------------------------------------------
// Struct-id registry (duplicated surface from DNA_sdna_type_ids.hh)

fn struct_id_registry() -> &'static Mutex<HashMap<TypeId, i32>> {
    static REGISTRY: OnceLock<Mutex<HashMap<TypeId, i32>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register the SDNA struct id for DNA struct type `T`; see
/// `DNA_sdna_type_ids_hh` for the rationale.
pub fn register_sdna_struct_id<T: 'static>(struct_id: i32) {
    struct_id_registry()
        .lock()
        .expect("sdna struct id registry poisoned")
        .insert(TypeId::of::<T>(), struct_id);
}

/// The SDNA struct id of `T`. Panics if `T` was never registered.
pub fn sdna_struct_id_get<T: 'static>() -> i32 {
    *struct_id_registry()
        .lock()
        .expect("sdna struct id registry poisoned")
        .get(&TypeId::of::<T>())
        .expect("sdna_struct_id_get called for an unregistered (non-DNA) type")
}

// ---------------------------------------------------------------------
// Definitions from DNA_print.hh

/// Print all members of the struct(s) at `data`, assuming the data has
/// the given `address` (often the same as `data`). `struct_id` indexes
/// `sdna.structs`; `element_num` is the array length, or 1 for a single
/// struct.
///
/// # Safety
/// `data` must point to `element_num` readable values laid out as the
/// SDNA struct describes, in the pointer size recorded in `sdna`.
pub unsafe fn print_structs_at_address(
    sdna: &SDNA,
    struct_id: i32,
    data: *const core::ffi::c_void,
    address: *const core::ffi::c_void,
    element_num: i64,
    stream: &mut dyn Write,
) {
    let sdna_struct = &sdna.structs[struct_id as usize];
    let struct_name = sdna.types[sdna_struct.type_index as usize];
    let mut out = String::new();
    out.push_str(&format!("<{struct_name}> {element_num}x at {address:p}\n"));
    // SAFETY: forwarded from this function's contract.
    unsafe {
        print_struct_array_recursive(sdna, sdna_struct, data.cast::<u8>(), element_num, 2, &mut out);
    }
    let _ = stream.write_all(out.as_bytes());
}

fn current_sdna() -> &'static Mutex<Option<SDNA>> {
    static CURRENT: OnceLock<Mutex<Option<SDNA>>> = OnceLock::new();
    CURRENT.get_or_init(|| Mutex::new(None))
}

/// Install the SDNA of the current build, used by [`print_struct_by_id`]
/// (the role `DNA_sdna_current_get` plays in C++).
pub fn set_current_sdna(sdna: SDNA) {
    *current_sdna().lock().expect("current sdna lock poisoned") = Some(sdna);
}

/// Print all members of the struct at `data` to stdout, using the
/// current build's SDNA (see [`set_current_sdna`]).
///
/// # Safety
/// Same contract as [`print_structs_at_address`] with `element_num` 1.
pub unsafe fn print_struct_by_id(struct_id: i32, data: *const core::ffi::c_void) {
    let guard = current_sdna().lock().expect("current sdna lock poisoned");
    let sdna = guard
        .as_ref()
        .expect("print_struct_by_id called before set_current_sdna");
    let mut stdout = std::io::stdout().lock();
    // SAFETY: forwarded from this function's contract.
    unsafe {
        print_structs_at_address(sdna, struct_id, data, data, 1, &mut stdout);
    }
}

/// Print a DNA struct value by type, mirroring the C++ `DNA_print_struct`
/// macro: `DNA_print_struct!(bNode, node_ptr)`. Like the C++ macro, it
/// expects `print_struct_by_id` and `sdna_struct_id_get` in scope.
#[macro_export]
macro_rules! DNA_print_struct {
    ($struct_type:ty, $data_ptr:expr) => {
        // SAFETY: the caller of the macro guarantees $data_ptr points to a
        // live value of $struct_type, as with the C++ macro.
        unsafe {
            print_struct_by_id(
                sdna_struct_id_get::<$struct_type>(),
                $data_ptr.cast::<core::ffi::c_void>(),
            )
        }
    };
}

/// Write the types and structs of `sdna` as text.
pub fn dna_sdna_print(sdna: &SDNA, stream: &mut dyn Write) {
    let mut out = String::new();
    out.push_str("<DNA>\n");
    out.push_str(&format!("Types ({}):\n", sdna.types.len()));
    for (type_i, type_name) in sdna.types.iter().enumerate() {
        out.push_str(&format!(
            "  [{type_i}] {type_name} ({})\n",
            sdna.types_size[type_i]
        ));
    }
    out.push_str(&format!("Structs ({}):\n", sdna.structs.len()));
    for sdna_struct in &sdna.structs {
        out.push_str(&format!(
            "  struct {} {{\n",
            sdna.types[sdna_struct.type_index as usize]
        ));
        for member in &sdna_struct.members {
            out.push_str(&format!(
                "    {} {}\n",
                sdna.types[member.type_index as usize],
                sdna.members[member.member_index as usize]
            ));
        }
        out.push_str("  }\n");
    }
    let _ = stream.write_all(out.as_bytes());
}

// ---------------------------------------------------------------------
// Recursive printing helpers

/// Heuristic: should this char array be printed as a string?
///
/// # Safety
/// `data` must be readable for `array_len` bytes.
unsafe fn char_array_startswith_simple_name(data: *const u8, array_len: usize) -> bool {
    // SAFETY: readable for array_len bytes per the contract above.
    let bytes = unsafe { core::slice::from_raw_parts(data, array_len) };
    let string_length = bytes.iter().position(|&b| b == 0).unwrap_or(array_len);
    if string_length == array_len {
        return false;
    }
    bytes[..string_length]
        .iter()
        .all(|&b| (0x20..0x7f).contains(&b))
}

/// # Safety
/// `data` must point to `element_num` readable values of `sdna_struct`.
unsafe fn print_struct_array_recursive(
    sdna: &SDNA,
    sdna_struct: &SDNA_Struct,
    data: *const u8,
    element_num: i64,
    indent: usize,
    out: &mut String,
) {
    if element_num == 1 {
        // SAFETY: forwarded from this function's contract.
        unsafe { print_single_struct_recursive(sdna, sdna_struct, data, indent, out) };
        return;
    }
    let struct_name = sdna.types[sdna_struct.type_index as usize];
    let struct_size = i64::from(sdna.types_size[sdna_struct.type_index as usize]);
    for i in 0..element_num {
        // SAFETY: element i is inside the caller's array per the contract.
        let element_data = unsafe { data.offset((i * struct_size) as isize) };
        out.push_str(&format!("{:indent$}{i}: <{struct_name}>\n", ""));
        // SAFETY: forwarded from this function's contract.
        unsafe {
            print_single_struct_recursive(sdna, sdna_struct, element_data, indent + 2, out)
        };
    }
}

/// Read one primitive value at `data` and format it like the C++ printer.
///
/// # Safety
/// `data` must be readable for the primitive type's size.
unsafe fn format_primitive(type_index: i16, data: *const u8) -> String {
    // SAFETY: each read is within the member's storage per the contract;
    // unaligned reads are used because SDNA layout need not match Rust
    // alignment for the value being inspected.
    unsafe {
        match type_index {
            sdna_type::CHAR => format!("{}", i32::from(data.cast::<i8>().read_unaligned())),
            sdna_type::UCHAR => format!("{}", data.read_unaligned()),
            sdna_type::INT8 => format!("{}", data.cast::<i8>().read_unaligned()),
            sdna_type::SHORT => format!("{}", data.cast::<i16>().read_unaligned()),
            sdna_type::USHORT => format!("{}", data.cast::<u16>().read_unaligned()),
            sdna_type::INT => format!("{}", data.cast::<i32>().read_unaligned()),
            sdna_type::FLOAT => format!("{}", data.cast::<f32>().read_unaligned()),
            sdna_type::DOUBLE => format!("{}", data.cast::<f64>().read_unaligned()),
            sdna_type::INT64 => format!("{}", data.cast::<i64>().read_unaligned()),
            sdna_type::UINT64 => format!("{}", data.cast::<u64>().read_unaligned()),
            // Void/raw-data members have no printable value; the C++
            // printer asserts unreachable here.
            _ => "?".to_string(),
        }
    }
}

/// # Safety
/// `initial_data` must point to one readable value of `sdna_struct`.
unsafe fn print_single_struct_recursive(
    sdna: &SDNA,
    sdna_struct: &SDNA_Struct,
    initial_data: *const u8,
    indent: usize,
    out: &mut String,
) {
    let mut data = initial_data;
    for member in &sdna_struct.members {
        let member_type_name = sdna.types[member.type_index as usize];
        let member_name = sdna.members[member.member_index as usize];
        let member_array_len = i32::from(sdna.members_array_num[member.member_index as usize]);
        let is_pointer = is_pointer_member(member_name);
        let substruct_i = if is_pointer {
            None
        } else {
            sdna.struct_index_of_type(member_type_name)
        };
        out.push_str(&format!("{:indent$}{member_type_name} {member_name}:", ""));

        if !is_pointer
            && substruct_i.is_none()
            && member.type_index == sdna_type::CHAR
            && member_array_len > 1
        {
            out.push(' ');
            // SAFETY: the char array member is readable per the contract.
            if unsafe { char_array_startswith_simple_name(data, member_array_len as usize) } {
                // SAFETY: NUL-terminated within the array, checked above.
                let bytes = unsafe {
                    core::slice::from_raw_parts(data, member_array_len as usize)
                };
                let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                out.push_str(&format!("'{}'", String::from_utf8_lossy(&bytes[..end])));
            } else {
                for i in 0..member_array_len {
                    // SAFETY: element i is inside the char array member.
                    let value = unsafe { data.add(i as usize).cast::<i8>().read_unaligned() };
                    out.push_str(&format!("{} ", i32::from(value)));
                }
            }
            out.push('\n');
        } else if let Some(substruct_i) = substruct_i {
            out.push('\n');
            // SAFETY: the nested struct member is readable per the contract.
            unsafe {
                print_struct_array_recursive(
                    sdna,
                    &sdna.structs[substruct_i],
                    data,
                    i64::from(member_array_len),
                    indent + 2,
                    out,
                );
            }
        } else if is_pointer {
            for elem_i in 0..member_array_len {
                // SAFETY: pointer element elem_i is inside the member.
                let current = unsafe {
                    data.offset((sdna.pointer_size * elem_i) as isize)
                        .cast::<*const core::ffi::c_void>()
                        .read_unaligned()
                };
                out.push_str(&format!(" {current:p}"));
            }
            out.push('\n');
        } else {
            out.push(' ');
            let type_size = i32::from(sdna.types_size[member.type_index as usize]);
            for elem_i in 0..member_array_len {
                // SAFETY: element elem_i is inside the primitive member.
                let current = unsafe { data.offset((elem_i * type_size) as isize) };
                // SAFETY: readable for the primitive size per the contract.
                out.push_str(&unsafe { format_primitive(member.type_index, current) });
                out.push(' ');
            }
            out.push('\n');
        }
        let member_size = sdna.member_size_in_bytes(member);
        // SAFETY: advancing within the struct being printed.
        data = unsafe { data.offset(member_size as isize) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(type_index: i16, member_index: i16) -> SDNA_StructMember {
        SDNA_StructMember {
            type_index,
            member_index,
        }
    }

    fn test_sdna() -> SDNA {
        // Primitive type table head in fixed SDNA order, then "Thing".
        let types = vec![
            "char", "uchar", "short", "ushort", "int", "long", "ulong", "float", "double",
            "int64_t", "uint64_t", "void", "int8_t", "raw", "Thing",
        ];
        let types_size = vec![1, 1, 2, 2, 4, 8, 8, 4, 8, 8, 8, 0, 1, 0, 24];
        SDNA {
            pointer_size: 8,
            types,
            types_size,
            structs: vec![SDNA_Struct {
                type_index: 14,
                members: vec![member(4, 0), member(0, 1), member(11, 2)],
            }],
            members: vec!["count", "name[8]", "*next"],
            members_array_num: vec![1, 8, 1],
        }
    }

    #[repr(C)]
    struct Thing {
        count: i32,
        name: [i8; 8],
        _pad: [i8; 4],
        next: *mut Thing,
    }

    #[test]
    fn prints_struct_members() {
        let sdna = test_sdna();
        let thing = Thing {
            count: 3,
            name: [b'h' as i8, b'i' as i8, 0, 0, 0, 0, 0, 0],
            _pad: [0; 4],
            next: core::ptr::null_mut(),
        };
        let mut buf: Vec<u8> = Vec::new();
        // SAFETY: thing is a live value matching the SDNA description
        // (the explicit _pad member is omitted from the test SDNA, so
        // only count/name are checked before the pointer offset).
        unsafe {
            print_structs_at_address(
                &sdna,
                0,
                core::ptr::addr_of!(thing).cast(),
                core::ptr::addr_of!(thing).cast(),
                1,
                &mut buf,
            );
        }
        let text = String::from_utf8(buf).expect("utf8 output");
        assert!(text.starts_with("<Thing> 1x at "), "{text}");
        assert!(text.contains("int count: 3"), "{text}");
        assert!(text.contains("char name[8]: 'hi'"), "{text}");

        let mut buf: Vec<u8> = Vec::new();
        dna_sdna_print(&sdna, &mut buf);
        let text = String::from_utf8(buf).expect("utf8 output");
        assert!(text.contains("struct Thing {"), "{text}");
        assert!(text.contains("int count"), "{text}");
    }
}
