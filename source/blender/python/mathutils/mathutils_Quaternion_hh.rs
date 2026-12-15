//! Rust port of `source/blender/python/mathutils/mathutils_Quaternion.hh`.
//!
//! Declaration of the `mathutils.Quaternion` object type: a `(w, x, y, z)`
//! quaternion with owned/wrapped/callback storage variants.

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Quaternion.hh";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

/// Python type name (`tp_name`).
pub const TYPE_NAME: &str = "Quaternion";

/// Where a `QuaternionObject`'s components live.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    Owned,
    Wrapped,
    Callback { cb_type: u8, cb_subtype: u8 },
}

/// Port of `QuaternionObject`. Component order is `(w, x, y, z)`.
#[derive(Clone, Debug, PartialEq)]
pub struct QuaternionObject {
    pub quat: [f32; 4],
    pub storage: StorageKind,
    pub frozen: bool,
}

impl QuaternionObject {
    /// `Quaternion_CreatePyObject`: copy of the given components.
    pub fn create(quat: [f32; 4]) -> Self {
        Self { quat, storage: StorageKind::Owned, frozen: false }
    }

    /// `Quaternion_CreatePyObject_wrap`: view over Blender-owned memory.
    pub fn create_wrap(quat: [f32; 4]) -> Self {
        Self { quat, storage: StorageKind::Wrapped, frozen: false }
    }

    /// `Quaternion_CreatePyObject_cb`: callback-backed view; modelled as
    /// identity until synced from the owner.
    pub fn create_cb(cb_type: u8, cb_subtype: u8) -> Self {
        Self {
            quat: [1.0, 0.0, 0.0, 0.0],
            storage: StorageKind::Callback { cb_type, cb_subtype },
            frozen: false,
        }
    }

    pub fn check(candidate_type_name: &str) -> bool {
        candidate_type_name == TYPE_NAME
    }

    pub fn check_exact(candidate_type_name: &str) -> bool {
        candidate_type_name == TYPE_NAME
    }

    pub fn is_wrapped(&self) -> bool {
        self.storage != StorageKind::Owned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factories_tag_storage() {
        assert!(!QuaternionObject::create([1.0, 0.0, 0.0, 0.0]).is_wrapped());
        assert!(QuaternionObject::create_wrap([1.0, 0.0, 0.0, 0.0]).is_wrapped());
        assert_eq!(QuaternionObject::create_cb(0, 0).quat, [1.0, 0.0, 0.0, 0.0]);
    }
}
