//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Skin export: filter, joint collection and inverse-bind-matrix
//! computation (axis basis change, leaf bones, column-major
//! flattening). Matrix inversion is implemented here over plain
//! 4x4 arrays; bpy armature access is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/skins.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 149;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy armature/vtree access omitted (filter, joint ordering, inverse-bind math and flattening modelled over plain matrices)";

pub const HOOK: &str = "gather_skin_hook";

/// Row-major 4x4 matrix, Blender `Matrix` convention.
pub type Mat4 = [[f32; 4]; 4];

pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// Z-up to Y-up basis change used when `gltf_yup` is on.
pub const YUP_BASIS: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

/// General 4x4 inverse via Gauss-Jordan; singular matrices fall
/// back to identity (Blender's `inverted_safe` behaviour).
pub fn inverted_safe(m: &Mat4) -> Mat4 {
    let mut a = [[0.0f32; 8]; 4];
    for i in 0..4 {
        a[i][..4].copy_from_slice(&m[i]);
        a[i][4 + i] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap()
        });
        let pivot = match pivot {
            Some(p) if a[p][col].abs() > 1e-12 => p,
            _ => return IDENTITY,
        };
        a.swap(col, pivot);
        let d = a[col][col];
        for v in a[col].iter_mut() {
            *v /= d;
        }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                if f != 0.0 {
                    for k in 0..8 {
                        let sub = f * a[col][k];
                        a[row][k] -= sub;
                    }
                }
            }
        }
    }
    let mut out = IDENTITY;
    for i in 0..4 {
        out[i].copy_from_slice(&a[i][4..]);
    }
    out
}

/// `__filter_skin`.
pub fn filter_skin(gltf_skins: bool, object_type: &str, pose_bone_count: usize) -> bool {
    gltf_skins && object_type == "ARMATURE" && pose_bone_count > 0
}

/// One bone's bind inputs: either a real bone's local matrix or a
/// leaf bone's tail matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneBind {
    pub matrix: Mat4,
    pub is_leaf: bool,
}

/// Inverse bind matrices: inverse(basis @ armature_world @ bone).
pub fn inverse_bind_matrices(
    armature_world: &Mat4,
    bones: &[BoneBind],
    yup: bool,
) -> Vec<Mat4> {
    let basis = if yup { YUP_BASIS } else { IDENTITY };
    bones
        .iter()
        .map(|b| inverted_safe(&mat_mul(&basis, &mat_mul(armature_world, &b.matrix))))
        .collect()
}

/// Flatten column-major (glTF accessor layout): for each matrix,
/// column by column.
pub fn flatten_column_major(matrices: &[Mat4]) -> Vec<f32> {
    let mut out = Vec::with_capacity(matrices.len() * 16);
    for m in matrices {
        for column in 0..4 {
            for row in 0..4 {
                out.push(m[row][column]);
            }
        }
    }
    out
}

/// Root joint uuids: armature children that are bones.
pub fn root_bone_uuids(children: &[(usize, bool)]) -> Vec<usize> {
    children.iter().filter(|(_, is_bone)| *is_bone).map(|(id, _)| *id).collect()
}

/// Skin outcome: filtered armature, missing vtree node (user kept
/// the skinned mesh but not the armature), or empty joints all
/// yield no skin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinOutcome {
    NoSkin,
    Skin { joint_count: usize },
}

pub fn skin_outcome(
    in_vtree: bool,
    passes_filter: bool,
    joint_count: usize,
) -> SkinOutcome {
    if !in_vtree || !passes_filter || joint_count == 0 {
        SkinOutcome::NoSkin
    } else {
        SkinOutcome::Skin { joint_count }
    }
}

/// `__gather_skeleton` is always None pending Khronos PR 1195;
/// extensions/extras likewise.
pub fn gather_skeleton() -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_bind_identity_and_yup() {
        let bones = vec![BoneBind { matrix: IDENTITY, is_leaf: false }];
        assert_eq!(inverse_bind_matrices(&IDENTITY, &bones, false)[0], IDENTITY);
        // Y-up basis is its own inverse up to sign pattern: applying
        // basis then inverse-bind returns identity composition.
        let ibm = inverse_bind_matrices(&IDENTITY, &bones, true)[0];
        let composed = mat_mul(&YUP_BASIS, &ibm);
        for i in 0..4 {
            for j in 0..4 {
                assert!((composed[i][j] - IDENTITY[i][j]).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn flatten_is_column_major() {
        let mut m = IDENTITY;
        m[0][1] = 5.0; // row 0, column 1
        let flat = flatten_column_major(&[m]);
        assert_eq!(flat[4], 5.0);
        assert_eq!(flat.len(), 16);
    }
}
