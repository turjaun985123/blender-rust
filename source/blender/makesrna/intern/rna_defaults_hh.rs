// RNA access to the generated DNA member-default table.
//
// The upstream header only declares the table; the table itself is
// generated from the C++ default member initializers of each DNA struct
// and lives in a generated translation unit. This port keeps that shape:
// a borrowed, type-erased table plus typed lookup helpers over it.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_defaults.hh";
pub const ORIGINAL_LINES: usize = 20;
pub const STATUS: &str = "written";

/// One DNA struct's default values: one slot per member, in DNA order.
/// A `None` slot means the member has no recorded default blob.
pub type DnaStructDefaults<'a> = &'a [Option<&'a [u8]>];

/// The whole generated table, indexed by DNA struct type index.
/// Upstream this is `const void *const *const DNA_member_default_table[]`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DnaMemberDefaultTable<'a> {
    pub structs: &'a [DnaStructDefaults<'a>],
}

impl<'a> DnaMemberDefaultTable<'a> {
    pub const fn new(structs: &'a [DnaStructDefaults<'a>]) -> Self {
        Self { structs }
    }

    /// Number of DNA struct types with a defaults row.
    pub fn struct_count(&self) -> usize {
        self.structs.len()
    }

    /// Default blob for one member, or `None` when the struct index, the
    /// member index, or the recorded default itself is absent.
    pub fn member_default(&self, struct_index: usize, member_index: usize) -> Option<&'a [u8]> {
        self.structs.get(struct_index)?.get(member_index).copied().flatten()
    }

    /// Whether a member has any recorded default.
    pub fn has_member_default(&self, struct_index: usize, member_index: usize) -> bool {
        self.member_default(struct_index, member_index).is_some()
    }

    /// Read a fixed-size default (for example an `f32` or `i32` member)
    /// as raw little-endian bytes, exactly as stored in the blob.
    pub fn member_default_array<const N: usize>(
        &self,
        struct_index: usize,
        member_index: usize,
    ) -> Option<[u8; N]> {
        let blob = self.member_default(struct_index, member_index)?;
        blob.get(..N)?.try_into().ok()
    }
}

/// The table as linked into a build that has not generated defaults yet:
/// present but empty, so every lookup misses instead of dangling.
pub static DNA_MEMBER_DEFAULT_TABLE: DnaMemberDefaultTable<'static> =
    DnaMemberDefaultTable::new(&[]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_hits_and_misses() {
        let row: DnaStructDefaults = &[Some(&[1, 2, 3, 4]), None];
        let rows = [row];
        let table = DnaMemberDefaultTable::new(&rows);
        assert_eq!(table.struct_count(), 1);
        assert_eq!(table.member_default(0, 0), Some(&[1, 2, 3, 4][..]));
        assert_eq!(table.member_default(0, 1), None);
        assert_eq!(table.member_default(0, 9), None);
        assert_eq!(table.member_default(9, 0), None);
        assert!(table.has_member_default(0, 0));
        assert!(!table.has_member_default(0, 1));
        assert_eq!(table.member_default_array::<2>(0, 0), Some([1, 2]));
        assert_eq!(table.member_default_array::<8>(0, 0), None);
    }

    #[test]
    fn linked_table_is_empty_until_generated() {
        assert_eq!(DNA_MEMBER_DEFAULT_TABLE.struct_count(), 0);
        assert_eq!(DNA_MEMBER_DEFAULT_TABLE.member_default(0, 0), None);
    }
}
