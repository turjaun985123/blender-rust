//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Primitive assembly: cache keys, shared-attribute handling,
//! index component-type/meshopt decisions, morph targets and
//! KHR_materials_variants mapping. bpy/numpy/meshopt encoding is
//! the named omission; decisions are modelled over plain data.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/primitives.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 455;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy/numpy/meshopt encoding omitted (cache keys, index typing, morph-target and variant mapping decisions modelled over plain data)";

pub const UNSIGNED_SHORT: u32 = 5123;
pub const UNSIGNED_INT: u32 = 5125;
pub const MODE_TRIANGLES: u32 = 4;

/// Outer cache key includes material identities; inner (shared
/// primitive) key does not, so instances share extraction.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PrimitiveCacheKey {
    pub data_id: usize,
    pub modifiers_token: usize,
    pub material_ids: Option<Vec<Option<usize>>>,
}

pub fn gather_primitive_cache_key(
    data_id: usize,
    modifiers_token: usize,
    material_ids: &[Option<usize>],
) -> PrimitiveCacheKey {
    PrimitiveCacheKey {
        data_id,
        modifiers_token,
        material_ids: Some(material_ids.to_vec()),
    }
}

pub fn get_primitive_cache_key(data_id: usize, modifiers_token: usize) -> PrimitiveCacheKey {
    PrimitiveCacheKey { data_id, modifiers_token, material_ids: None }
}

/// Empty TEXCOORD_0 synthesis: material uv_info present but the
/// primitive has no TEXCOORD_0.
pub fn needs_empty_uvmap(uv_info_nonempty: bool, has_texcoord0: bool) -> bool {
    uv_info_nonempty && !has_texcoord0
}

/// UDIM material naming: base name + "." + tile.
pub fn udim_material_name(base: &str, tile: &str) -> String {
    format!("{base}.{tile}")
}

/// Shared-attribute path: mode-None primitives reuse the shared
/// attributes/targets; mode primitives gather their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeSource {
    Shared,
    Own,
}

pub fn attribute_source(has_shared: bool, mode: Option<u32>) -> AttributeSource {
    if has_shared && mode.is_none() {
        AttributeSource::Shared
    } else {
        AttributeSource::Own
    }
}

/// Index component type by max index. UINT8 indices are not
/// supported by the original; >= u32 max is an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexType {
    UnsignedShort,
    UnsignedInt,
    TooManyVertices,
}

pub fn index_type(max_index: u64) -> IndexType {
    if max_index < 65535 {
        IndexType::UnsignedShort
    } else if max_index < 4294967295 {
        IndexType::UnsignedInt
    } else {
        IndexType::TooManyVertices
    }
}

pub fn too_many_vertices_error(max_index: u64) -> String {
    format!(
        "A mesh contains too many vertices ({max_index}) and needs to be split before export."
    )
}

/// Meshopt extension fields for an index buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshoptIndices {
    pub byte_stride: u32,
    pub mode: &'static str,
    pub count: usize,
}

pub fn meshopt_indices(mode: Option<u32>, ty: IndexType, count: usize) -> MeshoptIndices {
    MeshoptIndices {
        byte_stride: if ty == IndexType::UnsignedInt { 4 } else { 2 },
        mode: if mode == Some(MODE_TRIANGLES) || mode.is_none() {
            "TRIANGLES"
        } else {
            "INDICES"
        },
        count,
    }
}

/// Morph target assembly for one shape key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MorphTargetPlan {
    pub position: bool,
    pub normal: bool,
    pub tangent: bool,
}

/// Targets exist only with morph export, non-pointcloud data and
/// shape keys; a target is emitted per key that has MORPH_POSITION.
pub fn morph_targets(
    gltf_morph: bool,
    is_pointcloud: bool,
    has_shape_keys: bool,
    keys: &[MorphKeyFacts],
    gltf_normals: bool,
    gltf_morph_normal: bool,
    gltf_tangents: bool,
    gltf_morph_tangent: bool,
) -> Option<Vec<MorphTargetPlan>> {
    if !gltf_morph {
        return None;
    }
    if is_pointcloud {
        return None;
    }
    let mut targets = Vec::new();
    if has_shape_keys {
        for key in keys {
            if key.has_position {
                targets.push(MorphTargetPlan {
                    position: true,
                    normal: gltf_normals && gltf_morph_normal && key.has_normal,
                    tangent: gltf_tangents && gltf_morph_tangent && key.has_tangent,
                });
            }
        }
    }
    Some(targets)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MorphKeyFacts {
    pub has_position: bool,
    pub has_normal: bool,
    pub has_tangent: bool,
}

/// Sparse accessor naming for shape-key attributes.
pub const SK_ACCESSOR_NAMES: &[(&str, &str)] = &[
    ("POSITION", "SK_POSITION"),
    ("NORMAL", "SK_NORMAL"),
    ("TANGENT", "SK_TANGENT"),
];

/// One variant mapping entry input: material slot + variant ids
/// in author order (duplicates possible).
#[derive(Debug, Clone, PartialEq)]
pub struct VariantEntry {
    pub material_slot_index: usize,
    pub variant_indices: Vec<usize>,
    pub material_id: usize,
}

/// KHR_materials_variants mapping: entries for this slot only,
/// duplicate variant within an entry skipped, a variant already
/// mapped to another material for the slot warned + skipped.
#[derive(Debug, Clone, PartialEq)]
pub struct VariantMapping {
    pub material_id: usize,
    pub variants: Vec<usize>,
}

pub fn variant_mappings(
    variants_ui_enabled: bool,
    scene_has_variants: bool,
    entries: &[VariantEntry],
    material_idx: usize,
) -> (Vec<VariantMapping>, Vec<String>) {
    if !variants_ui_enabled || !scene_has_variants {
        return (Vec::new(), Vec::new());
    }
    let mut mapping = Vec::new();
    let mut warnings = Vec::new();
    let mut in_use: Vec<usize> = Vec::new();
    for entry in entries.iter().filter(|e| e.material_slot_index == material_idx) {
        let mut variants: Vec<usize> = Vec::new();
        for (idx, v) in entry.variant_indices.iter().enumerate() {
            if entry.variant_indices[..idx].contains(v) {
                continue;
            }
            if in_use.contains(v) {
                warnings.push(format!(
                    "Variant {v} has 2 different materials for a single slot. Skipping it."
                ));
                continue;
            }
            in_use.push(*v);
            variants.push(*v);
        }
        if !variants.is_empty() {
            mapping.push(VariantMapping {
                material_id: entry.material_id,
                variants,
            });
        }
    }
    (mapping, warnings)
}

pub const VARIANTS_EXTENSION: &str = "KHR_materials_variants";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_typing_boundaries() {
        assert_eq!(index_type(65534), IndexType::UnsignedShort);
        assert_eq!(index_type(65535), IndexType::UnsignedInt);
        assert_eq!(index_type(4294967295), IndexType::TooManyVertices);
        assert_eq!(meshopt_indices(None, IndexType::UnsignedShort, 3).mode, "TRIANGLES");
        assert_eq!(meshopt_indices(Some(1), IndexType::UnsignedInt, 3).byte_stride, 4);
    }

    #[test]
    fn variant_dedupe_and_warn() {
        let entries = vec![
            VariantEntry { material_slot_index: 0, variant_indices: vec![1, 1, 2], material_id: 10 },
            VariantEntry { material_slot_index: 0, variant_indices: vec![2, 3], material_id: 11 },
            VariantEntry { material_slot_index: 1, variant_indices: vec![4], material_id: 12 },
        ];
        let (mapping, warnings) = variant_mappings(true, true, &entries, 0);
        assert_eq!(mapping.len(), 2);
        assert_eq!(mapping[0].variants, vec![1, 2]);
        assert_eq!(mapping[1].variants, vec![3]);
        assert_eq!(warnings.len(), 1);
    }
}
