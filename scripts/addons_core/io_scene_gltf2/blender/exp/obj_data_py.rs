//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Mesh (object-data) export: cache key, extras with morph target
//! names, morph weights, empty-primitive omission. bpy datablock
//! access supplied as plain facts; that access is the omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/obj_data.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 178;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy datablock access omitted (cache key, extras/targetNames and weights rules modelled over plain data)";

pub const HOOK: &str = "gather_mesh_hook";

/// Cache key: identity of original data (names are not unique when
/// linked), modifiers token, and material identities — materials
/// only when material export is enabled.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DataCacheKey {
    pub data_id: usize,
    pub modifiers_token: usize,
    pub material_ids: Option<Vec<Option<usize>>>,
}

pub fn get_data_cache_key(
    data_id: usize,
    original_data_id: Option<usize>,
    modifiers_token: usize,
    materials_enabled: bool,
    material_ids: &[Option<usize>],
) -> DataCacheKey {
    DataCacheKey {
        data_id: original_data_id.unwrap_or(data_id),
        modifiers_token,
        material_ids: if materials_enabled {
            Some(material_ids.to_vec())
        } else {
            None
        },
    }
}

/// Shape-key state of the data.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShapeKeyState {
    pub has_shape_keys: bool,
    /// Exported key blocks (basis excluded by get_sk_exported).
    pub exported_names: Vec<String>,
    pub exported_values: Vec<f32>,
    /// Total key blocks including basis.
    pub key_block_count: usize,
    pub is_evaluated: bool,
    /// Evaluated data carries the gltf2_mesh_applied marker.
    pub mesh_applied_marker: bool,
}

impl ShapeKeyState {
    /// Morphs count only for non-GN-instance data: unevaluated, or
    /// evaluated with the applied marker.
    pub fn morph_applicable(&self, gltf_morph: bool) -> bool {
        gltf_morph
            && self.has_shape_keys
            && ((self.is_evaluated && self.mesh_applied_marker) || !self.is_evaluated)
    }
    pub fn morph_max(&self) -> i64 {
        self.key_block_count as i64 - 1
    }
}

/// `__gather_extras`: custom extras plus `targetNames` for morphs.
/// Point clouds never get target names.
pub fn gather_extras(
    gltf_extras: bool,
    custom_extras: Vec<(String, String)>,
    id_type: &str,
    gltf_morph: bool,
    shape_keys: &ShapeKeyState,
) -> Option<Vec<(String, String)>> {
    let mut extras = if gltf_extras { custom_extras } else { Vec::new() };
    if id_type == "POINTCLOUD" {
        return if extras.is_empty() { None } else { Some(extras) };
    }
    if shape_keys.morph_applicable(gltf_morph) && shape_keys.morph_max() > 0 {
        extras.push((
            "targetNames".to_string(),
            shape_keys.exported_names.join(","),
        ));
    }
    if extras.is_empty() {
        None
    } else {
        Some(extras)
    }
}

/// `__gather_weights`: current morph values, same gating; GN
/// instances (evaluated without marker) excluded.
pub fn gather_weights(
    id_type: &str,
    gltf_morph: bool,
    shape_keys: &ShapeKeyState,
) -> Option<Vec<f32>> {
    if id_type == "POINTCLOUD" {
        return None;
    }
    if !gltf_morph || !shape_keys.has_shape_keys {
        return None;
    }
    if shape_keys.is_evaluated && !shape_keys.mesh_applied_marker {
        return None;
    }
    if shape_keys.morph_max() <= 0 {
        return None;
    }
    Some(shape_keys.exported_values.clone())
}

/// Mesh outcome: zero primitives omits the mesh with a warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeshOutcome {
    Mesh,
    OmittedNoPrimitives { warning: String },
}

pub fn mesh_outcome(name: &str, primitive_count: usize) -> MeshOutcome {
    if primitive_count == 0 {
        MeshOutcome::OmittedNoPrimitives {
            warning: format!("Mesh '{name}' has no primitives and will be omitted."),
        }
    } else {
        MeshOutcome::Mesh
    }
}

/// `__filter_data` / `__gather_extensions` are constant.
pub fn filter_data() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sk() -> ShapeKeyState {
        ShapeKeyState {
            has_shape_keys: true,
            exported_names: vec!["Smile".into()],
            exported_values: vec![0.5],
            key_block_count: 2,
            is_evaluated: false,
            mesh_applied_marker: false,
        }
    }

    #[test]
    fn weights_and_extras_gating() {
        assert_eq!(gather_weights("MESH", true, &sk()), Some(vec![0.5]));
        assert_eq!(gather_weights("POINTCLOUD", true, &sk()), None);
        let mut gn = sk();
        gn.is_evaluated = true;
        assert_eq!(gather_weights("MESH", true, &gn), None);
        let extras = gather_extras(false, vec![], "MESH", true, &sk()).unwrap();
        assert_eq!(extras[0].0, "targetNames");
    }

    #[test]
    fn cache_key_materials_optional() {
        let k = get_data_cache_key(1, Some(9), 3, false, &[Some(4)]);
        assert_eq!(k.data_id, 9);
        assert!(k.material_ids.is_none());
    }
}
