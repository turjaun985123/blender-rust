//! Conversion of upstream Blender file `source/blender/python/bmesh/bmesh_py_geometry.cc` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_geometry.cc";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyArg_ParseTuple, PyModule_Create, mathutils array parsing)";

pub const MODULE_NAME: &str = "bmesh.geometry";
pub const MODULE_DOC: &str =
    "This module provides access to bmesh geometry evaluation functions.\n";

pub const INTERSECT_FACE_POINT_DOC: &str = ".. function:: intersect_face_point(face, point)\n\n   Tests if the projection of a point is inside a face (using the face's normal).\n\n   :param face: The face to test.\n   :type face: :class:`bmesh.types.BMFace`\n   :param point: The 3D point to test.\n   :type point: tuple[float, float, float] | Sequence[float]\n   :return: True when the projection of the point is in the face.\n   :rtype: bool\n";

/// Face stand-in: ordered loop vertex coordinates plus validity
/// (an invalidated face fails `BPY_BM_CHECK_OBJ` upstream).
#[derive(Clone, Debug, PartialEq)]
pub struct BmFace {
    pub verts: Vec<[f32; 3]>,
    pub valid: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeometryError {
    /// Invalidated element (`BPY_BM_CHECK_OBJ`).
    InvalidFace,
    /// Point sequence was not exactly 3 numbers.
    BadPoint { len: usize },
    /// Face has fewer than 3 vertices / degenerate normal.
    DegenerateFace,
}
impl GeometryError {
    pub fn message(&self) -> String {
        match self {
            GeometryError::InvalidFace => "BMFace is invalid".to_string(),
            GeometryError::BadPoint { len } => {
                format!("intersect_face_point: expected 3 values, got {len}")
            }
            GeometryError::DegenerateFace => "face has no usable normal".to_string(),
        }
    }
}

/// Parse the `point` argument (`mathutils_array_parse(point, 3, 3)`).
pub fn parse_point(values: &[f64]) -> Result<[f32; 3], GeometryError> {
    if values.len() != 3 {
        return Err(GeometryError::BadPoint { len: values.len() });
    }
    Ok([values[0] as f32, values[1] as f32, values[2] as f32])
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Newell normal of the face polygon.
pub fn face_normal(face: &BmFace) -> [f32; 3] {
    let mut normal = [0.0f32; 3];
    let n = face.verts.len();
    for i in 0..n {
        let a = face.verts[i];
        let b = face.verts[(i + 1) % n];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normal
}

/// `BM_face_point_inside_test`: project the point onto the face plane
/// along the face normal, then test containment in the polygon.
/// Winding-agnostic: every edge must keep the point on the same side
/// (boundary counts as inside).
pub fn face_point_inside_test(face: &BmFace, point: [f32; 3]) -> bool {
    if face.verts.len() < 3 {
        return false;
    }
    let normal = face_normal(face);
    if dot(normal, normal) == 0.0 {
        return false;
    }
    let n = face.verts.len();
    let mut sign = 0.0f32;
    for i in 0..n {
        let a = face.verts[i];
        let b = face.verts[(i + 1) % n];
        let edge = sub(b, a);
        let to_point = sub(point, a);
        let side = dot(cross(edge, to_point), normal);
        if side != 0.0 {
            if sign == 0.0 {
                sign = side;
            } else if (side > 0.0) != (sign > 0.0) {
                return false;
            }
        }
    }
    true
}

/// `bpy_bm_geometry_intersect_face_point(face, point)`.
pub fn intersect_face_point(face: &BmFace, point_values: &[f64]) -> Result<bool, GeometryError> {
    if !face.valid {
        return Err(GeometryError::InvalidFace);
    }
    let point = parse_point(point_values)?;
    if face.verts.len() < 3 || dot(face_normal(face), face_normal(face)) == 0.0 {
        return Err(GeometryError::DegenerateFace);
    }
    Ok(face_point_inside_test(face, point))
}

/// Method table for the module.
pub const METHODS: &[(&str, &str)] = &[("intersect_face_point", INTERSECT_FACE_POINT_DOC)];

/// Stand-in result of `BPyInit_bmesh_geometry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeometryModule {
    pub name: &'static str,
    pub methods: Vec<&'static str>,
}
pub fn init_bmesh_geometry() -> GeometryModule {
    GeometryModule {
        name: MODULE_NAME,
        methods: METHODS.iter().map(|(name, _)| *name).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> BmFace {
        BmFace {
            verts: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            valid: true,
        }
    }
    #[test]
    fn inside_outside_and_projection() {
        let face = quad();
        assert_eq!(intersect_face_point(&face, &[0.5, 0.5, 0.0]), Ok(true));
        // Projection along the normal: height does not matter.
        assert_eq!(intersect_face_point(&face, &[0.5, 0.5, 10.0]), Ok(true));
        assert_eq!(intersect_face_point(&face, &[2.0, 0.5, 0.0]), Ok(false));
        assert_eq!(intersect_face_point(&face, &[0.0, 0.5, 0.0]), Ok(true));
    }
    #[test]
    fn errors() {
        let mut face = quad();
        face.valid = false;
        assert_eq!(
            intersect_face_point(&face, &[0.5, 0.5, 0.0]),
            Err(GeometryError::InvalidFace)
        );
        assert_eq!(
            intersect_face_point(&quad(), &[0.5, 0.5]),
            Err(GeometryError::BadPoint { len: 2 })
        );
    }
    #[test]
    fn module_shape() {
        assert_eq!(init_bmesh_geometry().methods, vec!["intersect_face_point"]);
    }
}
