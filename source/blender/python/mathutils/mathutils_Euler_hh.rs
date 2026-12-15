//! Rust port of `source/blender/python/mathutils/mathutils_Euler.hh`.
//!
//! Declaration of the `mathutils.Euler` object type: three angles plus a
//! rotation-order code, with owned/wrapped/callback storage variants and
//! the order-string parser shared with other mathutils types.

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Euler.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// Python type name (`tp_name`).
pub const TYPE_NAME: &str = "Euler";

/// Rotation order codes (`eEulerRotationOrders` in `BLI_math_rotation_c.hh`;
/// values are saved to files upstream, so they must not change).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum EulerOrder {
    Xyz = 1,
    Xzy = 2,
    Yxz = 3,
    Yzx = 4,
    Zxy = 5,
    Zyx = 6,
}

impl EulerOrder {
    pub const DEFAULT: Self = Self::Xyz;
    pub const ALL: [Self; 6] =
        [Self::Xyz, Self::Xzy, Self::Yxz, Self::Yzx, Self::Zxy, Self::Zyx];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Xyz => "XYZ",
            Self::Xzy => "XZY",
            Self::Yxz => "YXZ",
            Self::Yzx => "YZX",
            Self::Zxy => "ZXY",
            Self::Zyx => "ZYX",
        }
    }

    pub fn from_code(code: i16) -> Option<Self> {
        Self::ALL.into_iter().find(|order| *order as i16 == code)
    }

    /// Axis indices in application order, e.g. `XZY -> [0, 2, 1]`.
    pub fn axes(self) -> [usize; 3] {
        match self {
            Self::Xyz => [0, 1, 2],
            Self::Xzy => [0, 2, 1],
            Self::Yxz => [1, 0, 2],
            Self::Yzx => [1, 2, 0],
            Self::Zxy => [2, 0, 1],
            Self::Zyx => [2, 1, 0],
        }
    }
}

/// Port of `euler_order_from_string`: exact 3-letter order names only;
/// the error message carries the caller's prefix, as upstream.
pub fn euler_order_from_string(text: &str, error_prefix: &str) -> Result<EulerOrder, String> {
    EulerOrder::ALL
        .into_iter()
        .find(|order| order.as_str() == text)
        .ok_or_else(|| format!("{error_prefix}: invalid euler order '{text}'"))
}

/// Where an `EulerObject`'s angles live (see the Color header port).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    Owned,
    Wrapped,
    Callback { cb_type: u8, cb_subtype: u8 },
}

/// Port of `EulerObject`.
#[derive(Clone, Debug, PartialEq)]
pub struct EulerObject {
    pub eul: [f32; 3],
    pub order: EulerOrder,
    pub storage: StorageKind,
    pub frozen: bool,
}

impl EulerObject {
    /// `Euler_CreatePyObject`: copy of the given angles.
    pub fn create(eul: [f32; 3], order: EulerOrder) -> Self {
        Self { eul, order, storage: StorageKind::Owned, frozen: false }
    }

    /// `Euler_CreatePyObject_wrap`: view over Blender-owned angles.
    pub fn create_wrap(eul: [f32; 3], order: EulerOrder) -> Self {
        Self { eul, order, storage: StorageKind::Wrapped, frozen: false }
    }

    /// `Euler_CreatePyObject_cb`: callback-backed view.
    pub fn create_cb(order: EulerOrder, cb_type: u8, cb_subtype: u8) -> Self {
        Self {
            eul: [0.0; 3],
            order,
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
    fn order_codes_match_upstream_enum() {
        assert_eq!(EulerOrder::Xyz as i16, 1);
        assert_eq!(EulerOrder::Zyx as i16, 6);
        assert_eq!(EulerOrder::from_code(4), Some(EulerOrder::Yzx));
        assert_eq!(EulerOrder::from_code(0), None);
    }

    #[test]
    fn order_string_parsing() {
        assert_eq!(euler_order_from_string("ZYX", "Euler").unwrap(), EulerOrder::Zyx);
        assert_eq!(
            euler_order_from_string("xyz", "Euler").unwrap_err(),
            "Euler: invalid euler order 'xyz'"
        );
        assert!(euler_order_from_string("XY", "Euler").is_err());
    }
}
