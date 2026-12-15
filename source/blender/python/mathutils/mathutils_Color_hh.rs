//! Rust port of `source/blender/python/mathutils/mathutils_Color.hh`.
//!
//! Declaration of the `mathutils.Color` object type: a 3-component RGB
//! value that may either own its storage or wrap Blender-owned memory
//! (the `BASE_MATH_MEMBERS` either/or arrangement), plus its three
//! factory functions.

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Color.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

/// Python type name (`tp_name`).
pub const TYPE_NAME: &str = "Color";

/// Where a `ColorObject`'s components live.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    /// Owned allocation (upstream: PyMem `py_data`).
    Owned,
    /// Wraps Blender-owned memory (upstream: `blend_data`); writes go
    /// through to the owner unless frozen.
    Wrapped,
    /// Callback-backed: reads/writes go through owner callbacks
    /// identified by type/subtype codes.
    Callback { cb_type: u8, cb_subtype: u8 },
}

/// Port of `ColorObject`: RGB components plus base-math bookkeeping
/// (wrapped/frozen/owner state shared by all mathutils types).
#[derive(Clone, Debug, PartialEq)]
pub struct ColorObject {
    pub col: [f32; 3],
    pub storage: StorageKind,
    pub frozen: bool,
}

impl ColorObject {
    /// `Color_CreatePyObject`: copy of the given components.
    pub fn create(col: [f32; 3]) -> Self {
        Self { col, storage: StorageKind::Owned, frozen: false }
    }

    /// `Color_CreatePyObject_wrap`: view over existing Blender memory
    /// (modelled as a snapshot tagged `Wrapped`).
    pub fn create_wrap(col: [f32; 3]) -> Self {
        Self { col, storage: StorageKind::Wrapped, frozen: false }
    }

    /// `Color_CreatePyObject_cb`: callback-backed view; initial value is
    /// whatever the owner reports, modelled here as black until synced.
    pub fn create_cb(cb_type: u8, cb_subtype: u8) -> Self {
        Self {
            col: [0.0; 3],
            storage: StorageKind::Callback { cb_type, cb_subtype },
            frozen: false,
        }
    }

    /// `ColorObject_Check`: type-or-subtype test, modelled by the tag the
    /// caller supplies for the candidate object.
    pub fn check(candidate_type_name: &str) -> bool {
        candidate_type_name == TYPE_NAME
    }

    /// `ColorObject_CheckExact`: exact type identity.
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
        assert!(!ColorObject::create([1.0, 0.0, 0.0]).is_wrapped());
        assert!(ColorObject::create_wrap([0.0; 3]).is_wrapped());
        assert!(ColorObject::create_cb(1, 2).is_wrapped());
        assert!(ColorObject::check("Color"));
        assert!(!ColorObject::check_exact("Vector"));
    }
}
