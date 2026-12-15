//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/mesh_utils.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/mesh_utils.cc";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: evaluated/pre-modified mesh lookup and curve conversion behind MeshCoerceProvider trait";

pub type MeshId = u64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshCoerceForExport {
    pub mesh: Option<MeshId>,
    pub owned: Option<MeshId>,
}
impl Drop for MeshCoerceForExport {
    fn drop(&mut self) { self.owned = None; }
}

/// Stand-in evaluated object: original data type plus mesh handles.
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectEval {
    /// Original datablock type code; `ID_ME` for meshes, None if unknown.
    pub data_orig_type: Option<i32>,
    pub evaluated_mesh: Option<MeshId>,
    pub pre_modified_mesh: Option<MeshId>,
}
pub const ID_ME: i32 = 0x4d45; // 'ME'

/// Provider for the kernel calls upstream makes directly.
pub trait MeshCoerceProvider {
    /// Convert a non-mesh original (curve/NURBS) to a new owned mesh.
    fn mesh_new_from_object(&mut self, obj: &ObjectEval) -> Option<MeshId>;
    fn free_mesh(&mut self, mesh: MeshId);
}

/// Return the mesh to export for `obj_eval`, converting on demand.
///
/// Curves and NURBS surfaces have no pre-modified mesh, so when the
/// original data is not a mesh and modifiers are not applied, one is
/// converted and stored in `owned`. With modifiers applied the
/// evaluated mesh is used; otherwise the pre-modified mesh for real
/// meshes, or the owned conversion for the rest.
pub fn mesh_coerce_for_export_setup<P: MeshCoerceProvider>(
    coerce: &mut MeshCoerceForExport,
    provider: &mut P,
    obj_eval: &ObjectEval,
    apply_modifiers: bool,
) -> Option<MeshId> {
    let mut is_original_mesh_type = true;
    if let Some(data_type) = obj_eval.data_orig_type {
        if data_type != ID_ME {
            is_original_mesh_type = false;
            if !apply_modifiers {
                coerce.owned = provider.mesh_new_from_object(obj_eval);
            }
        }
    }
    coerce.mesh = if apply_modifiers {
        obj_eval.evaluated_mesh
    } else if is_original_mesh_type {
        obj_eval.pre_modified_mesh
    } else {
        coerce.owned
    };
    coerce.mesh
}

/// Destructor equivalent with explicit provider-side freeing.
pub fn mesh_coerce_release<P: MeshCoerceProvider>(coerce: &mut MeshCoerceForExport, provider: &mut P) {
    if let Some(owned) = coerce.owned.take() { provider.free_mesh(owned); }
}
