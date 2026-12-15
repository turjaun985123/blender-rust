//! Copying non-geometry parameters onto an evaluated (copy-on-write) ID.
//!
//! Only meshes support parameter updates without a full COW copy upstream;
//! every other type is unreachable here.  The mesh parameter set below
//! mirrors the fields copied by the mesh parameter-copy helper.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_id_eval.cc";
pub const ORIGINAL_LINES: usize = 33;
pub const STATUS: &str = "written";

/// `ID_TAG_COPIED_ON_EVAL` from `DNA_ID.h`.
pub const ID_TAG_COPIED_ON_EVAL: i32 = 1 << 23;

/// Two-character ID type code taken from the name prefix (`GS` upstream).
pub fn id_type_code(name: &str) -> [u8; 2] {
    let b = name.as_bytes();
    [b.first().copied().unwrap_or(0), b.get(1).copied().unwrap_or(0)]
}
pub const ID_ME: [u8; 2] = *b"ME";

/// Whether a type supports parameter updates without COW (mesh only).
pub fn id_type_supports_params_without_cow(code: [u8; 2]) -> bool {
    code == ID_ME
}

/// Mesh settings that are refreshed on the evaluated copy.  Geometry,
/// attributes and materials are deliberately not part of this set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshParameters {
    pub editflag: i32,
    pub flag: i32,
    pub remesh_voxel_size: f32,
    pub remesh_voxel_adaptivity: f32,
    pub remesh_mode: i32,
    pub symmetry: i32,
    pub face_sets_color_seed: i32,
    pub face_sets_color_default: [f32; 4],
    pub texspace_flag: i32,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    pub vertex_group_active_index: i32,
    pub attributes_active_index: i32,
}

/// Minimal ID header plus optional mesh parameters.
#[derive(Clone, Debug, Default)]
pub struct Id {
    pub name: String,
    pub tag: i32,
    pub mesh_params: Option<MeshParameters>,
}

impl Id {
    pub fn mesh(name: &str, tag: i32, params: MeshParameters) -> Self {
        Self { name: name.to_string(), tag, mesh_params: Some(params) }
    }
}

/// Refresh `id_cow` parameters from the original `id`.
///
/// Panics (the upstream unreachable assertion) for non-mesh types, and
/// asserts the COW/original tag contract in debug builds.
pub fn bke_id_eval_properties_copy(id_cow: &mut Id, id: &Id) {
    let code = id_type_code(&id.name);
    debug_assert!(id_cow.tag & ID_TAG_COPIED_ON_EVAL != 0);
    debug_assert!(id.tag & ID_TAG_COPIED_ON_EVAL == 0);
    debug_assert!(id_type_supports_params_without_cow(code));
    if code == ID_ME {
        id_cow.mesh_params = id.mesh_params.clone();
    } else {
        unreachable!("eval property copy only supports meshes");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mesh_params_are_copied() {
        let src_params =
            MeshParameters { remesh_voxel_size: 0.25, symmetry: 3, ..Default::default() };
        let src = Id::mesh("MECube", 0, src_params.clone());
        let mut cow = Id::mesh("MECube", ID_TAG_COPIED_ON_EVAL, MeshParameters::default());
        bke_id_eval_properties_copy(&mut cow, &src);
        assert_eq!(cow.mesh_params, Some(src_params));
    }
    #[test]
    #[should_panic]
    fn non_mesh_is_unreachable() {
        let src = Id { name: "OBCube".into(), tag: 0, mesh_params: None };
        let mut cow = src.clone();
        cow.tag = ID_TAG_COPIED_ON_EVAL;
        bke_id_eval_properties_copy(&mut cow, &src);
    }
}
