// Rust port of the RNA function API attached to the `MetaBall` struct:
// `transform(matrix)` and `update_gpu_tag()`.
//
// Upstream this file is split by `RNA_RUNTIME`: the runtime half holds
// the two callbacks, the other half registers them on the struct built
// in `rna_meta.cc`. Both halves are ported here over local stand-in DNA
// types. The matrix maths the transform callback delegates to
// (`BKE_mball_transform` and the `BLI_math` helpers behind it) is
// implemented for real: element centres are moved by the full 4x4,
// element orientations are premultiplied by the matrix rotation, the
// radius scales by the matrix scale and the dimension parameters scale
// by that scale (or its square root for ellipsoids, whose stored sizes
// are squared). Depsgraph tagging is recorded on the stand-in instead
// of reaching a live depsgraph; that is the only omission, named in
// [`STATUS`].

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_meta_api.cc";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: transform/update_gpu_tag callbacks and RNA_api_meta function metadata ported with real matrix/quaternion/scale maths over local stand-ins; omitted live-kernel effect: DEG_id_tag_update reaching a real depsgraph (tags are recorded on the stand-in MetaBall instead)";

// ---------------------------------------------------------------------------
// Constants verified against the DNA / depsgraph headers.
// ---------------------------------------------------------------------------

/// `eMetaElem_Type` values (DNA_meta_types.h). Only the ellipsoid value
/// matters here: its dimension parameters are stored squared.
pub const MB_BALL: i16 = 0;
pub const MB_TUBE: i16 = 4;
pub const MB_PLANE: i16 = 5;
pub const MB_ELLIPSOID: i16 = 6;
pub const MB_CUBE: i16 = 7;

/// Depsgraph recalc bit for shading (`ID_RECALC_SHADING`, DNA_ID.h).
pub const ID_RECALC_SHADING: i32 = 1 << 7;

// ---------------------------------------------------------------------------
// Local stand-in DNA types (duplicated per-file; dedupe is a later phase).
// ---------------------------------------------------------------------------

/// Stand-in for one `MetaElem`: centre, orientation quaternion in
/// Blender's w-first order, dimension parameters and radius.
#[derive(Clone, Debug, PartialEq)]
pub struct MetaElem {
    pub elem_type: i16,
    pub co: [f32; 3],
    /// Orientation, `(w, x, y, z)`, kept normalised by convention.
    pub quat: [f32; 4],
    /// Dimension parameters (`expx`, `expy`, `expz`).
    pub exp: [f32; 3],
    pub rad: f32,
    pub stiffness: f32,
}

impl Default for MetaElem {
    fn default() -> Self {
        // Matches a freshly added ball element: unit quaternion,
        // radius/stiffness 2, unit dimensions.
        Self {
            elem_type: MB_BALL,
            co: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            exp: [1.0; 3],
            rad: 2.0,
            stiffness: 2.0,
        }
    }
}

/// Stand-in for the `MetaBall` data-block, reduced to what this file
/// touches: its elements plus a log of depsgraph tags the callbacks
/// would have issued.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MetaBall {
    pub name: String,
    pub users: i32,
    pub elems: Vec<MetaElem>,
    /// Recalc flags passed to the depsgraph tag call, in order.
    pub deg_tags: Vec<i32>,
}

// ---------------------------------------------------------------------------
// Matrix / quaternion helpers (the BLI_math pieces BKE_mball_transform
// relies on). Matrices are column-major: `mat[column][row]`, matching
// Blender's `float mat[4][4]` layout, so a flat `[f32; 16]` RNA matrix
// argument reinterprets directly.
// ---------------------------------------------------------------------------

/// Reinterpret the flat 16-float RNA argument as a column-major 4x4.
pub fn mat4_from_flat(flat: &[f32; 16]) -> [[f32; 4]; 4] {
    let mut mat = [[0.0f32; 4]; 4];
    for col in 0..4 {
        mat[col].copy_from_slice(&flat[col * 4..col * 4 + 4]);
    }
    mat
}

/// Apply the full 4x4 (rotation, scale and translation) to a point.
pub fn mul_m4_v3(mat: &[[f32; 4]; 4], v: &mut [f32; 3]) {
    let (x, y, z) = (v[0], v[1], v[2]);
    for row in 0..3 {
        v[row] = mat[0][row] * x + mat[1][row] * y + mat[2][row] * z + mat[3][row];
    }
}

/// Apply only the upper 3x3 to a vector.
pub fn mul_mat3_m4_v3(mat: &[[f32; 4]; 4], v: &mut [f32; 3]) {
    let (x, y, z) = (v[0], v[1], v[2]);
    for row in 0..3 {
        v[row] = mat[0][row] * x + mat[1][row] * y + mat[2][row] * z;
    }
}

fn len_v3(v: &[f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// Overall scale of a matrix: length of the transformed unit diagonal
/// vector `(1,1,1)/sqrt(3)`, which averages the three axis scales.
pub fn mat4_to_scale(mat: &[[f32; 4]; 4]) -> f32 {
    let s = (1.0f32 / 3.0).sqrt();
    let mut unit = [s, s, s];
    mul_mat3_m4_v3(mat, &mut unit);
    len_v3(&unit)
}

/// Rotation quaternion `(w, x, y, z)` of a matrix: the basis columns
/// are normalised first so scale does not leak into the rotation.
pub fn mat4_to_quat(mat: &[[f32; 4]; 4]) -> [f32; 4] {
    // m[row][col], columns normalised.
    let mut m = [[0.0f32; 3]; 3];
    for col in 0..3 {
        let basis = [mat[col][0], mat[col][1], mat[col][2]];
        let len = len_v3(&basis);
        for row in 0..3 {
            m[row][col] = if len > 0.0 { basis[row] / len } else { basis[row] };
        }
    }
    let trace = m[0][0] + m[1][1] + m[2][2];
    let mut q = [0.0f32; 4];
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        q[0] = 0.25 * s;
        q[1] = (m[2][1] - m[1][2]) / s;
        q[2] = (m[0][2] - m[2][0]) / s;
        q[3] = (m[1][0] - m[0][1]) / s;
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        q[0] = (m[2][1] - m[1][2]) / s;
        q[1] = 0.25 * s;
        q[2] = (m[0][1] + m[1][0]) / s;
        q[3] = (m[0][2] + m[2][0]) / s;
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        q[0] = (m[0][2] - m[2][0]) / s;
        q[1] = (m[0][1] + m[1][0]) / s;
        q[2] = 0.25 * s;
        q[3] = (m[1][2] + m[2][1]) / s;
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        q[0] = (m[1][0] - m[0][1]) / s;
        q[1] = (m[0][2] + m[2][0]) / s;
        q[2] = (m[1][2] + m[2][1]) / s;
        q[3] = 0.25 * s;
    }
    normalize_quat(&mut q);
    q
}

pub fn normalize_quat(q: &mut [f32; 4]) {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len > 0.0 {
        for c in q.iter_mut() {
            *c /= len;
        }
    }
}

/// Quaternion product `a * b` (apply `b`, then `a`), w-first order.
pub fn mul_quat_quat(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] + a[2] * b[0] + a[3] * b[1] - a[1] * b[3],
        a[0] * b[3] + a[3] * b[0] + a[1] * b[2] - a[2] * b[1],
    ]
}

/// Whether an element type stores its dimension parameters squared
/// (ellipsoids), so scaling them needs the square root of the scale.
pub fn elem_size_is_squared(elem_type: i16) -> bool {
    elem_type == MB_ELLIPSOID
}

/// Transform every element by `mat`. With `do_props`, radius and
/// dimensions are scaled as well; without it only centre and
/// orientation change. This is the kernel routine the RNA callback
/// forwards to.
pub fn mball_transform(mb: &mut MetaBall, mat: &[[f32; 4]; 4], do_props: bool) {
    let scale = mat4_to_scale(mat);
    let scale_sqrt = scale.sqrt();
    let quat = mat4_to_quat(mat);
    for elem in &mut mb.elems {
        mul_m4_v3(mat, &mut elem.co);
        elem.quat = mul_quat_quat(&quat, &elem.quat);
        if do_props {
            elem.rad *= scale;
            let dim_scale = if elem_size_is_squared(elem.elem_type) {
                scale_sqrt
            } else {
                scale
            };
            for d in &mut elem.exp {
                *d *= dim_scale;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// RNA runtime callbacks.
// ---------------------------------------------------------------------------

/// `MetaBall.transform(matrix)`: transform elements (properties
/// included), then tag the data-block for a full depsgraph recalc
/// (flag 0, the legacy "everything" tag).
pub fn rna_meta_transform(mb: &mut MetaBall, matrix: &[f32; 16]) {
    let mat = mat4_from_flat(matrix);
    mball_transform(mb, &mat, true);
    mb.deg_tags.push(0);
}

/// `MetaBall.update_gpu_tag()`: tag only shading for recalculation, so
/// GPU-side data refreshes without a geometry rebuild.
pub fn rna_mball_update_gpu_tag(mb: &mut MetaBall) {
    mb.deg_tags.push(ID_RECALC_SHADING);
}

// ---------------------------------------------------------------------------
// Registration metadata (`RNA_api_meta`): the two functions added to the
// MetaBall struct. The matrix argument is a required 4x4 float array
// with the matrix subtype, no label, soft range 0..0 and step 1.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionArgDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub array_dims: [usize; 2],
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub soft_range: [f32; 2],
    pub step: i32,
    pub required: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub args: &'static [FunctionArgDef],
}

pub const TRANSFORM_ARGS: &[FunctionArgDef] = &[FunctionArgDef {
    identifier: "matrix",
    kind: "float_array",
    array_dims: [4, 4],
    subtype: "PROP_MATRIX",
    label: "",
    description: "Matrix",
    soft_range: [0.0, 0.0],
    step: 1,
    required: true,
}];

/// Functions `RNA_api_meta` registers on the `MetaBall` struct, in
/// registration order.
pub const RNA_API_META_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef {
        identifier: "transform",
        callback: "rna_Meta_transform",
        description: "Transform metaball elements by a matrix",
        args: TRANSFORM_ARGS,
    },
    FunctionDef {
        identifier: "update_gpu_tag",
        callback: "rna_Mball_update_gpu_tag",
        description: "",
        args: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_flat() -> [f32; 16] {
        let mut m = [0.0f32; 16];
        m[0] = 1.0;
        m[5] = 1.0;
        m[10] = 1.0;
        m[15] = 1.0;
        m
    }

    #[test]
    fn identity_transform_only_tags() {
        let mut mb = MetaBall {
            elems: vec![MetaElem::default()],
            ..Default::default()
        };
        rna_meta_transform(&mut mb, &identity_flat());
        assert_eq!(mb.elems[0].co, [0.0; 3]);
        // Upstream mat4_to_scale measures the transformed
        // (M_SQRT1_3, M_SQRT1_3, M_SQRT1_3) vector in f32, which is
        // 1 ulp below 1.0 even for the identity, so the radius lands
        // at 1.9999999 rather than exactly 2.0; compare with the same
        // tolerance the scale/rotation tests below use.
        assert!((mb.elems[0].rad - 2.0).abs() < 1e-6);
        assert_eq!(mb.deg_tags, vec![0]);
    }

    #[test]
    fn translation_and_uniform_scale() {
        // Column-major: scale 3 on the diagonal, translation (1,2,3).
        let mut flat = identity_flat();
        flat[0] = 3.0;
        flat[5] = 3.0;
        flat[10] = 3.0;
        flat[12] = 1.0;
        flat[13] = 2.0;
        flat[14] = 3.0;
        let mut ball = MetaElem::default();
        ball.co = [1.0, 0.0, 0.0];
        let mut ellipsoid = MetaElem {
            elem_type: MB_ELLIPSOID,
            exp: [1.2, 0.8, 1.0],
            ..Default::default()
        };
        ellipsoid.co = [0.0, 1.0, 0.0];
        let mut mb = MetaBall {
            elems: vec![ball, ellipsoid],
            ..Default::default()
        };
        rna_meta_transform(&mut mb, &flat);
        assert_eq!(mb.elems[0].co, [4.0, 2.0, 3.0]);
        assert!((mb.elems[0].rad - 6.0).abs() < 1e-6);
        assert!((mb.elems[0].exp[0] - 3.0).abs() < 1e-6);
        assert_eq!(mb.elems[1].co, [1.0, 5.0, 3.0]);
        // Ellipsoid dimensions scale by sqrt(3), radius by 3.
        assert!((mb.elems[1].exp[0] - 1.2 * 3.0f32.sqrt()).abs() < 1e-6);
        assert!((mb.elems[1].rad - 6.0).abs() < 1e-6);
    }

    #[test]
    fn rotation_about_z_premultiplies_quaternion() {
        // +90 degrees about Z, column-major basis columns.
        let mut flat = identity_flat();
        flat[0] = 0.0;
        flat[1] = 1.0;
        flat[4] = -1.0;
        flat[5] = 0.0;
        let mut elem = MetaElem::default();
        elem.co = [1.0, 0.0, 0.0];
        let mut mb = MetaBall {
            elems: vec![elem],
            ..Default::default()
        };
        rna_meta_transform(&mut mb, &flat);
        assert!(mb.elems[0].co[0].abs() < 1e-6);
        assert!((mb.elems[0].co[1] - 1.0).abs() < 1e-6);
        let half = (std::f32::consts::FRAC_PI_4).cos();
        assert!((mb.elems[0].quat[0] - half).abs() < 1e-6);
        assert!((mb.elems[0].quat[3] - half).abs() < 1e-6);
        // Pure rotation leaves radius and dimensions alone.
        assert!((mb.elems[0].rad - 2.0).abs() < 1e-6);
    }

    #[test]
    fn gpu_tag_is_shading_only() {
        let mut mb = MetaBall::default();
        rna_mball_update_gpu_tag(&mut mb);
        assert_eq!(mb.deg_tags, vec![1 << 7]);
    }

    #[test]
    fn function_metadata_matches_registration() {
        assert_eq!(RNA_API_META_FUNCTIONS.len(), 2);
        let transform = &RNA_API_META_FUNCTIONS[0];
        assert_eq!(transform.identifier, "transform");
        assert_eq!(transform.args[0].array_dims, [4, 4]);
        assert!(transform.args[0].required);
        assert_eq!(RNA_API_META_FUNCTIONS[1].identifier, "update_gpu_tag");
        assert!(RNA_API_META_FUNCTIONS[1].args.is_empty());
    }
}
