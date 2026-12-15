//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_validate.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Declaration of the slow debug mesh-validity check; see the `.cc` port.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_validate.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 23;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Header flag: element is selected (`BM_ELEM_SELECT`).
pub const BM_ELEM_SELECT: u8 = 1 << 0;
/// Header flag: element is hidden (`BM_ELEM_HIDDEN`).
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
/// Header flag: scratch tag used inside validation (`BM_ELEM_INTERNAL_TAG`).
pub const BM_ELEM_INTERNAL_TAG: u8 = 1 << 7;

/// Result of a validation run: valid iff no errors were recorded.
/// Upstream returns a bare `bool` and prints each error to stderr; the
/// messages are kept here so callers/tests can inspect them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BmMeshValidation {
    pub errors: Vec<String>,
}

impl BmMeshValidation {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
    pub fn error_count(&self) -> usize {
        self.errors.len()
    }
    pub fn push(&mut self, msg: String) {
        self.errors.push(msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validity() {
        let mut v = BmMeshValidation::default();
        assert!(v.is_valid());
        v.push("edge 0: duplicate".into());
        assert!(!v.is_valid());
        assert_eq!(v.error_count(), 1);
        assert_eq!(BM_ELEM_SELECT | BM_ELEM_HIDDEN, 0b11);
    }
}
