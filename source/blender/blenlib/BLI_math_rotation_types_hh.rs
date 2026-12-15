//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/BLI_math_rotation_types.hh` (upstream
//! commit 7d892b4e).
//!
//! Upstream this header declares nothing of its own: it is an umbrella
//! that re-exports the five rotation-type headers, so includers get
//! every rotation representation at once. The types give more semantic
//! information than plain vectors, allow overloaded functions based on
//! rotation type, and prevent implicit casts from rotation to vector
//! types. The re-exported headers are:
//!
//! - `BLI_math_angle_types.hh` — angle types (`Radian`, `Degree`, ...)
//! - `BLI_math_axis_angle_types.hh` — axis-angle rotation
//! - `BLI_math_basis_types.hh` — `Axis`, `AxisSigned`, `CartesianBasis`
//! - `BLI_math_euler_types.hh` — Euler rotation
//! - `BLI_math_quaternion_types.hh` — quaternion rotation
//!
//! In Rust the equivalent is a module of `pub use` re-exports, which
//! can only be written once the sibling conversions are wired into a
//! module tree; until then [`RotationKind`] names the five families
//! and [`RE_EXPORTED_HEADERS`] records the umbrella contents, hence
//! `written-partial`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_rotation_types.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 20;

/// Conversion status of this file. Partial: the upstream file is only
/// `#include` re-exports; real `pub use` re-exports await module
/// wiring of the five sibling type headers.
pub const STATUS: &str = "written-partial";

/// The headers this umbrella re-exports upstream, in include order.
pub const RE_EXPORTED_HEADERS: [&str; 5] = [
    "BLI_math_angle_types.hh",
    "BLI_math_axis_angle_types.hh",
    "BLI_math_basis_types.hh",
    "BLI_math_euler_types.hh",
    "BLI_math_quaternion_types.hh",
];

/// The rotation-type families gathered by this header, one variant
/// per re-exported header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RotationKind {
    /// `BLI_math_angle_types.hh`.
    Angle,
    /// `BLI_math_axis_angle_types.hh`.
    AxisAngle,
    /// `BLI_math_basis_types.hh` (`CartesianBasis`).
    CartesianBasis,
    /// `BLI_math_euler_types.hh`.
    Euler,
    /// `BLI_math_quaternion_types.hh`.
    Quaternion,
}

impl RotationKind {
    /// All five families, in upstream include order.
    pub const ALL: [RotationKind; 5] = [
        RotationKind::Angle,
        RotationKind::AxisAngle,
        RotationKind::CartesianBasis,
        RotationKind::Euler,
        RotationKind::Quaternion,
    ];

    /// The header that defines this family.
    pub const fn header(self) -> &'static str {
        match self {
            RotationKind::Angle => RE_EXPORTED_HEADERS[0],
            RotationKind::AxisAngle => RE_EXPORTED_HEADERS[1],
            RotationKind::CartesianBasis => RE_EXPORTED_HEADERS[2],
            RotationKind::Euler => RE_EXPORTED_HEADERS[3],
            RotationKind::Quaternion => RE_EXPORTED_HEADERS[4],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umbrella_contents() {
        assert_eq!(RotationKind::ALL.len(), RE_EXPORTED_HEADERS.len());
        for (kind, header) in RotationKind::ALL.iter().zip(RE_EXPORTED_HEADERS.iter()) {
            assert_eq!(kind.header(), *header);
        }
        assert_eq!(
            RotationKind::Quaternion.header(),
            "BLI_math_quaternion_types.hh"
        );
    }
}
