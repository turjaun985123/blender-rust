//! Rust port of `intern/cycles/hydra/util.cpp`: scene-index prim lookup,
//! primvar reads and conversion of primvar values into Cycles attributes.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/util.cpp";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: HdSceneDelegate/scene index and AttributeSet storage are stand-ins";

use std::collections::HashMap;

/// Scene index stand-in: prim id -> data-source descriptor.
pub type SceneIndex = HashMap<String, String>;
pub fn get_prim(delegate_present: bool, index: Option<&SceneIndex>, id: &str)
                -> Option<String> {
    if !delegate_present { return None; }
    index?.get(id).cloned()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Uniform, Varying, Vertex, FaceVarying, Instance, Count }
impl Interpolation {
    pub fn from_token(token: &str) -> Self {
        match token {
            "constant" => Self::Constant, "uniform" => Self::Uniform,
            "varying" => Self::Varying, "vertex" => Self::Vertex,
            "faceVarying" => Self::FaceVarying, "instance" => Self::Instance,
            _ => Self::Count,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrimvarValue {
    Empty, Floats(Vec<f32>), Vec2s(Vec<[f32; 2]>), Vec3s(Vec<[f32; 3]>),
    Vec4s(Vec<[f32; 4]>), Unsupported(i32),
}
impl PrimvarValue {
    pub fn is_empty(&self) -> bool { matches!(self, PrimvarValue::Empty) }
    pub fn array_size(&self) -> usize {
        match self {
            PrimvarValue::Empty | PrimvarValue::Unsupported(_) => 0,
            PrimvarValue::Floats(v) => v.len(), PrimvarValue::Vec2s(v) => v.len(),
            PrimvarValue::Vec3s(v) => v.len(), PrimvarValue::Vec4s(v) => v.len(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PrimvarEntry {
    pub value: PrimvarValue,
    pub interpolation: Option<String>,
    pub role: Option<String>,
}
pub type PrimvarsSchema = HashMap<String, PrimvarEntry>;

pub fn read_primvar(primvars: Option<&PrimvarsSchema>, name: &str) -> PrimvarValue {
    match primvars.and_then(|p| p.get(name)) {
        Some(e) => e.value.clone(),
        None => PrimvarValue::Empty,
    }
}
pub fn read_primvar_interpolation(primvars: Option<&PrimvarsSchema>, name: &str)
                                  -> Interpolation {
    match primvars.and_then(|p| p.get(name)).and_then(|e| e.interpolation.as_deref()) {
        Some(t) => Interpolation::from_token(t),
        None => Interpolation::Count,
    }
}
pub fn read_primvar_role(primvars: Option<&PrimvarsSchema>, name: &str) -> String {
    primvars.and_then(|p| p.get(name)).and_then(|e| e.role.clone())
        .unwrap_or_default()
}
pub fn primvar_names_at_interpolation(primvars: Option<&PrimvarsSchema>,
                                      interpolation: Interpolation) -> Vec<String> {
    let Some(primvars) = primvars else { return Vec::new() };
    let mut names: Vec<String> = primvars.keys()
        .filter(|n| read_primvar_interpolation(Some(primvars), n) == interpolation)
        .cloned().collect();
    names.sort();
    names
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeElement {
    Vertex, Face, Corner, Object, Curve, CurveKey, CurveKeyNormal, Voxel,
}
impl AttributeElement {
    /// Normal elements pack vec3 data as packed normals upstream.
    pub fn is_normal(&self) -> bool {
        matches!(self, AttributeElement::CurveKeyNormal)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeStandard { None, Uv, VertexColor, VertexNormal, Position }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeType { Float, Float2, Vector, Normal, Float4 }

#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub attr_type: AttributeType,
    pub element: AttributeElement,
    pub standard: AttributeStandard,
    pub data: Vec<f32>, // flattened components
    pub byte_size: usize,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeSet {
    pub attributes: Vec<Attribute>,
    pub warnings: Vec<String>,
}

/// Convert a primvar value into an attribute. Unsupported tuple types warn
/// and add nothing; normal elements convert vec3 -> packed normal layout
/// (modelled as normalised xyz triples).
pub fn apply_primvars(attributes: &mut AttributeSet, name: &str,
                      value: &PrimvarValue, elem: AttributeElement,
                      std: AttributeStandard) {
    let (attr_type, data, elem_bytes): (AttributeType, Vec<f32>, usize) = match value {
        PrimvarValue::Floats(v) => (AttributeType::Float, v.clone(), 4),
        PrimvarValue::Vec2s(v) => (AttributeType::Float2,
            v.iter().flat_map(|x| *x).collect(), 8),
        PrimvarValue::Vec3s(v) => {
            if elem.is_normal() {
                let data = v.iter().flat_map(|x| {
                    let len = (x[0]*x[0] + x[1]*x[1] + x[2]*x[2]).sqrt();
                    if len > 0.0 { [x[0]/len, x[1]/len, x[2]/len] } else { *x }
                }).collect();
                (AttributeType::Normal, data, 4) // packed_normal is 4 bytes
            } else {
                (AttributeType::Vector, v.iter().flat_map(|x| *x).collect(), 12)
            }
        }
        PrimvarValue::Vec4s(v) => (AttributeType::Float4,
            v.iter().flat_map(|x| *x).collect(), 16),
        PrimvarValue::Unsupported(t) => {
            attributes.warnings.push(format!("Unsupported attribute type {t}"));
            return;
        }
        PrimvarValue::Empty => {
            attributes.warnings.push("Unsupported attribute type -1".to_string());
            return;
        }
    };
    let byte_size = value.array_size() * elem_bytes;
    attributes.attributes.push(Attribute {
        name: name.to_string(), attr_type, element: elem, standard: std,
        data, byte_size,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prim_lookup_and_reads() {
        let mut index: SceneIndex = HashMap::new();
        index.insert("/mesh".into(), "ds".into());
        assert_eq!(get_prim(true, Some(&index), "/mesh").as_deref(), Some("ds"));
        assert!(get_prim(false, Some(&index), "/mesh").is_none());
        assert!(get_prim(true, None, "/mesh").is_none());
        let mut p: PrimvarsSchema = HashMap::new();
        p.insert("widths".into(), PrimvarEntry {
            value: PrimvarValue::Floats(vec![0.1]),
            interpolation: Some("constant".into()), role: None });
        assert_eq!(read_primvar_interpolation(Some(&p), "widths"),
                   Interpolation::Constant);
        assert!(read_primvar(Some(&p), "nope").is_empty());
    }
    #[test]
    fn apply_conversions() {
        let mut set = AttributeSet::default();
        apply_primvars(&mut set, "st",
                       &PrimvarValue::Vec2s(vec![[0.0, 1.0], [1.0, 0.0]]),
                       AttributeElement::Corner, AttributeStandard::Uv);
        assert_eq!(set.attributes[0].attr_type, AttributeType::Float2);
        assert_eq!(set.attributes[0].byte_size, 16);
        apply_primvars(&mut set, "N",
                       &PrimvarValue::Vec3s(vec![[0.0, 0.0, 2.0]]),
                       AttributeElement::CurveKeyNormal,
                       AttributeStandard::VertexNormal);
        assert_eq!(set.attributes[1].attr_type, AttributeType::Normal);
        assert_eq!(set.attributes[1].data, [0.0, 0.0, 1.0]);
        assert_eq!(set.attributes[1].byte_size, 4);
        apply_primvars(&mut set, "bad", &PrimvarValue::Unsupported(7),
                       AttributeElement::Vertex, AttributeStandard::None);
        assert_eq!(set.attributes.len(), 2);
        assert_eq!(set.warnings.len(), 1);
    }
}
