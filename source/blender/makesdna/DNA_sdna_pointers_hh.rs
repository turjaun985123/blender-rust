//! Rust port of Blender's `source/blender/makesdna/DNA_sdna_pointers.hh`.
//!
//! Computes, for every DNA struct, the byte offsets at which pointer
//! members live (including pointers inside nested by-value structs and
//! arrays of them). The gathering logic mirrors the C++ implementation in
//! `dna_genfile.cc`. The `SDNA` model below is a local duplicate of the
//! reflection data from `DNA_sdna_types.h`, reduced to the fields this
//! computation reads, so the file is self-contained until module wiring.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_sdna_pointers.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written";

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

/// The parts of the decoded SDNA reflection data this file reads.
#[derive(Clone, Debug, Default)]
#[allow(non_camel_case_types)]
pub struct SDNA {
    /// Size of a pointer in the file this SDNA came from, in bytes.
    pub pointer_size: i32,
    /// Type names, indexed by type index.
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
// Definitions from DNA_sdna_pointers.hh

/// Information about a single pointer in a DNA struct.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerInfo {
    /// Offset in bytes from the start of the struct.
    pub offset: i64,
    /// Type name of the member; extra information useful for debugging.
    pub member_type_name: &'static str,
    /// Member name as encoded in SDNA (e.g. `*next`).
    pub name: &'static str,
}

/// All pointers within a DNA struct, including nested structs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StructInfo {
    pub pointers: Vec<PointerInfo>,
    /// Size of the struct in bytes.
    pub size_in_bytes: i32,
}

impl StructInfo {
    pub fn has_pointer_at_offset(&self, offset: i64) -> bool {
        self.pointers.iter().any(|info| info.offset == offset)
    }
}

/// Pointer locations for every struct in an [`SDNA`], indexed by struct
/// index. The C++ class also keeps a reference to its SDNA; here the
/// computed table is owned outright, which is all `get_for_struct` needs.
#[derive(Clone, Debug, Default)]
pub struct PointersInDNA {
    structs: Vec<StructInfo>,
}

impl PointersInDNA {
    pub fn new(sdna: &SDNA) -> Self {
        let mut structs = Vec::with_capacity(sdna.structs.len());
        for sdna_struct in &sdna.structs {
            let mut info = StructInfo {
                pointers: Vec::new(),
                size_in_bytes: sdna_struct
                    .members
                    .iter()
                    .map(|member| sdna.member_size_in_bytes(member))
                    .sum(),
            };
            gather_pointer_members_recursive(sdna, sdna_struct, 0, &mut info);
            structs.push(info);
        }
        Self { structs }
    }

    pub fn get_for_struct(&self, struct_nr: i32) -> &StructInfo {
        &self.structs[struct_nr as usize]
    }

    pub fn struct_count(&self) -> usize {
        self.structs.len()
    }
}

fn gather_pointer_members_recursive(
    sdna: &SDNA,
    sdna_struct: &SDNA_Struct,
    initial_offset: i32,
    info: &mut StructInfo,
) {
    let mut offset = initial_offset;
    for member in &sdna_struct.members {
        let member_type_name = sdna.types[member.type_index as usize];
        let member_name = sdna.members[member.member_index as usize];
        let array_elem_num = i32::from(sdna.members_array_num[member.member_index as usize]);
        if is_pointer_member(member_name) {
            for elem_i in 0..array_elem_num {
                info.pointers.push(PointerInfo {
                    offset: i64::from(offset + elem_i * sdna.pointer_size),
                    member_type_name,
                    name: member_name,
                });
            }
        } else if let Some(substruct_i) = sdna.struct_index_of_type(member_type_name) {
            let substruct_size = i32::from(sdna.types_size[member.type_index as usize]);
            for elem_i in 0..array_elem_num {
                gather_pointer_members_recursive(
                    sdna,
                    &sdna.structs[substruct_i],
                    offset + elem_i * substruct_size,
                    info,
                );
            }
        }
        offset += sdna.member_size_in_bytes(member);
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

    #[test]
    fn gathers_nested_pointer_offsets() {
        // Types: 0=int(4), 1=Inner(16), 2=Outer(40), 3=void(0)
        // Inner { int a; int _pad; void *p; }  -> pointer at 8
        // Outer { Inner inner; int a; int _pad; void *q[2]; }
        let sdna = SDNA {
            pointer_size: 8,
            types: vec!["int", "Inner", "Outer", "void"],
            types_size: vec![4, 16, 40, 0],
            structs: vec![
                SDNA_Struct {
                    type_index: 1,
                    members: vec![member(0, 0), member(0, 1), member(3, 2)],
                },
                SDNA_Struct {
                    type_index: 2,
                    members: vec![member(1, 3), member(0, 0), member(0, 1), member(3, 4)],
                },
            ],
            members: vec!["a", "_pad", "*p", "inner", "*q[2]"],
            members_array_num: vec![1, 1, 1, 1, 2],
        };
        let pointers = PointersInDNA::new(&sdna);
        assert_eq!(pointers.struct_count(), 2);
        let inner = pointers.get_for_struct(0);
        assert_eq!(inner.size_in_bytes, 16);
        assert_eq!(inner.pointers.len(), 1);
        assert_eq!(inner.pointers[0].offset, 8);
        assert!(inner.has_pointer_at_offset(8));
        assert!(!inner.has_pointer_at_offset(0));

        let outer = pointers.get_for_struct(1);
        assert_eq!(outer.size_in_bytes, 40);
        let offsets: Vec<i64> = outer.pointers.iter().map(|p| p.offset).collect();
        assert_eq!(offsets, vec![8, 24, 32]);
        assert_eq!(outer.pointers[1].name, "*q[2]");
    }
}
