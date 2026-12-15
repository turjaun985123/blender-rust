//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_bit_group_vector_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (BitGroupVector) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_bit_group_vector_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 75;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BitRef {
    value: bool,
}
impl BitRef {
    pub fn test(&self) -> bool {
        self.value
    }
    pub fn set(&mut self, value: bool) {
        self.value = value;
    }
}

#[derive(Debug, Clone, Default)]
pub struct BitGroup {
    bits: Vec<BitRef>,
}
impl BitGroup {
    pub fn size(&self) -> i64 {
        self.bits.len() as i64
    }
    pub fn index_range(&self) -> std::ops::Range<i64> {
        0..self.size()
    }
}
impl std::ops::Index<i64> for BitGroup {
    type Output = BitRef;
    fn index(&self, index: i64) -> &BitRef {
        &self.bits[index as usize]
    }
}
impl std::ops::IndexMut<i64> for BitGroup {
    fn index_mut(&mut self, index: i64) -> &mut BitRef {
        &mut self.bits[index as usize]
    }
}

#[derive(Debug, Clone, Default)]
pub struct BitVector {
    bits: Vec<bool>,
}
impl BitVector {
    pub fn from_bools(bits: &[bool]) -> Self {
        Self { bits: bits.to_vec() }
    }
}

/// Mutable view over all bits of a `BitGroupVector`.
pub struct AllBitsMut<'a> {
    groups: &'a mut Vec<BitGroup>,
}
impl AllBitsMut<'_> {
    pub fn set_all(&mut self) {
        for group in self.groups.iter_mut() {
            for bit in group.bits.iter_mut() {
                bit.set(true);
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BitGroupVector {
    groups: Vec<BitGroup>,
    group_size: i64,
}
impl BitGroupVector {
    pub fn new(groups_num: i64, group_size: i64) -> Self {
        Self {
            groups: (0..groups_num)
                .map(|_| BitGroup {
                    bits: vec![BitRef::default(); group_size as usize],
                })
                .collect(),
            group_size,
        }
    }
    pub fn size(&self) -> i64 {
        self.groups.len() as i64
    }
    pub fn group_size(&self) -> i64 {
        self.group_size
    }
    pub fn index_range(&self) -> std::ops::Range<i64> {
        0..self.size()
    }
    pub fn all_bits(&mut self) -> AllBitsMut<'_> {
        AllBitsMut { groups: &mut self.groups }
    }
    pub fn foreach_and(&mut self, mask: &BitVector) {
        for group in self.groups.iter_mut() {
            for (j, bit) in group.bits.iter_mut().enumerate() {
                bit.set(bit.test() && mask.bits[j]);
            }
        }
    }
}
impl std::ops::Index<i64> for BitGroupVector {
    type Output = BitGroup;
    fn index(&self, index: i64) -> &BitGroup {
        &self.groups[index as usize]
    }
}
impl std::ops::IndexMut<i64> for BitGroupVector {
    fn index_mut(&mut self, index: i64) -> &mut BitGroup {
        &mut self.groups[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_construct() {
        let groups = BitGroupVector::default();
        assert_eq!(groups.size(), 0);
    }

    #[test]
    fn construct() {
        let groups = BitGroupVector::new(12, 5);
        assert_eq!(groups.size(), 12);
        assert_eq!(groups[0].size(), 5);
        assert_eq!(groups[4].size(), 5);
    }

    #[test]
    fn copy_construct() {
        let mut groups = BitGroupVector::new(12, 5);
        for i in groups.index_range() {
            let span = &mut groups[i];
            for j in span.index_range() {
                span[j].set(j % 2 == 0);
            }
        }
        let copy = groups.clone();
        assert_eq!(groups.size(), copy.size());
        assert_eq!(groups.group_size(), copy.group_size());
        for i in groups.index_range() {
            let span = &groups[i];
            let copy_span = &copy[i];
            for j in span.index_range() {
                assert_eq!(span[j].test(), copy_span[j].test());
            }
        }
    }

    #[test]
    fn foreach_and() {
        let mut groups = BitGroupVector::new(3, 4);
        groups.all_bits().set_all();

        let mask = BitVector::from_bools(&[false, false, true, false]);
        groups.foreach_and(&mask);

        for i in 0..3 {
            assert!(!groups[i][0].test());
            assert!(!groups[i][1].test());
            assert!(groups[i][2].test());
            assert!(!groups[i][3].test());
        }
    }
}
