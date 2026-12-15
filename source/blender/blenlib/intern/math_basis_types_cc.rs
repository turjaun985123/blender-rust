//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/intern/math_basis_types.cc` (upstream commit
//! 7d892b4e): stream output (`operator<<`) for `blender::math::Axis`,
//! `blender::math::AxisSigned` and `blender::math::CartesianBasis`,
//! expressed as [`core::fmt::Display`] impls.
//!
//! The axis types themselves are declared in `BLI_math_basis_types.hh`
//! (a sibling conversion unit); minimal local copies of the value sets
//! are defined here so this file stands alone until the tree is wired
//! into modules, at which point they should be replaced by the shared
//! types. The upstream `default:` branches ("Invalid Axis" /
//! "Invalid AxisSigned", guarded by an unreachable-assert) have no Rust
//! counterpart: the enums below cannot hold an invalid value.

use core::fmt;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_basis_types.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 49;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One of the three basis axes. Mirrors `blender::math::Axis::Value`
/// (`X = 0`, `Y`, `Z`); see `BLI_math_basis_types.hh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
}

/// One of the six signed axis directions. Mirrors
/// `blender::math::AxisSigned::Value` (`X_POS = 0` .. `Z_NEG = 5`,
/// matching the DNA track-to axis modes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AxisSigned {
    XPos = 0,
    YPos = 1,
    ZPos = 2,
    XNeg = 3,
    YNeg = 4,
    ZNeg = 5,
}

impl AxisSigned {
    /// The unsigned axis (`AxisSigned::axis()` upstream).
    pub const fn axis(self) -> Axis {
        match self {
            AxisSigned::XPos | AxisSigned::XNeg => Axis::X,
            AxisSigned::YPos | AxisSigned::YNeg => Axis::Y,
            AxisSigned::ZPos | AxisSigned::ZNeg => Axis::Z,
        }
    }

    /// `-1` for negative directions, `1` otherwise
    /// (`AxisSigned::sign()` upstream).
    pub const fn sign(self) -> i32 {
        match self {
            AxisSigned::XNeg | AxisSigned::YNeg | AxisSigned::ZNeg => -1,
            _ => 1,
        }
    }
}

/// An axis-aligned orientation: the signed axes that local X, Y and Z
/// map to. Mirrors `blender::math::CartesianBasis` (default identity:
/// `X+`, `Y+`, `Z+`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CartesianBasis {
    pub axes: [AxisSigned; 3],
}

impl Default for CartesianBasis {
    fn default() -> Self {
        CartesianBasis {
            axes: [AxisSigned::XPos, AxisSigned::YPos, AxisSigned::ZPos],
        }
    }
}

/// Upstream `operator<<(std::ostream &, Axis)`: prints `X`, `Y` or `Z`.
impl fmt::Display for Axis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Axis::X => "X",
            Axis::Y => "Y",
            Axis::Z => "Z",
        })
    }
}

/// Upstream `operator<<(std::ostream &, AxisSigned)`: prints the axis
/// letter followed by `+` or `-`, e.g. `X+`, `Z-`.
impl fmt::Display for AxisSigned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}",
            self.axis(),
            if self.sign() == -1 { '-' } else { '+' }
        )
    }
}

/// Upstream `operator<<(std::ostream &, CartesianBasis)`: prints
/// `CartesianBasis` immediately followed by the axes vector in the
/// `VecBase` stream format `(a, b, c)`, e.g. `CartesianBasis(X+, Y+, Z+)`.
impl fmt::Display for CartesianBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "CartesianBasis({}, {}, {})",
            self.axes[0], self.axes[1], self.axes[2]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_display() {
        assert_eq!(Axis::X.to_string(), "X");
        assert_eq!(Axis::Y.to_string(), "Y");
        assert_eq!(Axis::Z.to_string(), "Z");
    }

    #[test]
    fn axis_signed_display() {
        assert_eq!(AxisSigned::XPos.to_string(), "X+");
        assert_eq!(AxisSigned::YPos.to_string(), "Y+");
        assert_eq!(AxisSigned::ZPos.to_string(), "Z+");
        assert_eq!(AxisSigned::XNeg.to_string(), "X-");
        assert_eq!(AxisSigned::YNeg.to_string(), "Y-");
        assert_eq!(AxisSigned::ZNeg.to_string(), "Z-");
    }

    #[test]
    fn cartesian_basis_display() {
        assert_eq!(
            CartesianBasis::default().to_string(),
            "CartesianBasis(X+, Y+, Z+)"
        );
        let flipped = CartesianBasis {
            axes: [AxisSigned::YNeg, AxisSigned::XPos, AxisSigned::ZNeg],
        };
        assert_eq!(flipped.to_string(), "CartesianBasis(Y-, X+, Z-)");
    }
}
