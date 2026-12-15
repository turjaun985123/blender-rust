//! Rust counterpart of upstream `usd_mesh_utils.cc`: generic mesh
//! primvar conversion, including the face display-color special case.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_mesh_utils.cc";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimvarInterpolation {
    Constant,
    Uniform,
    Varying,
    Vertex,
    FaceVarying,
}

impl PrimvarInterpolation {
    pub fn token(self) -> &'static str {
        match self {
            Self::Constant => "constant",
            Self::Uniform => "uniform",
            Self::Varying => "varying",
            Self::Vertex => "vertex",
            Self::FaceVarying => "faceVarying",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PrimvarValues {
    Floats(Vec<f32>),
    Vec2(Vec<[f32; 2]>),
    Vec3(Vec<[f32; 3]>),
    Vec4(Vec<[f32; 4]>),
    Ints(Vec<i32>),
    Bools(Vec<bool>),
}

impl PrimvarValues {
    pub fn len(&self) -> usize {
        match self {
            Self::Floats(v) => v.len(),
            Self::Vec2(v) => v.len(),
            Self::Vec3(v) => v.len(),
            Self::Vec4(v) => v.len(),
            Self::Ints(v) => v.len(),
            Self::Bools(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdPrimvar {
    pub name: String,
    pub type_name: String,
    pub interpolation: PrimvarInterpolation,
    pub values: PrimvarValues,
    /// Convert-to-scene-linear hook result: when true, color values are
    /// passed through `color_transform` during the copy.
    pub needs_color_conversion: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrType {
    Float,
    Float2,
    Float3,
    ColorFloat,
    Int,
    Bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshAttribute {
    pub domain: AttrDomain,
    pub attr_type: AttrType,
    pub values: PrimvarValues,
    pub single_value: bool,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Mesh {
    pub verts_num: usize,
    pub face_offsets: Vec<usize>,
    pub attributes: HashMap<String, MeshAttribute>,
}

impl Mesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn corners_num(&self) -> usize {
        self.face_offsets.last().copied().unwrap_or(0)
    }
    pub fn face_range(&self, i: usize) -> std::ops::Range<usize> {
        self.face_offsets[i]..self.face_offsets[i + 1]
    }
}

/// USD interpolation -> Blender domain. `constant` is promoted to Point;
/// edge interpolation has no USD counterpart and is unsupported.
pub fn convert_usd_varying_to_blender(interp: PrimvarInterpolation) -> Option<AttrDomain> {
    match interp {
        PrimvarInterpolation::FaceVarying => Some(AttrDomain::Corner),
        PrimvarInterpolation::Vertex | PrimvarInterpolation::Varying => Some(AttrDomain::Point),
        PrimvarInterpolation::Uniform => Some(AttrDomain::Face),
        PrimvarInterpolation::Constant => Some(AttrDomain::Point),
    }
}

/// Sdf type token -> Blender attribute type (subset the readers produce).
pub fn convert_usd_type_to_blender(type_name: &str) -> Option<AttrType> {
    match type_name {
        "float[]" | "double[]" | "half[]" => Some(AttrType::Float),
        "float2[]" | "double2[]" | "half2[]" | "texCoord2f[]" | "texCoord2d[]" | "texCoord2h[]" => {
            Some(AttrType::Float2)
        }
        "float3[]" | "double3[]" | "half3[]" | "vector3f[]" | "point3f[]" | "normal3f[]" => {
            Some(AttrType::Float3)
        }
        "color3f[]" | "color3d[]" | "color3h[]" | "color4f[]" | "color4d[]" | "color4h[]" => {
            Some(AttrType::ColorFloat)
        }
        "int[]" | "int64[]" | "uchar[]" => Some(AttrType::Int),
        "bool[]" => Some(AttrType::Bool),
        _ => None,
    }
}

fn to_rgba(values: &PrimvarValues, index: usize) -> [f32; 4] {
    match values {
        PrimvarValues::Vec3(v) => {
            let c = v[index.min(v.len() - 1)];
            [c[0], c[1], c[2], 1.0]
        }
        PrimvarValues::Vec4(v) => v[index.min(v.len() - 1)],
        _ => [0.0, 0.0, 0.0, 1.0],
    }
}

/// Face/constant `displayColor` lands on the Corner domain because the
/// viewport cannot show face-domain colors as an attribute.
fn read_face_display_color(
    mesh: &mut Mesh,
    primvar: &UsdPrimvar,
    color_transform: &dyn Fn(&mut [f32; 4]),
) {
    if primvar.values.is_empty() {
        return;
    }
    if primvar.interpolation == PrimvarInterpolation::Constant {
        let mut value = to_rgba(&primvar.values, 0);
        if primvar.needs_color_conversion {
            color_transform(&mut value);
        }
        mesh.attributes.insert(
            primvar.name.clone(),
            MeshAttribute {
                domain: AttrDomain::Corner,
                attr_type: AttrType::ColorFloat,
                values: PrimvarValues::Vec4(vec![value]),
                single_value: true,
            },
        );
        return;
    }
    let mut corners = vec![[0.0f32; 4]; mesh.corners_num()];
    for face in 0..mesh.faces_num() {
        if face >= primvar.values.len() {
            break;
        }
        let color = to_rgba(&primvar.values, face);
        for corner in mesh.face_range(face) {
            corners[corner] = color;
        }
    }
    if primvar.needs_color_conversion {
        for color in corners.iter_mut() {
            color_transform(color);
        }
    }
    mesh.attributes.insert(
        primvar.name.clone(),
        MeshAttribute {
            domain: AttrDomain::Corner,
            attr_type: AttrType::ColorFloat,
            values: PrimvarValues::Vec4(corners),
            single_value: false,
        },
    );
}

/// Copy a primvar onto the mesh, reversing face-corner order for
/// left-handed (face-varying) data. Returns a warning on failure.
pub fn copy_primvar_to_blender_attribute(
    mesh: &mut Mesh,
    primvar: &UsdPrimvar,
    attr_type: AttrType,
    domain: AttrDomain,
    is_left_handed: bool,
    color_transform: &dyn Fn(&mut [f32; 4]),
) {
    let mut values = primvar.values.clone();
    if is_left_handed && domain == AttrDomain::Corner {
        // Reverse each face's corner sequence in place.
        fn reverse_faces<T: Copy>(data: &mut [T], mesh: &Mesh) {
            for face in 0..mesh.faces_num() {
                let range = mesh.face_range(face);
                if range.end <= data.len() {
                    data[range].reverse();
                }
            }
        }
        match &mut values {
            PrimvarValues::Floats(v) => reverse_faces(v, mesh),
            PrimvarValues::Vec2(v) => reverse_faces(v, mesh),
            PrimvarValues::Vec3(v) => reverse_faces(v, mesh),
            PrimvarValues::Vec4(v) => reverse_faces(v, mesh),
            PrimvarValues::Ints(v) => reverse_faces(v, mesh),
            PrimvarValues::Bools(v) => reverse_faces(v, mesh),
        }
    }
    if primvar.needs_color_conversion {
        match &mut values {
            PrimvarValues::Vec4(v) => {
                for color in v.iter_mut() {
                    color_transform(color);
                }
            }
            PrimvarValues::Vec3(v) => {
                for color in v.iter_mut() {
                    let mut rgba = [color[0], color[1], color[2], 1.0];
                    color_transform(&mut rgba);
                    *color = [rgba[0], rgba[1], rgba[2]];
                }
            }
            _ => {}
        }
    }
    mesh.attributes.insert(
        primvar.name.clone(),
        MeshAttribute { domain, attr_type, values, single_value: false },
    );
}

/// Upstream entry point. `color_transform` stands in for the colorspace
/// conversion applied to color primvars.
pub fn read_generic_mesh_primvar(
    mesh: &mut Mesh,
    primvar: &UsdPrimvar,
    _time: f64,
    is_left_handed: bool,
    color_transform: &dyn Fn(&mut [f32; 4]),
) -> Option<String> {
    let domain = convert_usd_varying_to_blender(primvar.interpolation);
    let attr_type = convert_usd_type_to_blender(&primvar.type_name);
    let (Some(domain), Some(attr_type)) = (domain, attr_type) else {
        return Some(format!(
            "Primvar '{}' (interpolation {}, type {}) cannot be converted to Blender",
            primvar.name,
            primvar.interpolation.token(),
            primvar.type_name
        ));
    };

    if primvar.name == "displayColor"
        && matches!(
            primvar.interpolation,
            PrimvarInterpolation::Uniform | PrimvarInterpolation::Constant
        )
    {
        read_face_display_color(mesh, primvar, color_transform);
        return None;
    }

    copy_primvar_to_blender_attribute(
        mesh,
        primvar,
        attr_type,
        domain,
        is_left_handed,
        color_transform,
    );
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh() -> Mesh {
        Mesh { verts_num: 4, face_offsets: vec![0, 3, 6], ..Default::default() }
    }

    #[test]
    fn face_display_color_spreads_to_corners() {
        let mut mesh = mesh();
        let primvar = UsdPrimvar {
            name: "displayColor".into(),
            type_name: "color3f[]".into(),
            interpolation: PrimvarInterpolation::Uniform,
            values: PrimvarValues::Vec3(vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]),
            needs_color_conversion: false,
        };
        assert!(read_generic_mesh_primvar(&mut mesh, &primvar, 0.0, false, &|_| {}).is_none());
        let attr = &mesh.attributes["displayColor"];
        assert_eq!(attr.domain, AttrDomain::Corner);
        let PrimvarValues::Vec4(colors) = &attr.values else { panic!("vec4") };
        assert_eq!(colors.len(), 6);
        assert_eq!(colors[0], [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(colors[5], [0.0, 1.0, 0.0, 1.0]);
    }

    #[test]
    fn constant_display_color_is_single_value() {
        let mut mesh = mesh();
        let primvar = UsdPrimvar {
            name: "displayColor".into(),
            type_name: "color4f[]".into(),
            interpolation: PrimvarInterpolation::Constant,
            values: PrimvarValues::Vec4(vec![[0.25, 0.5, 0.75, 1.0]]),
            needs_color_conversion: false,
        };
        read_generic_mesh_primvar(&mut mesh, &primvar, 0.0, false, &|_| {});
        assert!(mesh.attributes["displayColor"].single_value);
    }

    #[test]
    fn left_handed_face_varying_reverses_corners() {
        let mut mesh = mesh();
        let primvar = UsdPrimvar {
            name: "st".into(),
            type_name: "texCoord2f[]".into(),
            interpolation: PrimvarInterpolation::FaceVarying,
            values: PrimvarValues::Vec2(vec![
                [0.0, 0.0],
                [1.0, 0.0],
                [2.0, 0.0],
                [3.0, 0.0],
                [4.0, 0.0],
                [5.0, 0.0],
            ]),
            needs_color_conversion: false,
        };
        read_generic_mesh_primvar(&mut mesh, &primvar, 0.0, true, &|_| {});
        let PrimvarValues::Vec2(uvs) = &mesh.attributes["st"].values else { panic!("vec2") };
        assert_eq!(uvs[0], [2.0, 0.0]);
        assert_eq!(uvs[3], [5.0, 0.0]);
    }

    #[test]
    fn unknown_type_warns() {
        let mut mesh = mesh();
        let primvar = UsdPrimvar {
            name: "weird".into(),
            type_name: "matrix4d[]".into(),
            interpolation: PrimvarInterpolation::Vertex,
            values: PrimvarValues::Floats(vec![0.0]),
            needs_color_conversion: false,
        };
        assert!(read_generic_mesh_primvar(&mut mesh, &primvar, 0.0, false, &|_| {}).is_some());
        assert!(mesh.attributes.is_empty());
    }
}
