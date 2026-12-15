//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute_enums.hh` (commit 7d892b4e).
//! Attribute storage/type/domain enumerations.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute_enums.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

/// How an attribute's values are stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrStorageType {
    /// Per-element array (`AttributeArray`).
    Array = 0,
    /// A single value for the whole attribute.
    Single = 1,
}
/// Attribute element type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum AttrType {
    Bool = 0, Int8 = 1, Int16_2d = 2, Int32 = 3, Int32_2d = 4,
    Float = 5, Float2 = 6, Float3 = 7, Float4x4 = 8,
    ColorByte = 9, ColorFloat = 10, Quaternion = 11, String = 12, Float4 = 13,
}
impl AttrType {
    pub fn from_i16(v: i16) -> Option<Self> {
        use AttrType::*;
        Some(match v { 0 => Bool, 1 => Int8, 2 => Int16_2d, 3 => Int32, 4 => Int32_2d,
            5 => Float, 6 => Float2, 7 => Float3, 8 => Float4x4, 9 => ColorByte,
            10 => ColorFloat, 11 => Quaternion, 12 => String, 13 => Float4, _ => return None })
    }
}
/// Domain an attribute lives on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomain {
    /// Mesh, curve or point-cloud point.
    Point = 0,
    /// Mesh edge.
    Edge = 1,
    /// Mesh face.
    Face = 2,
    /// Mesh corner.
    Corner = 3,
    /// A single curve in a larger curve data-block.
    Curve = 4,
    /// Instance.
    Instance = 5,
    /// A layer in a grease pencil data-block.
    Layer = 6,
}
pub const ATTR_DOMAIN_NUM: usize = 7;
impl AttrDomain {
    pub const ALL: [AttrDomain; ATTR_DOMAIN_NUM] = [
        Self::Point, Self::Edge, Self::Face, Self::Corner, Self::Curve, Self::Instance, Self::Layer,
    ];
    pub fn from_i8(v: i8) -> Option<Self> { Self::ALL.get(v as usize).copied().filter(|_| v >= 0) }
}
/// Domain choice that may defer to automatic selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomainSelection {
    /// Choose automatically based on other data.
    Auto = -1,
    Point = 0, Edge = 1, Face = 2, Corner = 3, Curve = 4, Instance = 5, Layer = 6,
}
impl AttrDomainSelection {
    pub fn domain(self) -> Option<AttrDomain> {
        if self == Self::Auto { None } else { AttrDomain::from_i8(self as i8) }
    }
}
impl From<AttrDomain> for AttrDomainSelection {
    fn from(d: AttrDomain) -> Self {
        match d { AttrDomain::Point => Self::Point, AttrDomain::Edge => Self::Edge,
            AttrDomain::Face => Self::Face, AttrDomain::Corner => Self::Corner,
            AttrDomain::Curve => Self::Curve, AttrDomain::Instance => Self::Instance,
            AttrDomain::Layer => Self::Layer }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enum_values() {
        assert_eq!(AttrType::Float3 as i16, 7);
        assert_eq!(AttrType::from_i16(13), Some(AttrType::Float4));
        assert_eq!(AttrDomain::ALL.len(), ATTR_DOMAIN_NUM);
        assert_eq!(AttrDomainSelection::Auto.domain(), None);
        assert_eq!(AttrDomainSelection::from(AttrDomain::Face).domain(), Some(AttrDomain::Face));
    }
}
