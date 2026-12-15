//! Rust counterpart of upstream `usd_mesh_utils.hh`: declaration of the
//! generic mesh-primvar reader over stand-in primvar/mesh records.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_mesh_utils.hh";
pub const ORIGINAL_LINES: u32 = 19;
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
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "constant" => Some(Self::Constant),
            "uniform" => Some(Self::Uniform),
            "varying" => Some(Self::Varying),
            "vertex" => Some(Self::Vertex),
            "faceVarying" => Some(Self::FaceVarying),
            _ => None,
        }
    }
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

/// Flattened primvar payload (indices already resolved).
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

/// Stand-in for `pxr::UsdGeomPrimvar`.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdPrimvar {
    /// Name without the `primvars:` prefix.
    pub name: String,
    /// Sdf type token, e.g. `color3f[]`.
    pub type_name: String,
    pub interpolation: PrimvarInterpolation,
    pub values: PrimvarValues,
    pub colorspace: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshAttribute {
    pub domain: AttrDomain,
    pub values: PrimvarValues,
    /// Stored as one value for the whole domain.
    pub single_value: bool,
}

/// Stand-in mesh: face corner offsets plus named attributes.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Mesh {
    pub verts_num: usize,
    /// Start corner per face plus trailing total.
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

/// The upstream entry-point signature; body in the `_cc` counterpart.
pub trait GenericMeshPrimvarReader {
    fn read_generic_mesh_primvar(
        &self,
        mesh: &mut Mesh,
        primvar: &UsdPrimvar,
        time: f64,
        is_left_handed: bool,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokens_and_ranges() {
        for t in ["constant", "uniform", "varying", "vertex", "faceVarying"] {
            assert_eq!(PrimvarInterpolation::from_token(t).unwrap().token(), t);
        }
        assert_eq!(PrimvarInterpolation::from_token("edge"), None);
        let mesh = Mesh { verts_num: 4, face_offsets: vec![0, 3, 6], ..Default::default() };
        assert_eq!((mesh.faces_num(), mesh.corners_num()), (2, 6));
        assert_eq!(mesh.face_range(1), 3..6);
    }
}
