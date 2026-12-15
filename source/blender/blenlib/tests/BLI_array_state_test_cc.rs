//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_array_state_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (ArrayState with sharing identity)
//! below the header consts. Implicit-sharing info pointers are represented
//! by small integer identities; the backing allocations stay alive in tests.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_array_state_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 61;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Identity of an implicit-sharing info object (upstream pointer).
pub type SharingId = u64;

pub struct ArrayState {
    data: Vec<i32>,
    data_ptr: usize,
    sharing: Option<SharingId>,
    empty: bool,
}

impl Default for ArrayState {
    fn default() -> Self {
        Self { data: Vec::new(), data_ptr: 0, sharing: None, empty: true }
    }
}

impl ArrayState {
    pub fn new(data: &[i32], sharing: Option<SharingId>) -> Self {
        Self {
            data: data.to_vec(),
            data_ptr: data.as_ptr() as usize,
            sharing,
            empty: false,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.empty
    }
    pub fn same_as(&self, data: &[i32], sharing: Option<SharingId>) -> bool {
        if self.empty {
            return data.is_empty();
        }
        // Same sharing info and same backing data: identical without comparing.
        if self.sharing.is_some()
            && self.sharing == sharing
            && self.data_ptr == data.as_ptr() as usize
            && self.data.len() == data.len()
        {
            return true;
        }
        self.data.as_slice() == data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        let state = ArrayState::default();
        assert!(state.is_empty());
        assert!(state.same_as(&[], None));
        assert!(!state.same_as(&[3, 4], None));
    }

    #[test]
    fn no_sharing() {
        let state = ArrayState::new(&[1, 2, 3], None);
        assert!(!state.is_empty());
        assert!(state.same_as(&[1, 2, 3], None));
        assert!(!state.same_as(&[1, 2, 4], None));
        assert!(!state.same_as(&[1, 2, 3, 4], None));
    }

    #[test]
    fn with_sharing() {
        let mut data = vec![0i32; 3];
        data[0] = 0;
        data[1] = 10;
        data[2] = 20;
        let sharing_info: SharingId = 1;

        let state = ArrayState::new(&data, Some(sharing_info));
        assert!(!state.is_empty());
        assert!(state.same_as(&data, Some(sharing_info)));
        assert!(state.same_as(&[0, 10, 20], None));
        assert!(!state.same_as(&[0, 1, 2], None));
    }

    #[test]
    fn different_sharing_info_but_same_data() {
        let mut data1 = vec![0i32; 3];
        data1[0] = 0;
        data1[1] = 10;
        data1[2] = 20;
        let sharing_info1: SharingId = 1;

        let mut data2 = vec![0i32; 3];
        data2[0] = 0;
        data2[1] = 10;
        data2[2] = 20;
        let sharing_info2: SharingId = 2;

        let state = ArrayState::new(&data1, Some(sharing_info1));
        assert!(state.same_as(&data2, Some(sharing_info2)));
    }
}
