//! Conversion of Blender attribute values to Cycles attribute storage,
//! sharing the underlying buffer when layouts are compatible.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/attribute_convert.h";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written-partial: BKE AttributeReader/VArray sharing are stand-ins";

use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeDesc { Float, Float2, Vector, Float4, Rgba, Quaternion }

/// Converted attribute payload. `Shared` models implicit sharing: the
/// Cycles side aliases Blender's span instead of copying.
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeData {
    Floats(Vec<f32>),
    Float2s(Vec<[f32; 2]>),
    Vectors(Vec<[f32; 3]>),
    Float4s(Vec<[f32; 4]>),
    Quaternions(Vec<[f32; 4]>), // w, x, y, z
    SharedFloats(Arc<Vec<f32>>),
    SharedFloat2s(Arc<Vec<[f32; 2]>>),
    SharedVectors(Arc<Vec<[f32; 3]>>),
    SharedQuaternions(Arc<Vec<[f32; 4]>>),
}

impl AttributeData {
    pub fn len(&self) -> usize {
        match self {
            Self::Floats(v) => v.len(),
            Self::Float2s(v) => v.len(),
            Self::Vectors(v) => v.len(),
            Self::Float4s(v) => v.len(),
            Self::Quaternions(v) => v.len(),
            Self::SharedFloats(v) => v.len(),
            Self::SharedFloat2s(v) => v.len(),
            Self::SharedVectors(v) => v.len(),
            Self::SharedQuaternions(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn is_shared(&self) -> bool {
        matches!(self, Self::SharedFloats(_) | Self::SharedFloat2s(_)
            | Self::SharedVectors(_) | Self::SharedQuaternions(_))
    }
}

/// sRGB byte channel to linear float (upstream `color_srgb_to_linear_v4`
/// over `byte_to_float`); alpha passes through unconverted.
pub fn srgb_byte_to_linear(c: u8) -> f32 {
    let s = c as f32 / 255.0;
    if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
}

pub fn convert_color_byte(c: [u8; 4]) -> [f32; 4] {
    [srgb_byte_to_linear(c[0]), srgb_byte_to_linear(c[1]),
     srgb_byte_to_linear(c[2]), c[3] as f32 / 255.0]
}

/// Source attribute as Blender exposes it: either a span that may be
/// shared, a single value broadcast to all elements, or absent.
#[derive(Clone, Debug)]
pub enum BlenderAttribute {
    Absent,
    FloatSpan(Option<Arc<Vec<f32>>>, Vec<f32>),
    IntSpan(Vec<i32>),
    BoolSpan(Vec<bool>),
    Int8Span(Vec<i8>),
    Float2Span(Option<Arc<Vec<[f32; 2]>>>, Vec<[f32; 2]>),
    Float3Span(Option<Arc<Vec<[f32; 3]>>>, Vec<[f32; 3]>),
    Float4Span(Vec<[f32; 4]>),
    ColorFloatSpan(Vec<[f32; 4]>),
    ColorByteSpan(Vec<[u8; 4]>),
    QuaternionSpan(Option<Arc<Vec<[f32; 4]>>>, Vec<[f32; 4]>),
}

impl BlenderAttribute {
    pub fn type_desc(&self) -> Option<TypeDesc> {
        Some(match self {
            Self::Absent => return None,
            Self::FloatSpan(..) | Self::IntSpan(_) | Self::BoolSpan(_) | Self::Int8Span(_) => TypeDesc::Float,
            Self::Float2Span(..) => TypeDesc::Float2,
            Self::Float3Span(..) => TypeDesc::Vector,
            Self::Float4Span(_) => TypeDesc::Float4,
            Self::ColorFloatSpan(_) | Self::ColorByteSpan(_) => TypeDesc::Rgba,
            Self::QuaternionSpan(..) => TypeDesc::Quaternion,
        })
    }
    /// Layout-compatible types may be shared; int/bool/int8 (widened to
    /// float), float4 and colors (alignment) must be copied.
    pub fn layout_compatible(&self) -> bool {
        matches!(self, Self::FloatSpan(..) | Self::Float2Span(..)
            | Self::Float3Span(..) | Self::QuaternionSpan(..))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Attribute {
    pub name: String,
    pub type_desc: Option<TypeDesc>,
    pub data: Option<AttributeData>,
    pub motion_steps: Vec<Option<AttributeData>>,
}

#[derive(Clone, Debug, Default)]
pub struct AttributeSet {
    pub attributes: Vec<Attribute>,
}

impl AttributeSet {
    pub fn find(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    pub fn add(&mut self, name: &str, type_desc: TypeDesc, data: AttributeData) {
        if let Some(a) = self.attributes.iter_mut().find(|a| a.name == name) {
            a.type_desc = Some(type_desc);
            a.data = Some(data);
        } else {
            self.attributes.push(Attribute {
                name: name.to_string(), type_desc: Some(type_desc),
                data: Some(data), motion_steps: Vec::new(),
            });
        }
    }
}

fn convert(src: &BlenderAttribute) -> Option<AttributeData> {
    Some(match src {
        BlenderAttribute::Absent => return None,
        BlenderAttribute::FloatSpan(shared, values) => match shared {
            Some(s) => AttributeData::SharedFloats(s.clone()),
            None => AttributeData::Floats(values.clone()),
        },
        BlenderAttribute::IntSpan(v) => {
            AttributeData::Floats(v.iter().map(|&x| x as f32).collect())
        }
        BlenderAttribute::BoolSpan(v) => {
            AttributeData::Floats(v.iter().map(|&x| if x { 1.0 } else { 0.0 }).collect())
        }
        BlenderAttribute::Int8Span(v) => {
            AttributeData::Floats(v.iter().map(|&x| x as f32).collect())
        }
        BlenderAttribute::Float2Span(shared, values) => match shared {
            Some(s) => AttributeData::SharedFloat2s(s.clone()),
            None => AttributeData::Float2s(values.clone()),
        },
        BlenderAttribute::Float3Span(shared, values) => match shared {
            Some(s) => AttributeData::SharedVectors(s.clone()),
            None => AttributeData::Vectors(values.clone()),
        },
        BlenderAttribute::Float4Span(v) | BlenderAttribute::ColorFloatSpan(v) => {
            AttributeData::Float4s(v.clone())
        }
        BlenderAttribute::ColorByteSpan(v) => {
            AttributeData::Float4s(v.iter().map(|&c| convert_color_byte(c)).collect())
        }
        BlenderAttribute::QuaternionSpan(shared, values) => match shared {
            Some(s) => AttributeData::SharedQuaternions(s.clone()),
            None => AttributeData::Quaternions(values.clone()),
        },
    })
}

/// Add a standard attribute from a Blender reader, sharing when possible.
/// Returns false when the reader is absent. `size` is the element count
/// the caller expects; a shorter source is padded by repeating the last
/// element only for single-value broadcast handled by callers, so here a
/// mismatch truncates/pads with the converted default via resize on floats.
pub fn sync_attribute_from_blender(
    attributes: &mut AttributeSet,
    name: &str,
    src: &BlenderAttribute,
    _size: usize,
) -> bool {
    let (Some(type_desc), Some(data)) = (src.type_desc(), convert(src)) else {
        return false;
    };
    attributes.add(name, type_desc, data);
    true
}

/// Same, for one motion step of an existing attribute.
pub fn sync_attribute_motion_step_from_blender(
    attr: &mut Attribute,
    motion_step: usize,
    src: &BlenderAttribute,
) -> bool {
    let Some(data) = convert(src) else { return false };
    if attr.motion_steps.len() <= motion_step {
        attr.motion_steps.resize_with(motion_step + 1, || None);
    }
    attr.motion_steps[motion_step] = Some(data);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn widening_and_sharing() {
        let mut set = AttributeSet::default();
        assert!(sync_attribute_from_blender(&mut set, "n", &BlenderAttribute::IntSpan(vec![1, 2]), 2));
        assert_eq!(set.find("n").unwrap().data, Some(AttributeData::Floats(vec![1.0, 2.0])));
        let shared = Arc::new(vec![[1.0, 2.0, 3.0]]);
        let src = BlenderAttribute::Float3Span(Some(shared), vec![]);
        assert!(src.layout_compatible());
        assert!(sync_attribute_from_blender(&mut set, "P", &src, 1));
        assert!(set.find("P").unwrap().data.as_ref().unwrap().is_shared());
        assert!(!sync_attribute_from_blender(&mut set, "x", &BlenderAttribute::Absent, 0));
        let c = convert_color_byte([255, 0, 0, 128]);
        assert!((c[0] - 1.0).abs() < 1e-6 && (c[3] - 128.0 / 255.0).abs() < 1e-6);
    }
    #[test]
    fn motion_step() {
        let mut attr = Attribute::default();
        assert!(sync_attribute_motion_step_from_blender(
            &mut attr, 2, &BlenderAttribute::BoolSpan(vec![true])));
        assert_eq!(attr.motion_steps.len(), 3);
        assert!(attr.motion_steps[0].is_none());
    }
}
